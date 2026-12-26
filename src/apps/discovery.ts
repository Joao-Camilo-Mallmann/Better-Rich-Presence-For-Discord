import type { SegmentedOption } from "../components/SegmentedControl";

/** An app the picker offers. Mirrors `DiscoveredApp` in `domain/discovery.rs`. */
export interface DiscoveredApp {
  process_name: string;
  display_name: string;
  installed: boolean;
  running: boolean;
  /** Discord shows it by itself, so it cannot be added. */
  game: boolean;
}

/** Result of `discover_applications`. */
export interface Discovery {
  apps: DiscoveredApp[];
  /** Set when only running apps could be listed. */
  installed_error: string | null;
}

export type AppFilter = "all" | "running" | "installed";

export const APP_FILTERS: SegmentedOption<AppFilter>[] = [
  { value: "all", label: "All" },
  { value: "running", label: "Running" },
  { value: "installed", label: "Installed" },
];

/** Apps of one kind whose name or process name contains the search text. */
export function filterApps(
  apps: DiscoveredApp[],
  filter: AppFilter,
  search: string,
): DiscoveredApp[] {
  const text = search.trim().toLowerCase();
  return apps.filter((app) => {
    if (filter === "running" && !app.running) return false;
    if (filter === "installed" && !app.installed) return false;
    return (
      app.display_name.toLowerCase().includes(text) ||
      app.process_name.toLowerCase().includes(text)
    );
  });
}
