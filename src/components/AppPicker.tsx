import { invoke } from "@tauri-apps/api/core";
import { ChevronRight, Plus, Search, X } from "lucide-react";
import { useEffect, useLayoutEffect, useRef, useState } from "react";
import { findByExecutable, findCoveringRule } from "../apps/catalog";
import {
  type DiscoveredApp,
  type Discovery,
  groupApps,
  sharedNames,
} from "../apps/discovery";
import { AppRule } from "../types";
import { AppIcon } from "./AppIcon";

interface AppPickerProps {
  onClose: () => void;
  /** Adds an app that is not in the list yet. */
  onAdd: (app: DiscoveredApp) => void;
  /** Opens the card of an app that is. */
  onOpen: (rule: AppRule) => void;
  existingRules: AppRule[];
}

/** The apps that can be added: open ones at once, the rest when found. They are
 *  looked up again when the window gets focus, because the user may have opened
 *  the missing app meanwhile. */
function useDiscoveredApps() {
  const [apps, setApps] = useState<DiscoveredApp[]>([]);
  const [searching, setSearching] = useState(true);
  const [failed, setFailed] = useState(false);

  useEffect(() => {
    let mounted = true;
    let complete = false;

    // The full list may already be there.
    const showOpen = (open: DiscoveredApp[]) => {
      if (mounted && !complete) setApps(open);
    };

    const loadOpen = async () => {
      try {
        showOpen(await invoke<DiscoveredApp[]>("get_running_processes"));
      } catch (error) {
        console.error("Failed to load open apps:", error);
      }
    };

    const loadAll = async () => {
      setSearching(true);
      try {
        const found = await invoke<Discovery>("discover_applications");
        complete = true;
        if (!mounted) return;
        setApps(found.apps);
        setFailed(found.installed_error !== null);
      } catch (error) {
        console.error("Failed to look for installed apps:", error);
        // After a complete list, a failed refresh leaves that list on screen.
        if (mounted && !complete) setFailed(true);
      }
      // No `finally`: the React Compiler cannot compile try/finally yet.
      if (mounted) setSearching(false);
    };

    loadOpen();
    loadAll();
    window.addEventListener("focus", loadAll);
    return () => {
      mounted = false;
      window.removeEventListener("focus", loadAll);
    };
  }, []);

  return { apps, searching, failed };
}

const noteCls = "px-1 text-[12px] leading-snug text-muted-ink";
/** Two columns on a wide window, read row by row. */
const listCls = "flex flex-col gap-2 pr-1 wide:grid wide:grid-cols-2 wide:gap-x-3";

/** One headed group of the list. */
function Group({
  title,
  note,
  children,
}: {
  title: string;
  note?: string;
  children?: React.ReactNode;
}) {
  return (
    <section className="flex flex-col gap-1.5">
      <h3 className="px-1 text-[12px] font-extrabold font-display uppercase tracking-wider text-ink">
        {title}
      </h3>
      {note && <p className={noteCls}>{note}</p>}
      {children && <ul className={listCls}>{children}</ul>}
    </section>
  );
}

interface AppNameProps {
  app: DiscoveredApp;
  /** Another app has the same name, so the file name is shown too. */
  isShared: boolean;
}

function AppName({ app, isShared }: AppNameProps) {
  return (
    <>
      <span
        className="w-8 h-8 shrink-0 flex items-center justify-center overflow-hidden bg-surface-black"
        style={{ borderRadius: "5px" }}
      >
        <AppIcon
          name={app.process_name}
          label={app.display_name}
          className="object-contain"
          size={22}
        />
      </span>
      <span className="flex-1 min-w-0 flex flex-col">
        <span className="text-[14px] font-bold font-display text-ink truncate">
          {app.display_name}
        </span>
        {isShared && (
          <span className="text-[11px] text-muted-ink group-hover:text-white truncate">{app.process_name}</span>
        )}
      </span>
    </>
  );
}

/** An app that can be pressed: to add it, or to open its card. */
function AppButton({
  app,
  isShared,
  isAdded,
  onPress,
}: AppNameProps & { isAdded: boolean; onPress: () => void }) {
  return (
    <li>
      <button
        type="button"
        onClick={onPress}
        aria-label={`${isAdded ? "Edit" : "Add"} ${app.display_name}${isShared ? ` (${app.process_name})` : ""}`}
        className="w-full h-full flex items-center gap-3 px-2.5 py-2 text-left bg-surface-onyx neo-border-2 neo-press hover:bg-primary group"
        style={{ borderRadius: "6px", boxShadow: "3px 3px 0 var(--neo-shadow-color)" }}
      >
        <AppName app={app} isShared={isShared} />
        {isAdded ? (
          <ChevronRight size={16} strokeWidth={3} aria-hidden className="shrink-0 text-ink" />
        ) : (
          <Plus size={16} strokeWidth={3.5} aria-hidden className="shrink-0 text-ink" />
        )}
      </button>
    </li>
  );
}

/** The dialog that adds an app to the list. */
export function AppPicker({ onClose, onAdd, onOpen, existingRules }: AppPickerProps) {
  const { apps, searching, failed } = useDiscoveredApps();
  const [search, setSearch] = useState("");
  const [showOthers, setShowOthers] = useState(false);
  const dialogRef = useRef<HTMLDialogElement>(null);
  const searchRef = useRef<HTMLInputElement>(null);

  // A modal dialog keeps the keyboard inside, closes with Escape, and gives focus
  // back when it closes. That needs it to close before React removes it.
  useLayoutEffect(() => {
    const dialog = dialogRef.current;
    dialog?.showModal();
    searchRef.current?.focus();
    return () => dialog?.close();
  }, []);

  const ruleFor = (app: DiscoveredApp) => findCoveringRule(existingRules, app.process_name);
  const groups = groupApps(
    apps,
    search,
    (app) => ruleFor(app) !== undefined,
    (app) => findByExecutable(app.process_name) !== undefined,
  );
  const shared = sharedNames(apps);
  const found =
    groups.open.length +
    groups.installed.length +
    groups.added.length +
    groups.games.length +
    groups.others.length;
  const text = search.trim();
  // A search looks everywhere, so its results are never folded away.
  const othersOpen = showOthers || text !== "";
  // A game never becomes an app to add, however often it is opened.
  const onlyGames = found > 0 && found === groups.games.length;

  const openCard = (app: DiscoveredApp) => {
    const rule = ruleFor(app);
    if (rule) onOpen(rule);
  };

  const renderButtons = (list: DiscoveredApp[], isAdded: boolean) =>
    list.map((app) => (
      <AppButton
        key={app.process_name}
        app={app}
        isShared={shared.has(app.display_name)}
        isAdded={isAdded}
        onPress={() => (isAdded ? openCard(app) : onAdd(app))}
      />
    ));

  let status = `${found} apps`;
  if (searching) status = "Looking for more apps";
  else if (found === 0) status = "No app found";

  return (
    <dialog
      ref={dialogRef}
      aria-labelledby="app-picker-title"
      className="m-auto motion-safe:animate-[neo-bounce-in_0.15s_ease-out] w-[calc(100%-32px)] max-w-[460px] wide:max-w-[720px] h-[min(560px,calc(100%-32px))] wide:h-[min(720px,calc(100%-32px))] max-h-none flex flex-col overflow-hidden bg-surface-indigo text-ink neo-card neo-shadow-heavy backdrop:bg-black/70"
      style={{ borderRadius: "12px" }}
      onCancel={(event) => {
        event.preventDefault();
        onClose();
      }}
      onMouseDown={(event) => {
        // The backdrop belongs to the dialog element itself.
        if (event.target === event.currentTarget) onClose();
      }}
    >
        <div
          className="shrink-0 flex flex-col gap-3 p-4 bg-primary"
          style={{ borderBottom: "3px solid var(--neo-border-color)" }}
        >
          <div className="flex items-center justify-between gap-3">
            <h2
              id="app-picker-title"
              className="text-[15px] font-extrabold font-display uppercase text-ink"
            >
              Add an app
            </h2>
            <button
              type="button"
              onClick={onClose}
              className="w-8 h-8 flex items-center justify-center bg-surface-onyx text-ink neo-border-2 hover:bg-danger transition-colors"
              style={{ borderRadius: "4px" }}
              aria-label="Close"
              title="Close (Esc)"
            >
              <X size={16} strokeWidth={3} />
            </button>
          </div>
          <label
            className="relative neo-border-2 bg-surface-onyx focus-within:outline-[3px] focus-within:outline-offset-0 focus-within:outline-white"
            style={{ borderRadius: "8px" }}
          >
            <span className="sr-only">Search by app name</span>
            <span className="absolute left-3 top-1/2 -translate-y-1/2 text-muted-ink pointer-events-none">
              <Search size={16} />
            </span>
            <input
              ref={searchRef}
              type="text"
              placeholder="Search by name"
              value={search}
              onChange={(e) => setSearch(e.target.value)}
              className="w-full bg-transparent text-ink text-[14px] pl-10 pr-3 py-2.5 focus:outline-none placeholder:text-muted-ink"
            />
          </label>
        </div>

        <div className="flex-1 min-h-0 overflow-y-auto flex flex-col gap-5 p-4">
          {groups.open.length > 0 && (
            <Group title="Open now">{renderButtons(groups.open, false)}</Group>
          )}

          {(groups.installed.length > 0 || searching) && (
            <Group
              title="On this computer"
              note={searching ? "Looking for the rest of your apps…" : undefined}
            >
              {renderButtons(groups.installed, false)}
            </Group>
          )}

          {groups.added.length > 0 && (
            <Group title="Already in your list">{renderButtons(groups.added, true)}</Group>
          )}

          {groups.games.length > 0 && (
            <Group
              title="Games"
              note="Nothing to add here: Discord shows these by itself while you play."
            >
              {groups.games.map((app) => (
                <li key={app.process_name} className="flex items-center gap-3 px-2.5 py-1.5">
                  <AppName app={app} isShared={shared.has(app.display_name)} />
                </li>
              ))}
            </Group>
          )}

          {groups.others.length > 0 && (
            <section className="flex flex-col gap-2">
              <button
                type="button"
                onClick={() => setShowOthers(!showOthers)}
                disabled={text !== ""}
                aria-expanded={othersOpen}
                className="self-start flex items-center gap-1 px-1 text-[12px] font-extrabold font-display uppercase tracking-wider text-ink"
              >
                <ChevronRight
                  size={14}
                  strokeWidth={3}
                  aria-hidden
                  className={`transition-transform ${othersOpen ? "rotate-90" : ""}`}
                />
                Other programs ({groups.others.length})
              </button>
              {othersOpen && (
                <ul className={listCls}>{renderButtons(groups.others, false)}</ul>
              )}
            </section>
          )}

          {!searching && found === 0 && text !== "" && (
            <p className="px-1 text-[13px] leading-snug text-ink">
              <strong className="block pb-1 text-[14px]">No app found for “{text}”.</strong>
              Try another word, or open the app and come back.
            </p>
          )}
          {!searching && !onlyGames && (found > 0 || text === "") && (
            <p className={noteCls}>
              {failed ? "Only open apps could be listed." : "Is an app missing?"} Open it and
              come back, and it will appear here.
            </p>
          )}
        </div>

        <p role="status" className="sr-only">
          {status}
        </p>
    </dialog>
  );
}
