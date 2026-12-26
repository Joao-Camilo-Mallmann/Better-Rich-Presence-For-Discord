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

export interface AppGroups {
  open: DiscoveredApp[];
  installed: DiscoveredApp[];
  /** Already in the user's list. */
  added: DiscoveredApp[];
  games: DiscoveredApp[];
  /** Installed, not open, and not in the catalog: mostly helpers and settings
   *  programs, so the picker folds them away. */
  others: DiscoveredApp[];
}

/** Sorts the apps that match the search into the picker's groups. Each app is in
 *  one group. The process name is searched too, for people who know it. */
export function groupApps(
  apps: DiscoveredApp[],
  search: string,
  isAdded: (app: DiscoveredApp) => boolean,
  isKnown: (app: DiscoveredApp) => boolean,
): AppGroups {
  const text = search.trim().toLowerCase();
  const groups: AppGroups = { open: [], installed: [], added: [], games: [], others: [] };
  for (const app of apps) {
    const matches =
      app.display_name.toLowerCase().includes(text) ||
      app.process_name.toLowerCase().includes(text);
    if (!matches) continue;
    if (isAdded(app)) groups.added.push(app);
    else if (app.game) groups.games.push(app);
    else if (app.running) groups.open.push(app);
    else if (isKnown(app)) groups.installed.push(app);
    else groups.others.push(app);
  }
  return groups;
}

/** Names that more than one app has, so the file name has to tell them apart. */
export function sharedNames(apps: DiscoveredApp[]): Set<string> {
  const seen = new Set<string>();
  const shared = new Set<string>();
  for (const { display_name } of apps) {
    if (seen.has(display_name)) shared.add(display_name);
    seen.add(display_name);
  }
  return shared;
}
