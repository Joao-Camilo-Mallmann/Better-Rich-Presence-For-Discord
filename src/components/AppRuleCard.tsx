import { ChevronDown, ChevronRight, ChevronUp, Pencil, Trash2 } from "lucide-react";
import { useEffect, useId, useRef, useState } from "react";
import { CLAUDE_CODE_RULE_ID, findByExecutable } from "../apps/catalog";
import { AppRule, PresenceData } from "../types";
import { AppIcon } from "./AppIcon";
import { SegmentedControl, type SegmentedOption } from "./SegmentedControl";
import { Toggle } from "./Toggle";

interface AppRuleCardProps {
  rule: AppRule;
  index: number;
  totalRules: number;
  /** False while the list is filtered: positions are hidden and moving is disabled. */
  canReorder: boolean;
  /** Set when the app was picked in the picker; a new value for each time. */
  pick?: object | null;
  /** Said in the editor of an app that was just added. */
  addedNote?: string;
  onEditorClose?: () => void;
  /** True while this card is being dragged. */
  lifted?: boolean;
  /** Says whether the change was saved. */
  onUpdate: (rule: AppRule) => Promise<boolean>;
  onDelete: (processName: string) => void;
  /** `origin` is the control that asked for the move, so focus can return to it. */
  onMoveUp: (origin: HTMLElement) => void;
  onMoveDown: (origin: HTMLElement) => void;
  onMoveTo: (newIndex: number) => void;
  /** Live preview line, used only by the Claude Code entry. */
  claudeCodeLine?: string;
  /** The presence shown right now, when it carries a language badge. */
  livePresence?: PresenceData | null;
}

/** Whether the live presence (named by its `large_text`, e.g. "Visual Studio
 *  Code" or a custom rule's display name) belongs to the app this rule matches. */
function isLiveFor(
  processName: string,
  displayName: string,
  presenceName: string,
): boolean {
  const target = presenceName.trim().toLowerCase();
  if (!target) return false;
  if (displayName.trim().toLowerCase() === target) {
    return true;
  }
  const app = findByExecutable(processName);
  return app !== undefined && app.name.toLowerCase() === target;
}

/** Categories whose window title may be shown. Must match
 *  `category_may_share_title` in `domain/title_privacy.rs`. */
const TITLE_CATEGORIES = ["browser", "productivity", "design", "developer", "media"];

/** Browsers that mark private windows in the title. Must match
 *  `classify_browser_window` in `domain/browser.rs`. */
const TITLE_BROWSERS = ["firefox", "librewolf", "zen", "edge"];

/** Empty when the app can show its window title; otherwise the reason it cannot. */
function titleLockReason(processName: string): string {
  const app = findByExecutable(processName);
  if (!app) {
    return "Shown only if you add it above.";
  }
  if (app.category === "editor") {
    return "Editors show the open file and workspace instead.";
  }
  if (app.category === "browser" && !TITLE_BROWSERS.includes(app.id)) {
    return "Never shown. This browser doesn't mark private windows.";
  }
  if (!TITLE_CATEGORIES.includes(app.category)) {
    return "Never shown for this kind of app.";
  }
  return "";
}

type TitleChoice = "follow" | "show" | "hide";

const TITLE_CHOICES: SegmentedOption<TitleChoice>[] = [
  { value: "follow", label: "Default", hint: "Use your choice in Settings → Privacy." },
  {
    value: "show",
    label: "Show",
    hint: "Show this app's window title. Everyone who can see your Discord status can read it.",
  },
  { value: "hide", label: "Hide", hint: "Never show this app's window title." },
];

/** Placeholders the Insert buttons add, with the tooltip that explains each. */
const PLACEHOLDERS = [
  {
    token: "{title}",
    name: "Window title",
    hint: "The window title. Left out for private windows, terminals, mail and chat apps, and titles with an email, link, or path.",
  },
  { token: "{file}", name: "File name", hint: "The file that is open." },
];

function titleChoiceValue(choice: boolean | null | undefined): TitleChoice {
  if (choice === true) return "show";
  if (choice === false) return "hide";
  return "follow";
}

function titleChoiceFromValue(value: TitleChoice): boolean | null {
  if (value === "show") return true;
  if (value === "hide") return false;
  return null;
}

/** Whether the first line only says the app's name. */
function hasDefaultDetails(rule: AppRule): boolean {
  const details = rule.details.trim().toLowerCase();
  return details === "" || details === rule.display_name.trim().toLowerCase();
}

/** Whether the rule has no text of its own, so Discord shows automatic text. Must
 *  match `rule_has_default_text` in `domain/presence.rs`. */
function hasDefaultRuleText(rule: AppRule): boolean {
  const state = rule.state.trim().toLowerCase();
  return hasDefaultDetails(rule) && (state === "" || state === "working");
}

/** What the editor starts with. Text that is not the user's is left out: a first
 *  line with only the name, and "Working" under it. */
function editableRule(rule: AppRule): AppRule {
  return {
    ...rule,
    details: hasDefaultDetails(rule) ? "" : rule.details,
    state: hasDefaultRuleText(rule) ? "" : rule.state,
  };
}

/** Whether a field under "More options" is in use. */
function usesMoreOptions(rule: AppRule): boolean {
  return (
    (rule.large_image !== "" && rule.large_image !== "auto") || Boolean(rule.client_id)
  );
}

/** The "Insert" row: buttons that add a placeholder, sharing one tooltip below the row. */
function InsertPlaceholders({ onInsert }: { onInsert: (token: string) => void }) {
  const hintId = useId();
  const [hovered, setHovered] = useState<string | null>(null);
  const [focused, setFocused] = useState<string | null>(null);
  const [dismissed, setDismissed] = useState(false);

  const shownToken = hovered ?? focused;
  let shownHint: string | undefined;
  if (!dismissed && shownToken !== null) {
    shownHint = PLACEHOLDERS.find((p) => p.token === shownToken)?.hint;
  }

  // Escape hides the tooltip even when it only shows because of the pointer.
  const hintShown = shownHint !== undefined;
  useEffect(() => {
    if (!hintShown) return;
    const hideOnEscape = (event: KeyboardEvent) => {
      if (event.key === "Escape") setDismissed(true);
    };
    window.addEventListener("keydown", hideOnEscape);
    return () => window.removeEventListener("keydown", hideOnEscape);
  }, [hintShown]);

  return (
    <div className="relative flex items-center gap-2">
      <span className={hintCls}>Add to the text</span>
      {PLACEHOLDERS.map(({ token, name, hint }, index) => (
        <span key={token}>
          <button
            type="button"
            aria-label={`Add the ${name.toLowerCase()}`}
            aria-describedby={`${hintId}-${index}`}
            // Keep focus, and the caret, in the line being edited.
            onMouseDown={(event) => event.preventDefault()}
            onClick={() => onInsert(token)}
            onMouseEnter={() => {
              setHovered(token);
              setDismissed(false);
            }}
            onMouseLeave={() => setHovered(null)}
            onFocus={(event) => {
              // Keyboard focus only: a click also focuses, and would leave the hint stuck open.
              if (!event.currentTarget.matches(":focus-visible")) return;
              setFocused(token);
              setDismissed(false);
            }}
            onBlur={() => setFocused(null)}
            className="px-1.5 py-0.5 text-[12px] font-semibold text-ink bg-surface-indigo neo-border-2 hover:bg-primary hover:text-white transition-colors"
            style={{ borderRadius: "4px" }}
          >
            {name}
          </button>
          <span id={`${hintId}-${index}`} className="sr-only">
            {hint}
          </span>
        </span>
      ))}
      {shownHint && (
        <div
          aria-hidden="true"
          className="absolute left-0 top-full z-20 mt-2 w-max max-w-[min(260px,100%)] px-3 py-2 bg-surface-indigo text-ink text-[12px] leading-snug neo-border-2 neo-shadow-sm pointer-events-none"
          style={{ borderRadius: "6px" }}
        >
          {shownHint}
        </div>
      )}
    </div>
  );
}

/** Rule text with its placeholders in words, for reading. */
function PreviewText({ text }: { text: string }) {
  const parts = text.split(/(\{title\}|\{file\})/);
  return parts.map((part, index) => {
    const placeholder = PLACEHOLDERS.find(({ token }) => token === part);
    if (!placeholder) return part;
    return (
      <em key={index} className="not-italic text-ink underline decoration-dotted underline-offset-2">
        {placeholder.name.toLowerCase()}
      </em>
    );
  });
}

const labelCls = "text-[12px] font-semibold text-ink";
const hintCls = "text-[11px] leading-snug text-muted-ink";
const moveBtnCls =
  "w-[22px] h-[22px] flex items-center justify-center bg-surface-onyx text-ink neo-border-2 hover:bg-primary hover:text-white transition-colors disabled:opacity-30 disabled:pointer-events-none";

export function AppRuleCard({
  rule,
  index,
  totalRules,
  canReorder,
  pick = null,
  addedNote,
  onEditorClose,
  lifted = false,
  onUpdate,
  onDelete,
  onMoveUp,
  onMoveDown,
  onMoveTo,
  claudeCodeLine = "",
  livePresence = null,
}: AppRuleCardProps) {
  const isClaudeCode = rule.process_name === CLAUDE_CODE_RULE_ID;
  const [expanded, setExpanded] = useState(false);
  const [seenPick, setSeenPick] = useState<object | null>(null);
  const [showMore, setShowMore] = useState(false);
  const [editRule, setEditRule] = useState<AppRule>(rule);
  const [isEditingPriority, setIsEditingPriority] = useState(false);
  const [priorityInput, setPriorityInput] = useState("");
  // The line the Insert buttons write to: the one edited last, First line until then.
  const [activeLine, setActiveLine] = useState<"details" | "state" | null>(null);
  const detailsRef = useRef<HTMLInputElement>(null);
  const stateRef = useRef<HTMLInputElement>(null);

  const formId = `rule-form-${rule.process_name}`;
  const titleLock = titleLockReason(rule.process_name);
  // The name is right above, so a first line that repeats it is left out.
  const ownText = [rule.details, rule.state]
    .filter((line) => line && line !== rule.display_name)
    .join(" · ");
  const live =
    livePresence &&
    isLiveFor(rule.process_name, rule.display_name, livePresence.large_text)
      ? livePresence
      : null;
  let preview = ownText;
  if (!rule.enabled) preview = "Hidden from Discord";
  else if (isClaudeCode) preview = claudeCodeLine;
  else if (hasDefaultRuleText(rule)) preview = live?.state || "Automatic text";
  const iconName =
    rule.large_image && rule.large_image !== "auto"
      ? rule.large_image
      : rule.process_name;

  const openEditor = () => {
    setEditRule(editableRule(rule));
    setShowMore(usesMoreOptions(rule));
    setActiveLine(null);
    setExpanded(true);
  };

  // Picking an app opens its editor. One that is open already keeps what was typed.
  if (pick !== seenPick) {
    setSeenPick(pick);
    if (pick && !expanded) openEditor();
  }

  const isEdited = JSON.stringify(editRule) !== JSON.stringify(editableRule(rule));

  const saveEdit = async () => {
    // The switch above saves by itself and may have changed meanwhile.
    if (await onUpdate({ ...editRule, enabled: rule.enabled })) closeEditor();
  };

  const closeEditor = () => {
    setExpanded(false);
    onEditorClose?.();
  };

  /** Adds a placeholder at the caret of the active line and puts the caret after it. */
  const insertPlaceholder = (token: string) => {
    const line = activeLine ?? "details";
    const input = line === "state" ? stateRef.current : detailsRef.current;
    const value = editRule[line] || "";
    // Before the line was ever edited, its caret means nothing: append.
    const start = activeLine && input ? (input.selectionStart ?? value.length) : value.length;
    const end = activeLine && input ? (input.selectionEnd ?? value.length) : value.length;
    setEditRule({ ...editRule, [line]: value.slice(0, start) + token + value.slice(end) });
    setActiveLine(line);
    const caret = start + token.length;
    requestAnimationFrame(() => {
      input?.focus();
      input?.setSelectionRange(caret, caret);
    });
  };

  const handlePrioritySubmit = () => {
    setIsEditingPriority(false);
    const parsed = parseInt(priorityInput, 10);
    if (!isNaN(parsed) && parsed > 0 && parsed <= totalRules) {
      onMoveTo(parsed - 1);
    }
  };

  const patch = (partial: Partial<AppRule>) =>
    setEditRule({ ...editRule, ...partial });

  const renderField = (
    label: React.ReactNode,
    field: keyof AppRule,
    placeholder?: string,
    inputRef?: React.Ref<HTMLInputElement>,
  ) => (
    <label className="flex flex-col gap-1 flex-1 min-w-0" key={field}>
      <span className={labelCls}>{label}</span>
      <input
        ref={inputRef}
        className="neo-input text-[13px] py-1.5"
        style={{ borderRadius: "6px" }}
        type="text"
        placeholder={placeholder}
        value={(editRule[field] as string) || ""}
        onChange={(e) => patch({ [field]: e.target.value })}
        onFocus={() => {
          if (field === "details" || field === "state") setActiveLine(field);
        }}
      />
    </label>
  );

  const rowBody = (
    <>
      <span className="relative w-9 h-9 shrink-0">
        <span
          className={`w-9 h-9 flex items-center justify-center overflow-hidden bg-surface-onyx neo-border-2 ${rule.enabled ? "" : "opacity-40"}`}
          style={{ borderRadius: "6px" }}
        >
          <AppIcon
            name={iconName}
            label={rule.display_name}
            className="w-6 h-6 object-contain"
            size={24}
          />
        </span>
        {live?.small_image && (
          <span
            className="absolute -bottom-1.5 -right-1.5 w-5 h-5 rounded-full flex items-center justify-center overflow-hidden bg-surface-black neo-border-2"
            title={live.small_text || ""}
          >
            <AppIcon name={live.small_image} className="w-3 h-3 object-contain" size={12} />
          </span>
        )}
      </span>
      <span
        className="flex flex-col min-w-0 flex-1"
      >
        <span
          className={`text-[14px] font-bold font-display truncate ${rule.enabled ? "text-ink" : "text-muted-ink"}`}
        >
          {rule.display_name}
        </span>
        <span className="text-[12px] text-muted-ink truncate">
          <PreviewText text={preview} />
        </span>
      </span>
    </>
  );

  return (
    <div
      className="neo-border bg-surface-indigo overflow-hidden transition-shadow duration-100"
      style={{
        borderRadius: "8px",
        boxShadow: lifted
          ? "8px 8px 0 var(--neo-shadow-color)"
          : expanded
            ? "0 0 0 var(--neo-shadow-color)"
            : "4px 4px 0 var(--neo-shadow-color)",
      }}
    >
      <div className="flex items-center gap-2 py-2.5 pl-2.5 pr-3 select-none">
        {/* Position in the priority order; click to type a new one */}
        {canReorder &&
          (isEditingPriority ? (
            <input
              type="number"
              aria-label={`New position for ${rule.display_name}`}
              className="w-9 shrink-0 text-[12px] font-black text-ink bg-surface-onyx py-1 neo-border-2 font-display text-center focus:outline-none"
              style={{ borderRadius: "4px", MozAppearance: "textfield" }}
              autoFocus
              min={1}
              max={totalRules}
              value={priorityInput}
              onChange={(e) => setPriorityInput(e.target.value)}
              onBlur={handlePrioritySubmit}
              onKeyDown={(e) => {
                if (e.key === "Enter") handlePrioritySubmit();
                if (e.key === "Escape") setIsEditingPriority(false);
              }}
            />
          ) : (
            <button
              type="button"
              className="w-9 shrink-0 text-[12px] font-black text-ink bg-surface-onyx py-1 neo-border-2 font-display hover:bg-white/10 transition-colors"
              style={{ borderRadius: "4px" }}
              onClick={() => {
                setPriorityInput((index + 1).toString());
                setIsEditingPriority(true);
              }}
              title="Drag the card or press Alt+Up / Alt+Down to move it. Click to type a position."
              aria-label={`Position ${index + 1}. Change position of ${rule.display_name}`}
            >
              {index + 1}
            </button>
          ))}

        {/* Row body opens the editor. The Claude Code entry has none, so it is
            plain content: a disabled button would not receive the press that starts a drag. */}
        {isClaudeCode ? (
          <div
            className="flex items-center gap-3 flex-1 min-w-0 px-1 py-0.5"
            title="Claude Code text comes from your live sessions."
          >
            {rowBody}
          </div>
        ) : (
          <button
            type="button"
            data-row-focus
            onClick={expanded ? closeEditor : openEditor}
            aria-expanded={expanded}
            aria-controls={formId}
            aria-label={`Edit ${rule.display_name}`}
            aria-keyshortcuts={canReorder ? "Alt+ArrowUp Alt+ArrowDown" : undefined}
            className="flex items-center gap-3 flex-1 min-w-0 text-left rounded-md px-1 py-0.5 hover:bg-white/5 transition-colors"
          >
            {rowBody}
            {expanded ? (
              <ChevronUp size={16} aria-hidden className="shrink-0 text-muted-ink" />
            ) : (
              <Pencil size={14} aria-hidden className="shrink-0 text-muted-ink" />
            )}
          </button>
        )}

        {canReorder && (
          <div className="flex flex-col gap-1 shrink-0">
            <button
              type="button"
              onClick={(event) => onMoveUp(event.currentTarget)}
              disabled={index === 0}
              className={moveBtnCls}
              style={{ borderRadius: "3px" }}
              title="Move up"
              aria-label={`Move ${rule.display_name} up`}
            >
              <ChevronUp size={13} strokeWidth={3} />
            </button>
            <button
              type="button"
              onClick={(event) => onMoveDown(event.currentTarget)}
              disabled={index === totalRules - 1}
              className={moveBtnCls}
              style={{ borderRadius: "3px" }}
              title="Move down"
              aria-label={`Move ${rule.display_name} down`}
            >
              <ChevronDown size={13} strokeWidth={3} />
            </button>
          </div>
        )}

        <Toggle
          checked={rule.enabled}
          onChange={(enabled) => onUpdate({ ...rule, enabled })}
          label={`Show ${rule.display_name} on Discord`}
        />
      </div>

      {expanded && !isClaudeCode && (
        <div
          id={formId}
          data-no-drag
          className="p-4 bg-surface-onyx flex flex-col gap-3 cursor-auto"
          style={{ borderTop: "3px solid var(--neo-border-color)" }}
        >
          {addedNote && (
            <p className="text-[13px] leading-snug text-ink font-semibold" role="status">
              {addedNote}
            </p>
          )}

          {renderField("Name", "display_name")}

          <div className="flex flex-col gap-2">
            <div className="flex flex-col min-[480px]:flex-row gap-3">
              {renderField("First line", "details", editRule.display_name, detailsRef)}
              {renderField(
                "Second line",
                "state",
                hasDefaultDetails(editRule) ? "Automatic" : "Optional",
                stateRef,
              )}
            </div>
            <InsertPlaceholders onInsert={insertPlaceholder} />
          </div>

          {titleLock === "" ? (
            <div className="flex flex-col gap-1">
              <span className={labelCls} aria-hidden="true">
                Window title
              </span>
              <SegmentedControl
                label="Window title"
                options={TITLE_CHOICES}
                value={titleChoiceValue(editRule.share_window_title)}
                onChange={(choice) =>
                  patch({ share_window_title: titleChoiceFromValue(choice) })
                }
                fullWidth
                compact
              />
            </div>
          ) : (
            <p className={hintCls}>
              <span className={labelCls}>Window title</span>
              <span aria-hidden="true"> · </span>
              {titleLock}
            </p>
          )}

          <button
            type="button"
            onClick={() => setShowMore(!showMore)}
            aria-expanded={showMore}
            className="self-start flex items-center gap-1 text-[12px] font-bold font-display uppercase tracking-wide text-muted-ink hover:text-ink transition-colors"
          >
            <ChevronRight
              size={14}
              strokeWidth={3}
              aria-hidden
              className={`transition-transform ${showMore ? "rotate-90" : ""}`}
            />
            More options
          </button>

          {showMore && (
            <div className="flex flex-col gap-3">
              <p className={hintCls}>
                Matches{" "}
                <code className="font-mono text-ink">{rule.process_name}</code>
              </p>
              <div className="flex flex-col gap-1">
                {renderField("Image", "large_image", "auto")}
                <p className={hintCls}>
                  Keep auto for the app's icon, or paste an image URL.
                </p>
              </div>
              {renderField(
                <>
                  Discord application ID{" "}
                  <span className="font-normal text-muted-ink">Optional</span>
                </>,
                "client_id",
              )}
            </div>
          )}

          <div className="flex flex-wrap items-center justify-between gap-3 mt-2">
            <button
              type="button"
              className="group neo-btn bg-surface-indigo text-ink hover:bg-danger hover:text-white px-3 py-2 text-[12px] flex items-center gap-1.5"
              style={{ borderRadius: "6px" }}
              title="Take it off your list. Discord then shows it with its normal text."
              onClick={() => onDelete(rule.process_name)}
            >
              <Trash2
                size={14}
                strokeWidth={2.75}
                aria-hidden
                className="text-danger group-hover:text-white transition-colors"
              />
              Remove
            </button>
            <div className="flex gap-3">
              <button
                type="button"
                className="neo-btn bg-surface-indigo text-ink px-3.5 py-2 text-[12px]"
                style={{ borderRadius: "6px" }}
                onClick={closeEditor}
              >
                {addedNote && !isEdited ? "Close" : "Cancel"}
              </button>
              <button
                type="button"
                className="neo-btn bg-primary text-white px-4 py-2 text-[12px]"
                style={{ borderRadius: "6px" }}
                onClick={saveEdit}
              >
                Save
              </button>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}
