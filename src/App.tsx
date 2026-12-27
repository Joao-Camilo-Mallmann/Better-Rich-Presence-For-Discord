import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { Copy, Minus, Square, X } from "lucide-react";
import { useEffect, useRef, useState } from "react";
import { getBandState, StatusBand } from "./components/StatusBand";
import { FirstRunGuide } from "./components/FirstRunGuide";
import { UpdateBanner } from "./components/UpdateBanner";
import { usePresence } from "./hooks/usePresence";
import { useSettings } from "./hooks/useSettings";
import { useUpdate } from "./hooks/useUpdate";
import { useIsWide } from "./hooks/useIsWide";
import { useWindowMaximized } from "./hooks/useWindowMaximized";
import { Apps } from "./pages/Apps";
import { Dashboard } from "./pages/Dashboard";
import { Settings } from "./pages/Settings";
import type { Settings as SettingsType } from "./types";

const appWindow = getCurrentWindow();

type View = "now" | "apps" | "settings";

const VIEWS: { id: View; label: string }[] = [
  { id: "now", label: "Now" },
  { id: "apps", label: "Apps" },
  { id: "settings", label: "Settings" },
];

/** Content column shared by the tab bar and the views, so both line up when the window is wide. */
const COLUMN = "w-full max-w-[560px] mx-auto px-4 wide:max-w-[860px] wide:px-6";

const windowButton =
  "w-6 h-6 flex items-center justify-center neo-border-2 neo-press-fixed";

function App() {
  const { settings, updateSettings } = useSettings();
  const { presenceState, connectionInfo } = usePresence();
  const update = useUpdate();
  const isMaximized = useWindowMaximized();
  const isWide = useIsWide();
  const [view, setView] = useState<View>("now");
  // A wide window always shows Now beside the other views, so it needs no tab there.
  // Apps then stays selected when the window gets narrow: it may hold unsaved text.
  if (isWide && view === "now") setView("apps");
  const tabs = isWide ? VIEWS.filter((v) => v.id !== "now") : VIEWS;
  /** Whether the user closed or opened the guide. Until then the settings decide. */
  const [guideChoice, setGuideChoice] = useState<boolean>();
  const isFirstRunGuideOpen = guideChoice ?? settings?.onboarding_completed === false;
  // Kept with the settings it was about: any later change of them outdates it.
  const [failedSave, setFailedSave] = useState<{ message: string; settings: SettingsType }>();
  // Saved files that could not be read at startup.
  const [notices, setNotices] = useState<string[]>([]);
  const tabRefs = useRef<(HTMLButtonElement | null)[]>([]);
  const mainRef = useRef<HTMLElement>(null);
  const nowRef = useRef<HTMLElement>(null);

  // Every view opens at its top. Apps and Settings share one scroll area.
  const selectView = (next: View) => {
    if (next === view) return;
    setView(next);
    mainRef.current?.scrollTo({ top: 0 });
    if (!isWide) nowRef.current?.scrollTo({ top: 0 });
  };

  const sharing = settings?.global_enabled ?? true;
  const bandState = getBandState(sharing, presenceState, connectionInfo);

  /** Saves a control that has no save button, and says so when that fails. */
  const saveNow = async (change: Partial<SettingsType>, message: string) => {
    if (!settings) return;
    try {
      await updateSettings({ ...settings, ...change });
    } catch {
      // `updateSettings` already logged it and restored the previous settings.
      setFailedSave({ message, settings });
    }
  };

  const handleSharingChange = (checked: boolean) =>
    saveNow(
      { global_enabled: checked },
      `Couldn't save that. Sharing is still ${checked ? "off" : "on"}. Try again.`,
    );

  const handlePriorityModeChange = (priorityMode: boolean) => {
    if (settings?.priority_mode_enabled === priorityMode) return;
    saveNow(
      { priority_mode_enabled: priorityMode },
      "Couldn't save that. Nothing was changed. Try again.",
    );
  };

  const closeFirstRunGuide = () => {
    setGuideChoice(false);
    if (!settings || settings.onboarding_completed) return;
    // `updateSettings` logs a failure. The guide then opens again at the next start.
    updateSettings({ ...settings, onboarding_completed: true }).catch(() => {});
  };

  const selectViewAt = (index: number) => {
    const next = (index + tabs.length) % tabs.length;
    selectView(tabs[next].id);
    tabRefs.current[next]?.focus();
  };

  const handleTabKeyDown = (e: React.KeyboardEvent, index: number) => {
    if (e.key === "ArrowRight") selectViewAt(index + 1);
    else if (e.key === "ArrowLeft") selectViewAt(index - 1);
    else if (e.key === "Home") selectViewAt(0);
    else if (e.key === "End") selectViewAt(tabs.length - 1);
    else return;
    e.preventDefault();
  };

  useEffect(() => {
    document.title = "Better Rich Presence";
  }, []);

  useEffect(() => {
    invoke<string[]>("get_startup_notices").then(setNotices).catch(console.error);
  }, []);

  useEffect(() => {
    document.documentElement.setAttribute("data-theme", "dark");
  }, []);

  // All views stay mounted; only the selected one, and Now in a wide window, is visible.
  const nowPanel = (
    <section
      key="now"
      ref={nowRef}
      id="panel-now"
      role={isWide ? "region" : "tabpanel"}
      aria-label="Now"
      hidden={!isWide && view !== "now"}
      className="flex-1 min-h-0 overflow-y-auto wide:row-span-2 wide:border-r-[3px] wide:border-[var(--neo-border-color)]"
    >
      <div className={`${COLUMN} pt-5 pb-6 wide:min-h-full wide:pt-4 wide:pb-5 wide:flex wide:flex-col wide:justify-center min-[1600px]:[zoom:1.2]`}>
        <Dashboard bandState={bandState} />
      </div>
    </section>
  );

  const tabList = (
    <div key="tabs" className="neo-tabs shrink-0">
      <div
        role="tablist"
        aria-label="Views"
        className="flex w-full max-w-[860px] mx-auto wide:px-6"
      >
        {tabs.map((v, i) => (
          <button
            key={v.id}
            ref={(el) => {
              tabRefs.current[i] = el;
            }}
            id={`tab-${v.id}`}
            role="tab"
            aria-selected={view === v.id}
            aria-controls={`panel-${v.id}`}
            tabIndex={view === v.id ? 0 : -1}
            onClick={() => selectView(v.id)}
            onKeyDown={(e) => handleTabKeyDown(e, i)}
            className="neo-tab flex-1 wide:flex-none wide:min-w-36"
          >
            {v.label}
          </button>
        ))}
      </div>
    </div>
  );

  const otherPanels = (
    // The Settings view has a save bar at the bottom: focus scrolls clear of it.
    <main
      key="others"
      ref={mainRef}
      hidden={view === "now"}
      className={`@container flex-1 min-h-0 overflow-y-auto overflow-x-hidden ${view === "settings" ? "scroll-pb-40" : ""}`}
    >
      <div className={`${COLUMN} pt-5`}>
        <section
          id="panel-apps"
          role="tabpanel"
          className="pb-6"
          aria-labelledby="tab-apps"
          hidden={view !== "apps"}
        >
          <Apps
            priorityMode={settings?.priority_mode_enabled ?? true}
            onPriorityModeChange={handlePriorityModeChange}
          />
        </section>
        <section
          id="panel-settings"
          role="tabpanel"
          aria-labelledby="tab-settings"
          hidden={view !== "settings"}
        >
          <Settings
            settings={settings}
            onSave={updateSettings}
            update={update}
            onOpenFirstRunGuide={() => setGuideChoice(true)}
          />
        </section>
      </div>
    </main>
  );

  return (
    <div className="w-full h-screen flex flex-col bg-canvas text-ink overflow-hidden">
      {/* ── Title bar: one row at every width ── */}
      <header
        data-tauri-drag-region
        className="shrink-0 flex items-center justify-between gap-3 px-4 py-2.5 bg-surface-indigo select-none cursor-default"
        style={{ borderBottom: "3px solid var(--neo-border-color)" }}
      >
        <div data-tauri-drag-region className="flex items-center gap-2 min-w-0">
          <img
            data-tauri-drag-region
            src="/logo.png"
            alt=""
            className="w-6 h-6 object-contain shrink-0"
          />
          <h1
            data-tauri-drag-region
            className="text-[15px] font-extrabold tracking-tight text-ink font-display uppercase truncate"
          >
            Better RPC
          </h1>
        </div>

        <div className="flex gap-2 shrink-0">
          <button
            type="button"
            onClick={() => appWindow.minimize()}
            className={`${windowButton} bg-yellow-accent text-ink-dark`}
            style={{ borderRadius: "4px" }}
            title="Minimize"
            aria-label="Minimize"
          >
            <span className="neo-press-fixed__content">
              <Minus size={12} strokeWidth={3.5} />
            </span>
          </button>
          <button
            type="button"
            onClick={() => appWindow.toggleMaximize()}
            className={`${windowButton} bg-green-accent text-ink-dark`}
            style={{ borderRadius: "4px" }}
            title={isMaximized ? "Restore" : "Maximize"}
            aria-label={isMaximized ? "Restore" : "Maximize"}
          >
            <span className="neo-press-fixed__content">
              {isMaximized ? (
                <Copy size={11} strokeWidth={3} className="-scale-x-100" />
              ) : (
                <Square size={11} strokeWidth={3} />
              )}
            </span>
          </button>
          <button
            type="button"
            onClick={() => appWindow.close()}
            className={`${windowButton} bg-danger text-white`}
            style={{ borderRadius: "4px" }}
            title="Close"
            aria-label="Close"
          >
            <span className="neo-press-fixed__content">
              <X size={13} strokeWidth={3.5} />
            </span>
          </button>
        </div>
      </header>

      {/* ── Status band: what Discord shows right now ── */}
      <StatusBand
        state={bandState}
        sharing={sharing}
        onSharingChange={handleSharingChange}
      />

      {failedSave && failedSave.settings === settings && (
        <p
          role="alert"
          className="shrink-0 px-4 py-2 text-[13px] leading-snug font-semibold text-ink-dark bg-danger"
          style={{ borderBottom: "3px solid var(--neo-border-color)" }}
        >
          {failedSave.message}
        </p>
      )}

      {notices.map((notice) => (
        <div
          key={notice}
          role="alert"
          className="shrink-0 flex items-start gap-3 px-4 py-2 text-[13px] leading-snug font-semibold text-ink-dark bg-yellow-accent"
          style={{ borderBottom: "3px solid var(--neo-border-color)" }}
        >
          <p className="flex-1 min-w-0 select-text [overflow-wrap:anywhere]">{notice}</p>
          <button
            type="button"
            className="shrink-0 px-2.5 py-1 neo-border-2 neo-press bg-surface-black text-ink text-[12px] font-extrabold font-display uppercase"
            style={{ borderRadius: "4px" }}
            onClick={() => setNotices(notices.filter((other) => other !== notice))}
          >
            Got it
          </button>
        </div>
      ))}

      {/* ── Update banner: only while a newer version is on offer ── */}
      <UpdateBanner
        status={update.status}
        onInstall={update.install}
        onDismiss={update.dismiss}
      />

      <div className="flex-1 min-h-0 flex flex-col dot-grid wide:grid wide:grid-cols-[minmax(372px,2fr)_3fr] wide:grid-rows-[auto_minmax(0,1fr)]">
        {/* In the order they are read: beside the others, Now comes first. */}
        {isWide ? [nowPanel, tabList, otherPanels] : [tabList, nowPanel, otherPanels]}
      </div>
      {isFirstRunGuideOpen && <FirstRunGuide onClose={closeFirstRunGuide} />}
    </div>
  );
}

export default App;
