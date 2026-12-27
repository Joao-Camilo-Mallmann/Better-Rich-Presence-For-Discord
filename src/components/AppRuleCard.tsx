import { ChevronDown, ChevronUp, Pencil } from "lucide-react";
import { useRef, useState } from "react";
import { CLAUDE_CODE_RULE_ID, findByExecutable } from "../apps/catalog";
import { hasDefaultRuleText } from "../apps/ruleText";
import { useRuleDraft } from "../hooks/useRuleDraft";
import { AppRule, PresenceData } from "../types";
import { AppIcon } from "./AppIcon";
import { AppRuleEditor } from "./AppRuleEditor";
import { Toggle } from "./Toggle";

interface AppRuleCardProps {
  rule: AppRule;
  index: number;
  totalRules: number;
  /** False where order has no effect and while the list is searched. */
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
  onDelete: () => void;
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

const PLACEHOLDER_NAMES: Record<string, string> = {
  "{title}": "window title",
  "{file}": "file name",
};

/** Rule text with its placeholders in words, for reading. */
function PreviewText({ text }: { text: string }) {
  const parts = text.split(/(\{title\}|\{file\})/);
  return parts.map((part, index) => {
    const placeholder = PLACEHOLDER_NAMES[part];
    if (!placeholder) return part;
    return (
      <em key={index} className="not-italic text-ink underline decoration-dotted underline-offset-2">
        {placeholder}
      </em>
    );
  });
}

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
  const [isEditingPriority, setIsEditingPriority] = useState(false);
  const [priorityInput, setPriorityInput] = useState("");
  const positionRef = useRef<HTMLButtonElement>(null);
  const draft = useRuleDraft(rule);
  const formId = `rule-form-${rule.process_name}`;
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
  const isUnsaved = draft.isEdited && !expanded;
  if (isUnsaved) preview = "Changes not saved yet";
  else if (!rule.enabled) preview = "Hidden from Discord";
  else if (isClaudeCode) preview = claudeCodeLine;
  else if (hasDefaultRuleText(rule)) preview = live?.state || "Automatic text";
  const iconName =
    rule.large_image && rule.large_image !== "auto"
      ? rule.large_image
      : rule.process_name;

  // Picking an app opens its editor. One that is open already keeps what was typed.
  if (pick !== seenPick) {
    setSeenPick(pick);
    if (pick) setExpanded(true);
  }

  /** Folds the editor away. What was typed stays in the row's draft. */
  const foldEditor = () => {
    setExpanded(false);
    onEditorClose?.();
  };

  const closeEditor = () => {
    draft.discard();
    foldEditor();
  };

  /** The position field is gone after Enter or Escape, so its button gets the focus. */
  const focusPosition = () => requestAnimationFrame(() => positionRef.current?.focus());

  const handlePrioritySubmit = () => {
    setIsEditingPriority(false);
    const parsed = parseInt(priorityInput, 10);
    if (!isNaN(parsed) && parsed > 0 && parsed <= totalRules) {
      onMoveTo(parsed - 1);
    }
  };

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
                if (e.key !== "Enter" && e.key !== "Escape") return;
                if (e.key === "Enter") handlePrioritySubmit();
                else setIsEditingPriority(false);
                focusPosition();
              }}
            />
          ) : (
            <button
              ref={positionRef}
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
            onClick={expanded ? foldEditor : () => setExpanded(true)}
            aria-expanded={expanded}
            aria-controls={formId}
            aria-label={`Edit ${rule.display_name}${isUnsaved ? ", changes not saved yet" : ""}`}
            aria-keyshortcuts={canReorder ? "Alt+ArrowUp Alt+ArrowDown" : undefined}
            className="flex items-center gap-3 flex-1 min-w-0 text-left rounded-md px-1 py-0.5 hover:bg-white/5 transition-colors"
          >
            {rowBody}
            {/* Not an arrow while open: the arrows next to it move the app. */}
            {!expanded && <Pencil size={14} aria-hidden className="shrink-0 text-muted-ink" />}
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
        <AppRuleEditor
          id={formId}
          rule={rule}
          draft={draft}
          addedNote={addedNote}
          onSave={onUpdate}
          onClose={closeEditor}
          onDelete={onDelete}
        />
      )}
    </div>
  );
}
