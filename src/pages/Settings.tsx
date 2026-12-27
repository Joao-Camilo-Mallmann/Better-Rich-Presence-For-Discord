import { ChevronDown, ChevronUp } from "lucide-react";
import { useEffect, useState } from "react";
import { ClaudeCodeSection } from "../components/ClaudeCodeSection";
import { DetectionDetails, DetectionHint } from "../components/DetectionStatus";
import { Toggle } from "../components/Toggle";
import { describeUpdate, isInstalling } from "../components/UpdateBanner";
import { usePlatformStatus } from "../hooks/usePlatformStatus";
import { Settings as SettingsType, UpdateStatus } from "../types";
import { isValidDiscordApplicationId } from "../utils/discordApplicationId";
import {
  getNumberInputDisplayLength,
  resolveNumberInputDraft,
  stepNumberInputValue,
} from "../utils/numberInput";

/**
 * Settings edited on this view. `global_enabled` (Share switch) and `priority_mode_enabled`
 * (presence mode in the Apps view) are saved where they are changed, never from here.
 */
const EDITABLE_KEYS: (keyof SettingsType)[] = [
  "discord_application_id",
  "use_custom_discord_application_id",
  "autostart_enabled",
  "share_window_titles",
  "let_discord_show_games",
  "claude_code_enabled",
  "claude_code_timeout_minutes",
  "claude_code_show_chat_title",
  "idle_enabled",
  "idle_threshold_minutes",
  "idle_message",
  "debounce_seconds",
  "settle_delay_seconds",
  "update_check_enabled",
];

/** The same builds in which the backend uses the user's own Application ID. */
const IS_DEVELOPMENT_BUILD = import.meta.env.TAURI_ENV_DEBUG === "true";

const NumberInput = ({
  label,
  value,
  onChange,
  min,
  max,
  unit,
}: {
  label: string;
  value: number;
  onChange: (v: number) => void;
  min: number;
  max: number;
  unit: "sec" | "min";
}) => {
  const [draftValue, setDraftValue] = useState(String(value));

  useEffect(() => {
    setDraftValue(String(value));
  }, [value]);

  const currentValue = resolveNumberInputDraft(draftValue, value, min, max);

  const commitDraft = () => {
    const nextValue = resolveNumberInputDraft(draftValue, value, min, max);
    setDraftValue(String(nextValue));
    onChange(nextValue);
  };

  const stepValue = (direction: -1 | 1) => {
    const nextValue = stepNumberInputValue(
      draftValue,
      value,
      direction,
      min,
      max,
    );
    setDraftValue(String(nextValue));
    onChange(nextValue);
  };

  const displayLength = getNumberInputDisplayLength(min, max);

  return (
    <div className="flex shrink-0 items-center gap-1.5">
      <div
        className="neo-number-control"
        style={{ width: `calc(4rem + ${displayLength}ch)` }}
      >
        <input
          aria-label={label}
          className="neo-number-input"
          type="number"
          min={min}
          max={max}
          step={1}
          value={draftValue}
          onChange={(event) => setDraftValue(event.target.value)}
          onBlur={commitDraft}
          onKeyDown={(event) => {
            if (event.key === "ArrowUp" || event.key === "ArrowDown") {
              event.preventDefault();
              stepValue(event.key === "ArrowUp" ? 1 : -1);
            }
          }}
        />
        <div className="neo-number-stepper" role="group" aria-label={`${label} controls`}>
          <button
            type="button"
            className="neo-number-stepper-button"
            aria-label={`Increase ${label}`}
            disabled={currentValue >= max}
            onClick={() => stepValue(1)}
          >
            <span className="neo-number-stepper-content">
              <ChevronUp size={11} strokeWidth={2.75} />
            </span>
          </button>
          <button
            type="button"
            className="neo-number-stepper-button"
            aria-label={`Decrease ${label}`}
            disabled={currentValue <= min}
            onClick={() => stepValue(-1)}
          >
            <span className="neo-number-stepper-content">
              <ChevronDown size={11} strokeWidth={2.75} />
            </span>
          </button>
        </div>
      </div>
      <span aria-hidden="true" className="w-7 text-[12px] font-bold text-muted-ink">
        {unit}
      </span>
    </div>
  );
};

const Group = ({
  title,
  children,
}: {
  title: string;
  children: React.ReactNode;
}) => (
  <section className="flex flex-col gap-2 @[768px]:mb-5 @[768px]:break-inside-avoid">
    <h3 className="text-[12px] font-extrabold font-display uppercase tracking-wider text-muted-ink">
      {title}
    </h3>
    <div
      className="flex flex-col px-4 bg-surface-indigo neo-border neo-shadow-sm divide-y-2 divide-[var(--neo-border-color)]"
      style={{ borderRadius: "8px" }}
    >
      {children}
    </div>
  </section>
);

const SettingRow = ({
  label,
  description,
  children,
}: {
  label: string;
  description?: string;
  children: React.ReactNode;
}) => (
  <div className="flex justify-between items-center gap-4 py-3">
    <div className="flex flex-col gap-0.5 min-w-0">
      <span className="text-[13px] font-semibold text-ink">{label}</span>
      {description && (
        <span className="text-[12px] leading-snug text-muted-ink">
          {description}
        </span>
      )}
    </div>
    {children}
  </div>
);

/** The running version, where the update stands, and the one action that applies. */
const UpdateRow = ({
  status,
  check,
  install,
}: {
  status: UpdateStatus;
  check: () => void;
  install: () => void;
}) => {
  const canInstall = status.available_version !== null;
  return (
    <SettingRow
      label={`Version ${status.current_version}`}
      description={describeUpdate(status)}
    >
      <button
        type="button"
        className="shrink-0 px-2.5 py-1 neo-border-2 neo-press-fixed bg-primary text-white text-[12px] font-extrabold font-display uppercase disabled:opacity-50 disabled:cursor-not-allowed"
        style={{ borderRadius: "4px" }}
        onClick={canInstall ? install : check}
        disabled={status.phase === "checking" || isInstalling(status)}
      >
        <span className="neo-press-fixed__content">
          {canInstall ? "Update now" : "Check now"}
        </span>
      </button>
    </SettingRow>
  );
};

interface SettingsProps {
  settings: SettingsType | null;
  onSave: (settings: SettingsType) => Promise<void>;
  onOpenFirstRunGuide: () => void;
  update: {
    status: UpdateStatus | null;
    check: () => void;
    install: () => void;
  };
}

/** The "Settings" view: grouped behavior settings with one explicit save. */
export function Settings({ settings, onSave, onOpenFirstRunGuide, update }: SettingsProps) {
  const [draft, setDraft] = useState<SettingsType | null>(settings);
  const [isSaving, setIsSaving] = useState(false);
  const [justSaved, setJustSaved] = useState(false);
  const [saveError, setSaveError] = useState<string | null>(null);
  const platformStatus = usePlatformStatus();

  useEffect(() => {
    if (settings && !draft) setDraft(settings);
  }, [settings, draft]);

  if (!settings || !draft) {
    return (
      <div className="text-muted-ink py-16 text-center text-[13px] font-display font-bold uppercase">
        Loading settings…
      </div>
    );
  }

  const set = <K extends keyof SettingsType>(key: K, value: SettingsType[K]) =>
    setDraft({ ...draft, [key]: value });

  const applicationIdInvalid =
    IS_DEVELOPMENT_BUILD &&
    draft.use_custom_discord_application_id &&
    !isValidDiscordApplicationId(draft.discord_application_id);

  const isDirty = EDITABLE_KEYS.some((key) => draft[key] !== settings[key]);

  const handleSave = async () => {
    setSaveError(null);
    // Only the keys edited here come from the draft; the rest (Share switch,
    // presence mode) keep whatever they are right now.
    const edited = Object.fromEntries(EDITABLE_KEYS.map((key) => [key, draft[key]]));
    const next: SettingsType = { ...settings, ...edited };
    setIsSaving(true);
    try {
      await onSave(next);
      setJustSaved(true);
      setTimeout(() => setJustSaved(false), 1500);
    } catch (e) {
      console.error("Failed to save settings:", e);
      setSaveError("Couldn't save your settings. Nothing was changed. Try again.");
    }
    setIsSaving(false);
  };

  let saveLabel = "Save changes";
  if (isSaving) saveLabel = "Saving…";
  else if (justSaved && !isDirty) saveLabel = "Saved";

  return (
    <div className="flex flex-col gap-5">
      {platformStatus?.hint && <DetectionHint hint={platformStatus.hint} />}

      <div className="flex flex-col gap-5 @[768px]:block @[768px]:columns-2 @[768px]:gap-6">
        <Group title="Startup">
          <SettingRow
            label="Start on login"
            description="Open Better RPC in the background when you sign in."
          >
            <Toggle
              label="Start on login"
              checked={draft.autostart_enabled}
              onChange={(v) => set("autostart_enabled", v)}
            />
          </SettingRow>
        </Group>

        <Group title="Discord">
          <SettingRow
            label="Let Discord show my games"
            description="While you play a game Discord recognizes, Better RPC shows nothing and Discord shows the game by itself."
          >
            <Toggle
              label="Let Discord show my games"
              checked={draft.let_discord_show_games}
              onChange={(v) => set("let_discord_show_games", v)}
            />
          </SettingRow>
          {IS_DEVELOPMENT_BUILD && (
            <>
              <SettingRow
                label="Use my own Discord Application ID"
                description="Only in development builds. Released builds always use the ID they were built with."
              >
                <Toggle
                  label="Use my own Discord Application ID"
                  checked={draft.use_custom_discord_application_id}
                  onChange={(v) => set("use_custom_discord_application_id", v)}
                />
              </SettingRow>
              {draft.use_custom_discord_application_id && (
                <SettingRow
                  label="Custom Application ID"
                  description="Copy it from your app's General Information page. It is saved only on this computer."
                >
                  <input
                    aria-label="Custom Discord Application ID"
                    className="w-36 text-right neo-input text-[13px] py-1 pl-2 pr-1"
                    style={{ borderRadius: "6px" }}
                    type="text"
                    inputMode="numeric"
                    autoComplete="off"
                    maxLength={20}
                    placeholder="17–20 digits"
                    value={draft.discord_application_id}
                    onChange={(e) =>
                      set("discord_application_id", e.target.value.replace(/\D/g, "").slice(0, 20))
                    }
                  />
                </SettingRow>
              )}
              {applicationIdInvalid && (
                <p className="pb-3 text-[12px] font-semibold text-red-600">
                  Enter a valid Application ID: 17 to 20 digits.
                </p>
              )}
              <p className="pb-3 text-[12px] leading-snug text-muted-ink">
                {draft.use_custom_discord_application_id
                  ? "Enter only the Application ID, never a Bot Token or Client Secret."
                  : "If this build has no ID, turn this on and enter your own to connect to Discord."}
              </p>
            </>
          )}
        </Group>

        <Group title="Privacy">
          <SettingRow
            label="Show window titles on Discord"
            description="Add page, document, and media titles to your status. Everyone who can see your Discord status can read them. Browsers that can't mark private windows, like Chrome and Brave, never show page titles."
          >
            <Toggle
              label="Show window titles on Discord"
              checked={draft.share_window_titles}
              onChange={(v) => set("share_window_titles", v)}
            />
          </SettingRow>
        </Group>

        <Group title="Claude Code">
          <ClaudeCodeSection />
          <SettingRow
            label="Show active sessions"
            description="Show your live Claude Code session on Discord. With App I'm using, it shows while the Claude app or a terminal is in focus."
          >
            <Toggle
              label="Show active sessions"
              checked={draft.claude_code_enabled}
              onChange={(v) => set("claude_code_enabled", v)}
            />
          </SettingRow>
          {draft.claude_code_enabled && (
            <SettingRow
              label="Show chat title on Discord"
              description="Include the active chat title in your Discord status."
            >
              <Toggle
                label="Show chat title on Discord"
                checked={draft.claude_code_show_chat_title}
                onChange={(v) => set("claude_code_show_chat_title", v)}
              />
            </SettingRow>
          )}
          {draft.claude_code_enabled && (
            <SettingRow
              label="Minutes before timeout"
              description="Switch back to normal app detection after Claude Code is inactive."
            >
              <NumberInput
                label="Minutes before Claude Code session timeout"
                value={draft.claude_code_timeout_minutes}
                onChange={(v) => set("claude_code_timeout_minutes", v)}
                min={1}
                max={60}
                unit="min"
              />
            </SettingRow>
          )}
        </Group>

        <Group title="When you're away">
          <SettingRow
            label="Away status"
            description="Switch to an away message when you stop using the computer."
          >
            <Toggle
              label="Away status"
              checked={draft.idle_enabled}
              onChange={(v) => set("idle_enabled", v)}
            />
          </SettingRow>

          {draft.idle_enabled && (
            <SettingRow label="Minutes before away">
              <NumberInput
                label="Minutes before away"
                value={draft.idle_threshold_minutes}
                onChange={(v) => set("idle_threshold_minutes", v)}
                min={1}
                max={60}
                unit="min"
              />
            </SettingRow>
          )}

          {draft.idle_enabled && (
            <label className="flex flex-col gap-1.5 py-3">
              <span className="text-[13px] font-semibold text-ink">
                Away message
              </span>
              <input
                className="neo-input text-[13px] py-1.5"
                style={{ borderRadius: "6px" }}
                type="text"
                value={draft.idle_message}
                onChange={(e) => set("idle_message", e.target.value)}
              />
            </label>
          )}
        </Group>

        <Group title="Timing">
          <SettingRow
            label="Time between updates"
            description="How long to wait between Discord updates, in seconds (15–60). Discord accepts at most one update every 15 seconds."
          >
            <NumberInput
              label="Time between updates in seconds"
              value={draft.debounce_seconds}
              onChange={(v) => set("debounce_seconds", v)}
              min={15}
              max={60}
              unit="sec"
            />
          </SettingRow>
          <SettingRow
            label="Delay before switching"
            description="How long an app must stay in focus before Discord shows it, in seconds (1–10), so quick switches don't flicker."
          >
            <NumberInput
              label="Delay before switching in seconds"
              value={draft.settle_delay_seconds}
              onChange={(v) => set("settle_delay_seconds", v)}
              min={1}
              max={10}
              unit="sec"
            />
          </SettingRow>
        </Group>

        <Group title="Updates">
          {update.status && (
            <UpdateRow
              status={update.status}
              check={update.check}
              install={update.install}
            />
          )}
          <SettingRow
            label="Check for updates"
            description="Look for a new version on GitHub when the app starts and once a day."
          >
            <Toggle
              label="Check for updates"
              checked={draft.update_check_enabled}
              onChange={(v) => set("update_check_enabled", v)}
            />
          </SettingRow>
        </Group>

        <Group title="Help">
          <SettingRow
            label="First-run guide"
            description="Review how Better Rich Presence connects to Discord and how activity privacy works."
          >
            <button
              type="button"
              className="shrink-0 px-2.5 py-1 neo-border-2 neo-press-fixed bg-surface-indigo text-ink text-[12px] font-extrabold font-display uppercase"
              style={{ borderRadius: "4px" }}
              onClick={onOpenFirstRunGuide}
            >
              <span className="neo-press-fixed__content">Open guide</span>
            </button>
          </SettingRow>
        </Group>

        <Group title="Activity detection">
          <DetectionDetails status={platformStatus} />
        </Group>
      </div>

      {/* Save bar: stays at the bottom while scrolling, from edge to edge of the scroll area.
          The extra pixel covers a gap at display scales like 125%. */}
      <div
        className="sticky -bottom-px mx-[calc(50%-50cqw)] px-[calc(50cqw-50%)] pt-3 pb-4 bg-canvas"
        style={{ borderTop: "3px solid var(--neo-border-color)" }}
      >
        {saveError && (
          <p role="alert" className="mb-2 px-3 py-2 text-[13px] leading-snug font-semibold text-ink-dark bg-danger neo-border-2">
            {saveError}
          </p>
        )}
        <button
          className="w-full neo-btn bg-primary text-white text-[13px] py-2.5 wide:block wide:w-60 wide:ml-auto disabled:opacity-50 disabled:cursor-not-allowed"
          style={{ borderRadius: "6px" }}
          onClick={handleSave}
          disabled={!isDirty || isSaving || applicationIdInvalid}
        >
          {saveLabel}
        </button>
      </div>
    </div>
  );
}
