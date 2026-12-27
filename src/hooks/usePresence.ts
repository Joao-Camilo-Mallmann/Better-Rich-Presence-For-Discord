import { useState, useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen, UnlistenFn } from "@tauri-apps/api/event";
import { PresenceData, PresenceState, ConnectionInfo, PriorityInfo, DiscordUser } from "../types";

export function usePresence() {
  const [presence, setPresence] = useState<PresenceData | null>(null);
  const [presenceState, setPresenceState] = useState<PresenceState>("Disconnected");
  const [discordUser, setDiscordUser] = useState<DiscordUser | null>(null);
  const [connectionInfo, setConnectionInfo] = useState<ConnectionInfo>({
    connected: false,
    state: "Disconnected",
    last_error: null,
    reconnect_attempts: 0,
  });
  const [priorityInfo, setPriorityInfo] = useState<PriorityInfo>({
    active: false,
    prioritized_app: "",
    foreground_app: "",
  });

  useEffect(() => {
    let active = true;
    let unlistens: UnlistenFn[] = [];

    async function init() {
      try {
        // Listen first, so a change during the initial fetch is not missed.
        const stops = await Promise.all([
          listen<PresenceData | null>("presence-updated", (e) => setPresence(e.payload)),
          listen<PresenceState>("state-changed", (e) => setPresenceState(e.payload)),
          listen<ConnectionInfo>("connection-changed", (e) => setConnectionInfo(e.payload)),
          // Listen for priority mode info from the engine
          listen<PriorityInfo>("priority-info", (e) => setPriorityInfo(e.payload)),
          // Listen for Discord user profile updates from the backend connection
          listen<DiscordUser | null>("discord-user-updated", (e) => setDiscordUser(e.payload)),
        ]);
        if (!active) {
          stops.forEach((stop) => stop());
          return;
        }
        unlistens = stops;

        const [initPresence, initState, initConnection, initUser] = await Promise.all([
          invoke<PresenceData | null>("get_current_presence"),
          invoke<PresenceState>("get_presence_state"),
          invoke<ConnectionInfo>("get_connection_status"),
          invoke<DiscordUser | null>("get_discord_user"),
        ]);
        setPresence(initPresence);
        setPresenceState(initState);
        setConnectionInfo(initConnection);
        setDiscordUser(initUser);
      } catch (error) {
        console.error("Failed to initialize presence hooks:", error);
      }
    }

    init();
    return () => {
      active = false;
      unlistens.forEach((stop) => stop());
    };
  }, []);

  return { presence, presenceState, connectionInfo, priorityInfo, discordUser };
}
