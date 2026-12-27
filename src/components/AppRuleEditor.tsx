import { ChevronRight, Plus, Trash2 } from "lucide-react";
import { useEffect, useId, useRef, useState } from "react";
import { findByExecutable } from "../apps/catalog";
import { hasDefaultRuleText, usesMoreOptions } from "../apps/ruleText";
import type { RuleDraft, TextChoice } from "../hooks/useRuleDraft";
import { useRulePreview } from "../hooks/useRulePreview";
import { AppRule } from "../types";
import { PresenceActivity } from "./PresenceActivity";
import { SegmentedControl, type SegmentedOption } from "./SegmentedControl";
import { Toggle } from "./Toggle";

interface AppRuleEditorProps {
  id: string;
  rule: AppRule;
  draft: RuleDraft;
  /** Said when the app was just added. */
  addedNote?: string;
  /** Says whether the change was saved. */
  onSave: (rule: AppRule) => Promise<boolean>;
  onClose: () => void;
  onDelete: () => void;
}

const TEXT_CHOICES: SegmentedOption<TextChoice>[] = [
  { value: "automatic", label: "Automatic" },
  { value: "own", label: "My own" },
];

/** What each placeholder adds to the user's own text. */
const PLACEHOLDERS = {
  "{title}": {
    button: "Add window title",
    hint: "Left out for private windows and for titles with an email, link or file path.",
  },
  "{file}": { button: "Add file name", hint: "The file you have open." },
};

/** Names the switch that lets automatic text say what is open. */
function shareTitleLabel(category: string | undefined): string {
  if (category === "browser") return "Show the page you're on";
  if (category === "media") return "Show what's playing";
  return "Show what's open";
}

const labelCls = "text-[12px] font-semibold text-ink";
const hintCls = "text-[11px] leading-snug text-muted-ink";
const columnCls = "min-w-0 flex flex-col gap-3 @[600px]:flex-1";
/** For values that are not prose. */
const verbatim = { spellCheck: false, autoCorrect: "off", autoCapitalize: "none" };

type TextField = "display_name" | "details" | "state" | "large_image" | "client_id";
type Line = "details" | "state";

/** The form under an app's row: what friends see, and the text that changes it. */
export function AppRuleEditor({
  id,
  rule,
  draft,
  addedNote,
  onSave,
  onClose,
  onDelete,
}: AppRuleEditorProps) {
  const { values, text, setText, edited, isEdited, patch } = draft;
  const [showMore, setShowMore] = useState(
    () => usesMoreOptions(edited) || edited.display_name !== rule.display_name,
  );
  const [isTypingImage, setIsTypingImage] = useState(false);
  // The line a placeholder is added to: the one last typed in or clicked, Second line
  // until then. Focus alone does not count: Tab passes Second line on its way.
  const [activeLine, setActiveLine] = useState<Line | null>(null);
  const formRef = useRef<HTMLFormElement>(null);
  const detailsRef = useRef<HTMLInputElement>(null);
  const stateRef = useRef<HTMLInputElement>(null);
  const fieldId = useId();

  // An image address is only loaded once it is complete.
  const preview = useRulePreview(
    isTypingImage ? { ...edited, large_image: rule.large_image } : edited,
  );
  const hasNoText = hasDefaultRuleText(edited);
  const category = findByExecutable(rule.process_name)?.category;
  const sharesTitle = preview?.shares_title ?? null;
  const placeholder = preview?.placeholder ?? null;

  // The first answer completes the form, so only then the whole card can be brought
  // into view.
  const isComplete = preview !== undefined;
  useEffect(() => {
    if (isComplete) formRef.current?.closest("li")?.scrollIntoView({ block: "nearest" });
  }, [isComplete]);

  const handleSubmit = async (event: React.FormEvent) => {
    event.preventDefault();
    if (!isEdited || (await onSave(edited))) onClose();
  };

  /** Adds a placeholder at the caret of the active line and puts the caret after it. */
  const insertPlaceholder = (token: string) => {
    const line = activeLine ?? "state";
    const input = line === "state" ? stateRef.current : detailsRef.current;
    const value = values[line];
    // Before the line was ever edited, its caret means nothing: append.
    const start = activeLine && input ? (input.selectionStart ?? value.length) : value.length;
    const end = activeLine && input ? (input.selectionEnd ?? value.length) : value.length;
    patch({ [line]: value.slice(0, start) + token + value.slice(end) });
    setActiveLine(line);
    const caret = start + token.length;
    requestAnimationFrame(() => {
      input?.focus();
      input?.setSelectionRange(caret, caret);
    });
  };

  const renderField = (
    label: string,
    field: TextField,
    input: React.InputHTMLAttributes<HTMLInputElement> & React.RefAttributes<HTMLInputElement>,
    hint?: string,
  ) => (
    <div className="flex flex-col gap-1">
      <label htmlFor={`${fieldId}-${field}`} className={labelCls}>
        {label}
      </label>
      <input
        type="text"
        id={`${fieldId}-${field}`}
        name={field}
        autoComplete="off"
        className="neo-input w-full text-[13px] py-1.5"
        style={{ borderRadius: "6px" }}
        value={values[field] ?? ""}
        onChange={(event) => patch({ [field]: event.target.value })}
        aria-describedby={hint ? `${fieldId}-${field}-hint` : undefined}
        {...input}
      />
      {hint && (
        <p id={`${fieldId}-${field}-hint`} className={hintCls}>
          {hint}
        </p>
      )}
    </div>
  );

  const renderLine = (
    label: string,
    line: Line,
    ref: React.RefObject<HTMLInputElement | null>,
    placeholder: string | undefined,
  ) =>
    renderField(label, line, {
      ref,
      placeholder,
      onChange: (event) => {
        patch({ [line]: event.target.value });
        setActiveLine(line);
      },
      onPointerDown: () => setActiveLine(line),
    });

  return (
    <form
      ref={formRef}
      id={id}
      data-no-drag
      aria-label={`Text for ${rule.display_name}`}
      onSubmit={handleSubmit}
      className="@container p-4 bg-surface-onyx flex flex-col gap-3 cursor-auto"
      style={{ borderTop: "3px solid var(--neo-border-color)" }}
    >
      {addedNote && (
        <p className="text-[13px] leading-snug text-ink" role="status">
          {addedNote}
        </p>
      )}

      {preview?.left_to_discord ? (
        <p className="text-[13px] leading-snug text-ink">
          Discord shows this game by itself while you play, so there is no text to change
          here. To use your own, turn off "Let Discord show my games" in Settings.
        </p>
      ) : (
        <>
          {/* Side by side only where the preview still fits a whole line of text. */}
          <div className="flex flex-col gap-3 @[600px]:flex-row @[600px]:gap-4">
            {preview !== null && (
              <div className={columnCls}>
                <div role="group" aria-labelledby={`${fieldId}-preview`} className="flex flex-col gap-1">
                  <span id={`${fieldId}-preview`} className={`${labelCls} @[600px]:text-balance`}>
                    {rule.enabled
                      ? "Friends see something like this"
                      : "Hidden now. Switched on, friends see something like this"}
                  </span>
                  <div
                    className="min-h-[88px] p-3 bg-surface-black neo-border-2"
                    style={{ borderRadius: "8px" }}
                  >
                    {preview && <PresenceActivity presence={preview.presence} />}
                  </div>
                </div>

                {preview?.may_be_a_game && (
                  <p className={hintCls}>
                    Some games use this file name. While you play one, Discord shows the game instead.
                  </p>
                )}
              </div>
            )}

            <div className={columnCls}>
              <div className="flex flex-col gap-1">
                <span className={labelCls} aria-hidden="true">
                  Text
                </span>
                <SegmentedControl
                  label="Text"
                  options={TEXT_CHOICES}
                  value={text}
                  onChange={setText}
                  fullWidth
                  compact
                />
              </div>

              {text === "automatic" && sharesTitle !== null && (
                <div className="flex items-center justify-between gap-3">
                  <div className="flex flex-col gap-0.5 min-w-0">
                    <span className={labelCls}>{shareTitleLabel(category)}</span>
                    <p className={hintCls}>Everyone who can see your status can read it.</p>
                  </div>
                  <Toggle
                    label={shareTitleLabel(category)}
                    checked={values.share_window_title ?? sharesTitle}
                    onChange={(share_window_title) => patch({ share_window_title })}
                  />
                </div>
              )}
              {text === "automatic" && preview && category === "browser" && sharesTitle === null && (
                <p className={hintCls}>
                  The page you're on is never shown. {rule.display_name} doesn't tell other apps which
                  windows are private.
                </p>
              )}

              {text === "own" && (
                <>
                  {renderLine("First line", "details", detailsRef, values.display_name)}
                  {renderLine(
                    "Second line",
                    "state",
                    stateRef,
                    hasNoText ? preview?.presence.state : "Optional",
                  )}
                  {placeholder && (
                    <div className="flex items-center gap-3">
                      <button
                        type="button"
                        aria-describedby={`${fieldId}-placeholder-hint`}
                        // Keep focus, and the caret, in the line being edited.
                        onMouseDown={(event) => event.preventDefault()}
                        onClick={() => insertPlaceholder(placeholder)}
                        className="shrink-0 flex items-center gap-1 px-2 py-1 text-[12px] font-semibold text-ink bg-surface-indigo neo-border-2 hover:bg-primary hover:text-white transition-colors"
                        style={{ borderRadius: "4px" }}
                      >
                        <Plus size={12} strokeWidth={3} aria-hidden />
                        {PLACEHOLDERS[placeholder].button}
                      </button>
                      <p id={`${fieldId}-placeholder-hint`} className={hintCls}>
                        {PLACEHOLDERS[placeholder].hint}
                      </p>
                    </div>
                  )}
                </>
              )}
            </div>
          </div>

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
            <div className="flex flex-col gap-3 @[600px]:grid @[600px]:grid-cols-2 @[600px]:gap-x-4">
              {renderField("Name", "display_name", {}, "Shown in your list and on Discord.")}
              {renderField(
                "Image",
                "large_image",
                {
                  ...verbatim,
                  placeholder: "App icon",
                  onFocus: () => setIsTypingImage(true),
                  onBlur: () => setIsTypingImage(false),
                },
                "Leave empty for the app's icon, or paste an image link.",
              )}
              {renderField(
                "Discord application ID (optional)",
                "client_id",
                { ...verbatim, inputMode: "numeric" },
                "Discord then shows that application's name in bold.",
              )}
              <p className={`${hintCls} col-span-full`}>
                Matches <code className="font-mono text-ink">{rule.process_name}</code>
              </p>
            </div>
          )}
        </>
      )}

      <div className="flex flex-wrap items-center justify-between gap-3 mt-1">
        <button
          type="button"
          className="group neo-btn bg-surface-indigo text-ink hover:bg-danger hover:text-white px-3 py-2 text-[12px] flex items-center gap-1.5"
          style={{ borderRadius: "6px" }}
          title="Take it off your list. Discord then shows it with its normal text."
          onClick={onDelete}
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
          {isEdited && (
            <button
              type="button"
              className="neo-btn bg-surface-indigo text-ink px-3.5 py-2 text-[12px]"
              style={{ borderRadius: "6px" }}
              onClick={onClose}
            >
              Cancel
            </button>
          )}
          <button
            type="submit"
            className="neo-btn bg-primary text-white px-4 py-2 text-[12px]"
            style={{ borderRadius: "6px" }}
          >
            {isEdited ? "Save" : "Done"}
          </button>
        </div>
      </div>
    </form>
  );
}
