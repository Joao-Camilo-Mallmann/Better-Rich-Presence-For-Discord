//! # Discord RPC Manager Module
//!
//! Manages the Discord Rich Presence IPC connection on a **dedicated `std::thread`**.
//!
//! The `discord-presence` crate is fully synchronous — calling any of its methods
//! from an async context would block the Tokio runtime. This module isolates all
//! RPC interactions on a background OS thread that communicates with the rest of
//! the app via `std::sync::mpsc`.
//!
//! ## Architecture
//!
//! ```text
//!  Engine (tokio) ──► DiscordHandle::send(cmd) ──► std::sync::mpsc ──► RPC Thread
//!                                                                       │
//!                                                        discord_presence::Client
//! ```
//!
//! ## Connection Lifecycle
//!
//! Exactly one `discord_presence::Client` (and its internal retry thread) is
//! alive at any time. While Discord is unavailable, the crate's own 5-second
//! retry loop waits for it to start. The RPC thread shuts the active client down
//! before starting a replacement on a lost connection, on a Client ID switch, or
//! on a 60-second safety-net interval while disconnected.

use crate::application::discord::{DiscordEvent, DiscordLink, EngineCommand};
use crate::domain::connection::DiscordUser;
use crate::domain::presence::PresenceData;
use crate::domain::text::{truncate_discord_text, MAX_DISCORD_TEXT_BYTES};
use discord_presence::models::rich_presence::DisplayType;
use discord_presence::models::EventData;
use log::{debug, error, info, warn};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::Receiver;
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

/// Safety-net interval for restarting a disconnected client whose internal
/// retry loop may have exited (e.g. on a stale socket `ConnectionRefused`).
const FORCED_RESTART_INTERVAL: Duration = Duration::from_secs(60);

/// Polling cadence and ceiling when waiting for a newly switched Client ID
/// connection to come up while Discord was already connected.
const CLIENT_SWITCH_POLL_INTERVAL: Duration = Duration::from_millis(50);
const CLIENT_SWITCH_WAIT_TIMEOUT: Duration = Duration::from_secs(2);

/// How long Discord may take to confirm an activity. The crate waits forever, also
/// when Discord refused the activity or closed before it answered.
const ANSWER_TIMEOUT: Duration = Duration::from_secs(3);

/// Discord refuses an activity with a longer image link.
const MAX_IMAGE_LINK_CHARS: usize = 256;

// ---------------------------------------------------------------------------
// OutageClock — pure safety-net timer for continuous outages
// ---------------------------------------------------------------------------

/// Tracks how long Discord has been continuously disconnected so the RPC loop
/// can trigger a safety-net client restart once every [`FORCED_RESTART_INTERVAL`].
#[derive(Debug, Default)]
struct OutageClock {
    last_attempt: Option<Instant>,
}

impl OutageClock {
    /// Returns `true` when a forced restart is due for a continuous outage.
    ///
    /// Resets when `connected` is `true`. On the first disconnected call,
    /// records the outage start and returns `false`; thereafter returns `true`
    /// once per [`FORCED_RESTART_INTERVAL`].
    fn restart_due(&mut self, connected: bool, now: Instant) -> bool {
        if connected {
            self.last_attempt = None;
            return false;
        }

        match self.last_attempt {
            None => {
                self.last_attempt = Some(now);
                false
            }
            Some(since) if now.saturating_duration_since(since) >= FORCED_RESTART_INTERVAL => {
                self.last_attempt = Some(now);
                true
            }
            Some(_) => false,
        }
    }

    /// Records that a client restart just completed at `now`, pushing the next
    /// forced restart to [`FORCED_RESTART_INTERVAL`] after `now`.
    fn restarted(&mut self, now: Instant) {
        self.last_attempt = Some(now);
    }
}

/// Receives what happens on the connection.
pub type DiscordEvents = Arc<dyn Fn(DiscordEvent) + Send + Sync>;

// ---------------------------------------------------------------------------
// ConnectionState — atomics shared across the RPC loop and the callbacks
// ---------------------------------------------------------------------------

struct ConnectionState {
    /// Also read by `DiscordHandle::is_connected`.
    connected: Arc<AtomicBool>,
    restart_requested: AtomicBool,
    outage_logged: AtomicBool,
    generation: AtomicU64,
}

/// Starts the Discord RPC thread.
///
/// The thread owns a single `discord_presence::Client`, processes the commands
/// from `link`, and restarts the client (shutting down the previous one first)
/// after a lost connection, on a Client ID switch, or on the 60-second
/// safety-net interval while disconnected.
pub fn start(link: DiscordLink, events: DiscordEvents) {
    let shared = Arc::new(ConnectionState {
        connected: link.connected,
        restart_requested: AtomicBool::new(false),
        outage_logged: AtomicBool::new(false),
        generation: AtomicU64::new(0),
    });
    thread::Builder::new()
        .name("discord-rpc".into())
        .spawn(move || RpcThread { shared, events }.run(link.commands))
        .expect("Failed to spawn Discord RPC thread");
}

struct RpcThread {
    shared: Arc<ConnectionState>,
    events: DiscordEvents,
}

impl RpcThread {
    /// Register event callbacks for a specific client generation.
    ///
    /// Callbacks run on the crate's internal thread, so they only flip atomics
    /// and perform side effects on real state transitions. Stale generations
    /// return immediately so a shutting-down client cannot mutate shared state.
    fn register_callbacks(&self, client: &mut discord_presence::Client, generation: u64) {
        let shared_ready = Arc::clone(&self.shared);
        let events_ready = Arc::clone(&self.events);
        client
            .on_ready(move |ctx| {
                if shared_ready.generation.load(Ordering::Acquire) != generation {
                    return;
                }
                shared_ready.connected.store(true, Ordering::Release);
                shared_ready.outage_logged.store(false, Ordering::Release);

                info!("RPC ready");
                if let EventData::Ready(ref ready_event) = ctx.event {
                    if let Some(ref user) = ready_event.user {
                        let user_id = user.id.clone().unwrap_or_default();
                        let username = user.username.clone().unwrap_or_default();
                        let discriminator = user.discriminator.clone().unwrap_or_default();
                        let avatar = user.avatar.clone().unwrap_or_default();

                        if !user_id.is_empty() && !username.is_empty() {
                            let avatar_url = if avatar.is_empty() {
                                let disc = discriminator.parse::<u32>().unwrap_or(0);
                                format!(
                                    "https://cdn.discordapp.com/embed/avatars/{}.png",
                                    if disc > 0 { disc % 5 } else { 0 }
                                )
                            } else {
                                format!(
                                    "https://cdn.discordapp.com/avatars/{}/{}.png",
                                    user_id, avatar
                                )
                            };

                            events_ready(DiscordEvent::Ready(DiscordUser {
                                id: user_id,
                                username,
                                avatar_url,
                            }));
                        }
                    }
                }
            })
            .persist();

        let shared_conn = Arc::clone(&self.shared);
        client
            .on_connected(move |_ctx| {
                if shared_conn.generation.load(Ordering::Acquire) != generation {
                    return;
                }
                shared_conn.connected.store(true, Ordering::Release);
                shared_conn.outage_logged.store(false, Ordering::Release);
            })
            .persist();

        let shared_disc = Arc::clone(&self.shared);
        let events_disc = Arc::clone(&self.events);
        client
            .on_disconnected(move |_ctx| {
                if shared_disc.generation.load(Ordering::Acquire) != generation {
                    return;
                }
                if shared_disc.connected.swap(false, Ordering::AcqRel) {
                    handle_connection_lost(&shared_disc, &events_disc);
                }
                // Request a restart so shutdown() resets the crate's global READY
                // flag and Ready fires again with user info once Discord returns.
                shared_disc.restart_requested.store(true, Ordering::Release);
            })
            .persist();

        let shared_err = Arc::clone(&self.shared);
        let events_err = Arc::clone(&self.events);
        client
            .on_error(move |ctx| {
                if shared_err.generation.load(Ordering::Acquire) != generation {
                    return;
                }
                if is_refusal(&ctx.event) {
                    warn!("Discord refused a request");
                    return;
                }
                if shared_err.connected.swap(false, Ordering::AcqRel) {
                    handle_connection_lost(&shared_err, &events_err);
                } else if !shared_err.outage_logged.swap(true, Ordering::AcqRel) {
                    warn!("Discord is not running — waiting for it to start (checking every 5s)");
                }
            })
            .persist();
    }

    fn start_client(&self, client_id: u64, generation: u64) -> discord_presence::Client {
        let mut client = discord_presence::Client::new(client_id);
        self.register_callbacks(&mut client, generation);
        client.start();
        client
    }

    /// Shut down the outgoing client before starting its replacement so only one
    /// crate retry thread exists and the crate-global READY flag is reset.
    fn restart_client(
        &self,
        old: discord_presence::Client,
        client_id: u64,
    ) -> discord_presence::Client {
        let shared = &self.shared;
        // Advance generation first so any callback firing while the old thread
        // winds down becomes a no-op.
        let next_gen = shared.generation.fetch_add(1, Ordering::AcqRel) + 1;
        // Shutdown joins the crate thread and resets READY; ignore the error
        // when the thread already exited (e.g. after ConnectionRefused).
        let _ = old.shutdown();
        shared.connected.store(false, Ordering::Release);
        shared.restart_requested.store(false, Ordering::Release);
        self.start_client(client_id, next_gen)
    }

    fn shutdown_client(client: discord_presence::Client, shared: &ConnectionState) {
        shared.generation.fetch_add(1, Ordering::AcqRel);
        let _ = client.shutdown();
        shared.connected.store(false, Ordering::Release);
    }

    /// Poll `connected` briefly after a Client ID switch while previously
    /// connected so the first activity for the new Client ID is not dropped.
    fn wait_until_connected(shared: &ConnectionState, timeout: Duration) {
        let deadline = Instant::now() + timeout;
        while !shared.connected.load(Ordering::Acquire) {
            let now = Instant::now();
            if now >= deadline {
                break;
            }
            thread::sleep(CLIENT_SWITCH_POLL_INTERVAL.min(deadline.saturating_duration_since(now)));
        }
    }

    /// Main loop for the RPC thread. Owns the single `discord_presence::Client`.
    fn run(self, rx: Receiver<EngineCommand>) {
        let shared = Arc::clone(&self.shared);
        let mut current_client_id = None;
        let mut outage = OutageClock::default();
        let mut client: Option<discord_presence::Client> = None;

        info!("Discord RPC is idle until an Application ID is configured");

        loop {
            match rx.recv_timeout(Duration::from_secs(1)) {
                Ok(cmd) => match cmd {
                    EngineCommand::SetActivity { client_id, data } => {
                        let was_connected = shared.connected.load(Ordering::Acquire);
                        if current_client_id != Some(client_id) || client.is_none() {
                            if let Some(old_client) = client.take() {
                                if was_connected {
                                    clear_activity(&old_client);
                                }
                                client = Some(self.restart_client(old_client, client_id));
                            } else {
                                let generation = shared.generation.load(Ordering::Acquire);
                                client = Some(self.start_client(client_id, generation));
                            }
                            current_client_id = Some(client_id);
                            outage.restarted(Instant::now());
                            if was_connected {
                                Self::wait_until_connected(&shared, CLIENT_SWITCH_WAIT_TIMEOUT);
                            }
                        }

                        if shared.connected.load(Ordering::Acquire) {
                            if let Some(client) = client.as_ref() {
                                Self::apply_activity(client, &data);
                            }
                        } else {
                            debug!("Discord offline — skipped activity update");
                        }
                    }
                    EngineCommand::ClearActivity => {
                        if let Some(client) = client.as_ref() {
                            if shared.connected.load(Ordering::Acquire) {
                                info!("Clearing activity");
                                clear_activity(client);
                            }
                        }
                    }
                    EngineCommand::StopClient => {
                        if let Some(client) = client.take() {
                            if shared.connected.load(Ordering::Acquire) {
                                clear_activity(&client);
                            }
                            Self::shutdown_client(client, &shared);
                        }
                        current_client_id = None;
                        outage = OutageClock::default();
                    }
                    EngineCommand::Disconnect => {
                        info!("Disconnect requested — shutting down");
                        if let Some(client) = client.take() {
                            if shared.connected.load(Ordering::Acquire) {
                                clear_activity(&client);
                            }
                            Self::shutdown_client(client, &shared);
                        }
                        return;
                    }
                },
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                    if let (Some(old_client), Some(client_id)) = (client.take(), current_client_id)
                    {
                        let restart_requested =
                            shared.restart_requested.swap(false, Ordering::AcqRel);
                        let connected = shared.connected.load(Ordering::Acquire);
                        let forced_restart =
                            !restart_requested && outage.restart_due(connected, Instant::now());

                        if restart_requested || forced_restart {
                            if forced_restart {
                                debug!(
                                    "Discord still unavailable after {}s — restarting IPC client",
                                    FORCED_RESTART_INTERVAL.as_secs()
                                );
                            }
                            client = Some(self.restart_client(old_client, client_id));
                            outage.restarted(Instant::now());
                        } else {
                            client = Some(old_client);
                        }
                    }
                }
                Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
                    info!("Command channel closed — shutting down RPC thread");
                    if let Some(client) = client.take() {
                        if shared.connected.load(Ordering::Acquire) {
                            clear_activity(&client);
                        }
                        Self::shutdown_client(client, &shared);
                    }
                    return;
                }
            }
        }
    }

    /// Apply a `PresenceData` as a Discord activity.
    ///
    /// A failure does not touch the connection state: the crate's callbacks own
    /// it, and flipping it here would hide the lost-connection transition from them.
    fn apply_activity(client: &discord_presence::Client, data: &PresenceData) {
        let details = discord_text(&data.details);
        let state = discord_text(&data.state);
        // The engine already resolved these to URLs Discord can render.
        let large_image = discord_image(&data.large_image).map(str::to_string);
        let large_text = discord_text(&data.large_text);
        let small_image = discord_image(&data.small_image).map(str::to_string);
        let small_text = discord_text(&data.small_text);
        let timestamp = data.timestamp;

        let app_label = if !large_text.is_empty() {
            large_text.as_str()
        } else if !details.is_empty() {
            details.as_str()
        } else {
            "Unknown"
        };

        debug!(
            "RPC set_activity: {} | details=\"{}\" | state=\"{}\" | icon={}",
            app_label,
            details,
            state,
            short_icon_label(large_image.as_deref().unwrap_or_default())
        );

        let request = move |client: &mut discord_presence::Client| {
            client.set_activity(|mut act| {
                // Discord ignores a `name` override and always titles the activity with
                // the Discord application's name, so the member list shows `details`.
                act = act.status_display(DisplayType::Details);
                if !details.is_empty() {
                    act = act.details(&details);
                }
                if !state.is_empty() {
                    act = act.state(&state);
                }

                act = act.assets(|mut assets| {
                    if let Some(link) = &large_image {
                        assets = assets.large_image(link);
                    }
                    if !large_text.is_empty() {
                        assets = assets.large_text(&large_text);
                    }
                    if let Some(link) = &small_image {
                        assets = assets.small_image(link);
                    }
                    if !small_text.is_empty() {
                        assets = assets.small_text(&small_text);
                    }
                    assets
                });

                if timestamp > 0 {
                    act = act.timestamps(|ts| ts.start(timestamp as u64));
                }

                act
            })
        };
        match answer_within(ANSWER_TIMEOUT, client, request) {
            Some(Ok(_)) => {}
            Some(Err(e)) => error!("Failed to set activity: {}", e),
            None => warn!("Discord did not confirm the activity"),
        }
    }
}

fn clear_activity(client: &discord_presence::Client) {
    match answer_within(ANSWER_TIMEOUT, client, |client| client.clear_activity()) {
        Some(Ok(_)) => {}
        Some(Err(e)) => warn!("Failed to clear activity: {}", e),
        None => warn!("Discord did not confirm that the activity was cleared"),
    }
}

/// Sends a request on a copy of the client and gives up waiting after `timeout`, so
/// that the RPC thread goes on. A copy that was given up takes the next answer from
/// Discord: the request after it is sent at once too, but waits the whole time.
fn answer_within<C: Clone + Send + 'static, T: Send + 'static>(
    timeout: Duration,
    client: &C,
    request: impl FnOnce(&mut C) -> T + Send + 'static,
) -> Option<T> {
    let mut copy = client.clone();
    let (done, answer) = std::sync::mpsc::channel();
    thread::spawn(move || {
        let result = request(&mut copy);
        // Shutting a client down waits for its thread only when no copy is left.
        drop(copy);
        let _ = done.send(result);
    });
    answer.recv_timeout(timeout).ok()
}

/// Text as Discord accepts it: empty, or 2 characters to 128 bytes.
fn discord_text(text: &str) -> String {
    match text.trim() {
        "" => String::new(),
        short if short.chars().count() < 2 => format!("{short}  "),
        text => truncate_discord_text(text, MAX_DISCORD_TEXT_BYTES),
    }
}

/// The link of an image, or `None` when there is none that Discord accepts.
fn discord_image(link: &str) -> Option<&str> {
    Some(link.trim())
        .filter(|link| !link.is_empty() && link.chars().count() <= MAX_IMAGE_LINK_CHARS)
}

/// Whether an error is Discord's answer to a request, which leaves the connection as
/// it is. Only those have a code; the crate reports a failed connection without one.
fn is_refusal(event: &EventData) -> bool {
    matches!(event, EventData::Error(error) if error.code.is_some())
}

fn handle_connection_lost(shared: &ConnectionState, events: &DiscordEvents) {
    shared.outage_logged.store(true, Ordering::Release);
    warn!("Discord connection lost — waiting for it to come back");
    events(DiscordEvent::Lost);
}

fn short_icon_label(url: &str) -> &str {
    let trimmed = url.trim();
    if trimmed.is_empty() {
        return "none";
    }
    trimmed
        .rsplit('/')
        .next()
        .filter(|s| !s.is_empty())
        .unwrap_or(trimmed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_refused_request_is_not_a_lost_connection() {
        let error = |code| {
            EventData::Error(discord_presence::models::ErrorEvent {
                code,
                message: Some("sample".to_string()),
            })
        };
        assert!(is_refusal(&error(Some(4000))));
        assert!(!is_refusal(&error(None)));
        assert!(!is_refusal(&EventData::None));
    }

    #[test]
    fn a_request_without_an_answer_is_given_up() {
        let started = Instant::now();
        let timeout = Duration::from_millis(50);
        let answer = answer_within(timeout, &(), |()| thread::sleep(Duration::from_secs(30)));
        assert_eq!(answer, None);
        assert!(started.elapsed() < Duration::from_secs(10));
    }

    #[test]
    fn an_answer_comes_after_the_copy_of_the_client_is_gone() {
        // Stopping a client waits for its thread only when no copy is left.
        let client = Arc::new(7);
        for _ in 0..200 {
            let answer = answer_within(Duration::from_secs(10), &client, |client| **client);
            assert_eq!(answer, Some(7));
            assert_eq!(Arc::strong_count(&client), 1);
        }
    }

    #[test]
    fn text_has_at_least_two_characters_whatever_their_size() {
        assert_eq!(discord_text("  "), "");
        for short in ["A", "é", "日", "☕"] {
            assert!(discord_text(short).chars().count() >= 2, "{short}");
        }
        assert_eq!(discord_text(" ab "), "ab");
        assert!(discord_text(&"é".repeat(300)).len() <= MAX_DISCORD_TEXT_BYTES);
    }

    #[test]
    fn an_image_link_that_discord_refuses_is_left_out() {
        let link = format!("https://example.com/{}", "a".repeat(236));
        assert_eq!(discord_image(&link), Some(link.as_str()));
        assert_eq!(discord_image(&format!("{link}a")), None);
        assert_eq!(discord_image("  "), None);
    }

    #[test]
    fn outage_clock_not_due_while_connected() {
        let mut clock = OutageClock::default();
        let t0 = Instant::now();

        assert!(!clock.restart_due(true, t0));
        assert!(!clock.restart_due(true, t0 + FORCED_RESTART_INTERVAL));
        assert!(!clock.restart_due(true, t0 + FORCED_RESTART_INTERVAL * 2));
    }

    #[test]
    fn outage_clock_not_due_before_interval() {
        let mut clock = OutageClock::default();
        let t0 = Instant::now();

        assert!(!clock.restart_due(false, t0));
        assert!(!clock.restart_due(false, t0 + Duration::from_secs(30)));
        assert!(!clock.restart_due(false, t0 + FORCED_RESTART_INTERVAL - Duration::from_secs(1)));
    }

    #[test]
    fn outage_clock_due_at_interval() {
        let mut clock = OutageClock::default();
        let t0 = Instant::now();

        assert!(!clock.restart_due(false, t0));
        assert!(clock.restart_due(false, t0 + FORCED_RESTART_INTERVAL));
    }

    #[test]
    fn outage_clock_not_due_again_right_after_restarted() {
        let mut clock = OutageClock::default();
        let t0 = Instant::now();

        assert!(!clock.restart_due(false, t0));
        let t1 = t0 + FORCED_RESTART_INTERVAL;
        assert!(clock.restart_due(false, t1));

        clock.restarted(t1);
        assert!(!clock.restart_due(false, t1));
        assert!(!clock.restart_due(false, t1 + FORCED_RESTART_INTERVAL - Duration::from_secs(1)));
    }

    #[test]
    fn outage_clock_due_again_after_restarted_interval() {
        let mut clock = OutageClock::default();
        let t0 = Instant::now();

        assert!(!clock.restart_due(false, t0));
        let t1 = t0 + FORCED_RESTART_INTERVAL;
        assert!(clock.restart_due(false, t1));

        // Account for time spent joining the previous client during restart.
        let after_restart = t1 + Duration::from_secs(3);
        clock.restarted(after_restart);
        assert!(!clock.restart_due(
            false,
            after_restart + FORCED_RESTART_INTERVAL - Duration::from_secs(1)
        ));
        assert!(clock.restart_due(false, after_restart + FORCED_RESTART_INTERVAL));
    }

    #[test]
    fn outage_clock_resets_after_connect() {
        let mut clock = OutageClock::default();
        let t0 = Instant::now();

        assert!(!clock.restart_due(false, t0));
        assert!(!clock.restart_due(false, t0 + Duration::from_secs(50)));
        assert!(!clock.restart_due(true, t0 + Duration::from_secs(55)));

        let second_outage = t0 + Duration::from_secs(58);
        assert!(!clock.restart_due(false, second_outage));
        assert!(!clock.restart_due(false, t0 + FORCED_RESTART_INTERVAL));
        assert!(!clock.restart_due(
            false,
            second_outage + FORCED_RESTART_INTERVAL - Duration::from_secs(1)
        ));
        assert!(clock.restart_due(false, second_outage + FORCED_RESTART_INTERVAL));
    }

    #[test]
    fn outage_clock_restarted_delays_next_forced_restart() {
        let mut clock = OutageClock::default();
        let t0 = Instant::now();

        assert!(!clock.restart_due(false, t0));
        let switch_at = t0 + Duration::from_secs(20);
        clock.restarted(switch_at);

        assert!(!clock.restart_due(false, t0 + FORCED_RESTART_INTERVAL));
        assert!(clock.restart_due(false, switch_at + FORCED_RESTART_INTERVAL));
    }
}
