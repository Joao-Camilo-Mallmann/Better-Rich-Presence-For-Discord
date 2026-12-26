import { invoke } from "@tauri-apps/api/core";
import { Search } from "lucide-react";
import { useEffect, useState } from "react";
import { findCoveringRule } from "../apps/catalog";
import {
  APP_FILTERS,
  type AppFilter,
  type DiscoveredApp,
  type Discovery,
  filterApps,
} from "../apps/discovery";
import { AppRule } from "../types";
import { AppIcon } from "./AppIcon";
import { SegmentedControl } from "./SegmentedControl";

interface AppPickerProps {
  onClose: () => void;
  onSelect: (app: DiscoveredApp) => void;
  existingRules: AppRule[];
}

const INSTALLED_ERROR = "Installed apps could not be listed. Only running apps are shown.";

/** The apps that can be added: running ones at once, installed ones when found. */
function useDiscoveredApps() {
  const [apps, setApps] = useState<DiscoveredApp[]>([]);
  const [notice, setNotice] = useState<string | null>(null);
  const [searching, setSearching] = useState(true);

  useEffect(() => {
    let mounted = true;
    let complete = false;

    // The full list may already be there.
    const showRunning = (running: DiscoveredApp[]) => {
      if (mounted && !complete) setApps(running);
    };

    const loadRunning = async () => {
      try {
        showRunning(await invoke<DiscoveredApp[]>("get_running_processes"));
      } catch (error) {
        console.error("Failed to load running apps:", error);
      }
    };

    const loadAll = async () => {
      try {
        const found = await invoke<Discovery>("discover_applications");
        complete = true;
        if (!mounted) return;
        setApps(found.apps);
        setNotice(found.installed_error);
      } catch (error) {
        console.error("Failed to look for installed apps:", error);
        if (mounted) setNotice(INSTALLED_ERROR);
      }
      // No `finally`: the React Compiler cannot compile try/finally yet.
      if (mounted) setSearching(false);
    };

    loadRunning();
    loadAll();
    return () => {
      mounted = false;
    };
  }, []);

  return { apps, notice, searching };
}

function Spinner({ label }: { label: string }) {
  return (
    <div className="flex flex-col items-center justify-center py-10 gap-3">
      {/* Chunky spinning square */}
      <div
        className="w-6 h-6 neo-border-2 bg-primary"
        style={{ animation: "neo-spin 0.8s linear infinite" }}
      />
      <span className="text-[12px] text-muted-ink font-display font-bold uppercase">
        {label}
      </span>
    </div>
  );
}

function AppRow({
  app,
  isAdded,
  onSelect,
}: {
  app: DiscoveredApp;
  isAdded: boolean;
  onSelect: (app: DiscoveredApp) => void;
}) {
  const isBlocked = isAdded || app.game;
  return (
    <button
      onClick={() => onSelect(app)}
      disabled={isBlocked}
      className={`flex items-center gap-3 px-3 py-2.5 text-left transition-all group neo-border-2 ${
        isBlocked
          ? "opacity-40 cursor-not-allowed bg-transparent"
          : "hover:bg-primary/15 cursor-pointer neo-press bg-surface-onyx/30"
      }`}
      style={{
        borderRadius: "6px",
        boxShadow: isBlocked ? "none" : "3px 3px 0 var(--neo-shadow-color)",
      }}
    >
      <AppIcon
        name={app.process_name}
        className="w-8 h-8 object-contain neo-border-2"
        size={32}
      />
      <div className="flex-1 min-w-0">
        <div className="font-bold text-ink text-sm truncate font-display">
          {app.display_name}
        </div>
        {app.game && !isAdded ? (
          <div className="text-[11px] text-ink">Discord shows this game by itself</div>
        ) : (
          <div className="text-[10px] text-muted-ink font-mono truncate">
            {app.process_name}
          </div>
        )}
      </div>
      {app.running && !isBlocked && (
        <span className="text-[10px] font-bold text-green-accent font-display uppercase">
          Running
        </span>
      )}
      {isAdded ? (
        <span className="text-[11px] font-extrabold text-green-accent flex items-center gap-1 font-display uppercase">
          <span aria-hidden>✓</span> Added
        </span>
      ) : app.game ? (
        <span className="text-[11px] font-extrabold text-ink font-display uppercase">Game</span>
      ) : (
        <span
          className="text-[11px] font-extrabold text-ink opacity-0 group-hover:opacity-100 group-focus-visible:opacity-100 transition-opacity px-2 py-1 neo-border-2 bg-primary font-display uppercase"
          style={{ borderRadius: "4px" }}
        >
          Add
        </span>
      )}
    </button>
  );
}

export function AppPicker({ onClose, onSelect, existingRules }: AppPickerProps) {
  const { apps, notice, searching } = useDiscoveredApps();
  const [search, setSearch] = useState("");
  const [filter, setFilter] = useState<AppFilter>("all");
  const shown = filterApps(apps, filter, search);

  let status = `${shown.length} found`;
  if (searching) status = "Looking for installed apps…";

  return (
    <div
      className="fixed inset-0 bg-black/70 flex items-start justify-center pt-[10vh] px-4 z-50"
      style={{ animation: "neo-bounce-in 0.15s ease-out" }}
      onMouseDown={(e) => {
        // Close only on a click on the backdrop itself, not inside the dialog.
        if (e.target === e.currentTarget) onClose();
      }}
      onKeyDown={(e) => {
        if (e.key === "Escape") onClose();
      }}
    >
      <div
        role="dialog"
        aria-modal="true"
        aria-label="Add an app"
        className="bg-surface-indigo w-full max-w-[500px] flex flex-col overflow-hidden neo-card neo-shadow-heavy"
        style={{ borderRadius: "12px" }}
      >
        <div
          className="relative bg-primary"
          style={{ borderBottom: "3px solid var(--neo-border-color)" }}
        >
          <span className="absolute left-4 top-1/2 -translate-y-1/2 text-white/70 flex items-center pointer-events-none">
            <Search size={20} />
          </span>
          <input
            type="text"
            aria-label="Search apps to add"
            placeholder="Search apps"
            autoFocus
            value={search}
            onChange={(e) => setSearch(e.target.value)}
            className="w-full bg-transparent text-white text-base pl-12 pr-14 py-4 focus:outline-none placeholder:text-white/60 font-display font-bold"
          />
          <button
            onClick={onClose}
            className="absolute right-3 top-1/2 -translate-y-1/2 neo-btn bg-surface-black text-white px-2 py-1 text-[11px]"
            style={{ borderRadius: "4px" }}
            title="Close (Esc)"
            aria-label="Close"
          >
            Esc
          </button>
        </div>

        <div className="px-3 pt-3">
          <SegmentedControl
            label="Which apps to list"
            options={APP_FILTERS}
            value={filter}
            onChange={setFilter}
            fullWidth
            compact
          />
        </div>

        <div className="max-h-[350px] overflow-y-auto flex flex-col">
          {shown.length > 0 && (
            <div className="p-2 flex flex-col gap-1">
              {shown.map((app) => (
                <AppRow
                  key={app.process_name}
                  app={app}
                  isAdded={findCoveringRule(existingRules, app.process_name) !== undefined}
                  onSelect={onSelect}
                />
              ))}
            </div>
          )}
          {shown.length === 0 && searching && <Spinner label="Looking for apps…" />}
          {shown.length === 0 && !searching && (
            <div className="text-center py-10 px-4 flex flex-col items-center">
              <Search size={32} className="mb-2 text-muted-ink" />
              <p className="text-[13px] text-muted-ink">
                No app matches. An app that is missing here appears once it is running.
              </p>
            </div>
          )}
        </div>

        <div
          className="px-4 py-2 flex justify-between items-center gap-3 text-[11px] text-muted-ink font-display font-bold bg-surface-black"
          style={{ borderTop: "3px solid var(--neo-border-color)" }}
        >
          <span>{notice}</span>
          <span role="status" className="shrink-0 uppercase">
            {status}
          </span>
        </div>
      </div>
    </div>
  );
}
