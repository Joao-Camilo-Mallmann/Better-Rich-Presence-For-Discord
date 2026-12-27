import { useState, useEffect, useRef } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { Settings } from "../types";
import { enable, disable, isEnabled } from "@tauri-apps/plugin-autostart";

export function useSettings() {
  const [settings, setSettings] = useState<Settings | null>(null);
  const [loading, setLoading] = useState(true);
  /** What is saved; `settings` also shows a change that is still being saved. */
  const saved = useRef<Settings | null>(null);
  const lastSave = useRef<Promise<void>>(Promise.resolve());

  const fetchSettings = async () => {
    try {
      setLoading(true);
      const data = await invoke<Settings>("get_settings");
      // Sync autostart plugin state with settings
      try {
        const autostartActive = await isEnabled();
        // Keep settings object in sync with actual system state
        if (autostartActive !== data.autostart_enabled) data.autostart_enabled = autostartActive;
      } catch (e) {
        console.warn("Could not check autostart status", e);
      }
      saved.current = data;
      setSettings(data);
    } catch (error) {
      console.error("Failed to fetch settings:", error);
    }
    // No `finally`: the React Compiler cannot compile try/finally yet.
    setLoading(false);
  };

  useEffect(() => {
    fetchSettings();
    const unlistenPromise = listen<Settings>("settings-updated", (event) => {
      saved.current = event.payload;
      setSettings(event.payload);
    });
    return () => {
      unlistenPromise.then((unlisten) => unlisten());
    };
  }, []);

  const setAutostart = (on: boolean) => (on ? enable() : disable());

  const save = async (newSettings: Settings) => {
    const previous = saved.current;
    // Computed outside `try`: the React Compiler cannot compile logical or
    // conditional expressions inside try/catch yet.
    const autostartChanged =
      previous !== null && previous.autostart_enabled !== newSettings.autostart_enabled;
    try {
      // Handle autostart plugin
      if (autostartChanged) await setAutostart(newSettings.autostart_enabled);
      await invoke("update_settings", { settings: newSettings });
      saved.current = newSettings;
    } catch (error) {
      console.error("Failed to update settings:", error);
      setSettings(previous);
      // Undone too, so that a failed save changes nothing.
      if (autostartChanged) await setAutostart(!newSettings.autostart_enabled).catch(console.error);
      throw error;
    }
  };

  const updateSettings = (newSettings: Settings) => {
    // Shown at once, so a second change made while this one is still saving builds on it.
    setSettings(newSettings);
    // One after the other, so that a save that fails does not undo a later one.
    const result = lastSave.current.then(() => save(newSettings));
    lastSave.current = result.catch(() => {});
    return result;
  };

  return { settings, loading, updateSettings, refresh: fetchSettings };
}
