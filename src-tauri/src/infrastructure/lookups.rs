//! Facts the engine looks up: Discord application details over HTTP and Claude
//! Code session files.

use std::time::Duration;

use crate::application::ports::{DiscordApp, EngineLookups};
use crate::domain::claude_code::ClaudeSessionMetadata;
use crate::infrastructure::claude_code_metadata::read_session_metadata;

const TIMEOUT: Duration = Duration::from_secs(3);

pub struct SystemLookups;

impl EngineLookups for SystemLookups {
    async fn discord_app(&self, client_id: u64) -> Option<DiscordApp> {
        #[derive(serde::Deserialize)]
        struct Response {
            name: String,
            #[serde(default)]
            icon: String,
        }

        let url = format!("https://discord.com/api/v9/oauth2/applications/{client_id}/rpc");
        let client = reqwest::Client::builder()
            .user_agent("Better-Rich-Presence/0.1.0")
            .timeout(TIMEOUT)
            .build()
            .ok()?;
        let response = client.get(&url).send().await.ok()?;
        if !response.status().is_success() {
            return None;
        }
        let app: Response = response.json().await.ok()?;
        Some((app.name, app.icon))
    }

    async fn claude_metadata(
        &self,
        transcript_path: Option<String>,
        cwd: Option<String>,
    ) -> Option<ClaudeSessionMetadata> {
        tokio::task::spawn_blocking(move || {
            read_session_metadata(transcript_path.as_deref(), cwd.as_deref())
        })
        .await
        .ok()
    }
}
