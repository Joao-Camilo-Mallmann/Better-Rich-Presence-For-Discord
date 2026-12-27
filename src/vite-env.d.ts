/// <reference types="vite/client" />

interface ImportMetaEnv {
  /** "true" in `tauri dev` and `tauri build --debug`; the Tauri CLI does not set it otherwise. */
  readonly TAURI_ENV_DEBUG?: string;
}
