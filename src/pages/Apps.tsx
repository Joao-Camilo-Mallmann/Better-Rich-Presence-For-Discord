import { Plus, Search } from "lucide-react";
import { useRef, useState } from "react";
import { CLAUDE_CODE_RULE_ID } from "../apps/catalog";
import { hostsClaudeCode } from "../apps/claudeCodeHosts";
import type { DiscoveredApp } from "../apps/discovery";
import { AppList } from "../components/AppList";
import { AppPicker } from "../components/AppPicker";
import { SegmentedControl, type SegmentedOption } from "../components/SegmentedControl";
import { useAppRules } from "../hooks/useAppRules";
import { useClaudeCode } from "../hooks/useClaudeCode";
import { usePresence } from "../hooks/usePresence";
import { AppRule } from "../types";

interface AppsProps {
  /** Whether "My list first" is on, which is when list order matters. */
  priorityMode: boolean;
  /** Saves the presence mode right away; there is no separate save step. */
  onPriorityModeChange: (priorityMode: boolean) => void;
}

type Mode = "dynamic" | "priority";

const MODES: SegmentedOption<Mode>[] = [
  { value: "dynamic", label: "App I'm using" },
  { value: "priority", label: "My list first" },
];

const MODE_TEXT: Record<Mode, string> = {
  dynamic: "Discord shows the app you're using and changes when you switch.",
  priority:
    "Discord shows the top open app in your list, even while you use another one. If none is open, it shows the one you're using.",
};

const LIST_TEXT: Record<Mode, string> = {
  dynamic: "Apps show without being here. Add one to hide it or change its text.",
  priority:
    "Apps show without being here. Add one to show it before others, hide it or change its text.",
};

const NEW_LIST_TEXT: Record<Mode, string> = {
  dynamic: "Add one only to hide it or change its text.",
  priority: "Add one only to show it before others, hide it or change its text.",
};

const ADDED_TEXT: Record<Mode, string> = {
  dynamic: "Added. To hide it, use the switch above.",
  priority:
    "Added at the end of your list. To hide it, use the switch above. To show it before other apps, use the arrows.",
};

/** A shorter list is quicker to read than to search. */
const MIN_APPS_TO_SEARCH = 8;

/** The Claude Code entry's second line: the live session, or what the entry is. */
function claudeCodeLineFor(status: ReturnType<typeof useClaudeCode>["status"]) {
  if (!status || status.active_sessions === 0) return "Shows only while you code";
  const parts = [status.active_activity, status.active_project].filter(Boolean);
  return parts.length > 0 ? parts.join(" · ") : "Active";
}

/** Whether order changes anything in App I'm using: only between Claude Code
 *  sessions and the apps they run in, which are terminals and the Claude app. */
function orderMattersForClaudeCode(rules: AppRule[]): boolean {
  const isClaudeCodeOn = rules.some((r) => r.process_name === CLAUDE_CODE_RULE_ID && r.enabled);
  return isClaudeCodeOn && rules.some((r) => hostsClaudeCode(r.process_name));
}

/** The "Apps" view: the rules that decide what Discord shows for each app. */
export function Apps({ priorityMode, onPriorityModeChange }: AppsProps) {
  const { status: claudeStatus } = useClaudeCode();
  const claudeCodeLine = claudeCodeLineFor(claudeStatus);
  // Only IDE presences carry a language badge; the matching row shows it live.
  const { presence } = usePresence();
  const livePresence = presence?.small_image ? presence : null;
  const { rules, loading, updateRule, deleteRule, addRule, reorderRules } =
    useAppRules();
  const [ruleSearch, setRuleSearch] = useState("");
  // Once used, the search stays while the list gets shorter.
  const [hasSearched, setHasSearched] = useState(false);
  const [showPicker, setShowPicker] = useState(false);
  const [picked, setPicked] = useState<{ processName: string } | null>(null);
  const [addedNote, setAddedNote] = useState<string | undefined>();
  const [saveFailed, setSaveFailed] = useState(false);
  const addButtonRef = useRef<HTMLButtonElement>(null);
  const lastPressedRef = useRef<Element | null>(null);
  const mode: Mode = priorityMode ? "priority" : "dynamic";
  const isNewList = rules.every((r) => r.process_name === CLAUDE_CODE_RULE_ID);

  const search = ruleSearch.trim().toLowerCase();
  // Reordering a filtered list would hide where an app lands, so it needs an empty
  // search. An order without an effect is not offered.
  const canReorder =
    search === "" && !isNewList && (priorityMode || orderMattersForClaudeCode(rules));

  const isFound = (rule: AppRule) =>
    rule.display_name.toLowerCase().includes(search) ||
    rule.process_name.toLowerCase().includes(search);

  const showCard = (processName: string, note?: string) => {
    setShowPicker(false);
    setRuleSearch("");
    setPicked({ processName });
    setAddedNote(note);
  };

  /** Runs a change of the list and says whether it was saved. */
  const save = async (change: Promise<void>) => {
    // The note is about the moment an app was added: any change outdates it.
    setAddedNote(undefined);
    try {
      await change;
      setSaveFailed(false);
      return true;
    } catch {
      // useAppRules logged why.
      setSaveFailed(true);
      return false;
    }
  };

  const addApp = async (app: DiscoveredApp) => {
    // Closed first, so a double click cannot add the app twice.
    setShowPicker(false);
    const isSaved = await save(
      addRule({
        process_name: app.process_name,
        display_name: app.display_name,
        // Empty lines mean automatic text.
        details: "",
        state: "",
        large_image: "auto",
        enabled: true,
      }),
    );
    if (isSaved) showCard(app.process_name, ADDED_TEXT[mode]);
  };

  /** Drops the second click of a double click when the view changed in between
   *  and another button is under the pointer by now. */
  const dropStrayClick = (event: React.MouseEvent) => {
    const pressed = (event.target as Element).closest("button");
    if (event.detail > 1 && pressed !== lastPressedRef.current) {
      event.preventDefault();
      event.stopPropagation();
      return;
    }
    lastPressedRef.current = pressed;
  };

  if (loading) {
    return (
      <div className="flex items-center justify-center py-16">
        <div className="flex flex-col items-center gap-3">
          <div
            className="w-8 h-8 neo-border-2 bg-primary"
            style={{ animation: "neo-spin 0.8s linear infinite" }}
          />
          <span className="text-muted-ink text-[13px] font-bold font-display uppercase">
            Loading apps…
          </span>
        </div>
      </div>
    );
  }

  return (
    <div className="flex flex-col gap-5" onClickCapture={dropStrayClick}>
      <section className="flex flex-col gap-2">
        <h2 className="text-[15px] text-ink font-extrabold font-display uppercase">
          What Discord shows
        </h2>
        <SegmentedControl
          label="What Discord shows"
          options={MODES}
          value={mode}
          onChange={(next) => {
            setAddedNote(undefined);
            onPriorityModeChange(next === "priority");
          }}
          fullWidth
        />
        <p className="text-[13px] leading-snug text-ink">{MODE_TEXT[mode]}</p>
      </section>

      <section className="flex flex-col gap-3">
        <div className="flex flex-col gap-1">
          <div className="flex items-center justify-between gap-3">
            <h2 className="text-[15px] text-ink font-extrabold font-display uppercase min-w-0">
              Your list
            </h2>
            <button
              ref={addButtonRef}
              onClick={() => setShowPicker(true)}
              className="neo-btn shrink-0 bg-green-accent text-ink-dark text-[12px] px-3 py-2 flex items-center gap-1.5"
              style={{ borderRadius: "6px" }}
            >
              <Plus size={14} strokeWidth={3.5} /> Add app
            </button>
          </div>
          {!isNewList && (
            <p className="text-[12px] leading-snug text-muted-ink">{LIST_TEXT[mode]}</p>
          )}
        </div>

        {isNewList && (
          <div
            className="flex flex-col gap-1 p-4 neo-border"
            style={{ borderStyle: "dashed", borderRadius: "8px" }}
          >
            <h3 className="text-[14px] text-ink font-extrabold font-display uppercase">
              Nothing to set up
            </h3>
            <p className="text-[13px] leading-snug text-ink">
              Apps you use already show on Discord with their name. Password managers stay
              hidden, and so do private windows in Firefox and Edge. Other browsers show
              without the page you are on.
            </p>
            <p className="text-[13px] leading-snug text-ink">{NEW_LIST_TEXT[mode]}</p>
          </div>
        )}

        {(rules.length >= MIN_APPS_TO_SEARCH || hasSearched) && (
          <label
            className="relative w-full neo-border-2 bg-surface-onyx focus-within:outline-[3px] focus-within:outline-offset-2 focus-within:outline-primary"
            style={{ borderRadius: "8px" }}
          >
            <span className="sr-only">Search your list</span>
            <span className="absolute left-3 top-1/2 -translate-y-1/2 text-muted-ink flex items-center pointer-events-none">
              <Search size={16} />
            </span>
            <input
              type="search"
              placeholder="Search your list"
              value={ruleSearch}
              onChange={(e) => {
                setPicked(null);
                setHasSearched(true);
                setRuleSearch(e.target.value);
              }}
              className="w-full bg-transparent text-ink text-[13px] pl-10 pr-4 py-2.5 focus:outline-none placeholder:text-muted-ink"
            />
          </label>
        )}

        {!isNewList && (
          <div className="flex justify-between gap-3 px-1 text-[12px] font-semibold text-muted-ink">
            <span>
              {priorityMode && canReorder && "First choice on top"}
              {!priorityMode && canReorder && "Claude Code shows over Claude and terminals below it"}
            </span>
            <span aria-hidden="true">Show</span>
          </div>
        )}

        {saveFailed && (
          <p
            role="alert"
            className="sticky top-0 z-30 px-3 py-2 text-[13px] leading-snug font-semibold text-ink-dark bg-danger neo-border-2"
            style={{ borderRadius: "6px" }}
          >
            Couldn't save your list. Nothing was changed. Try again.
          </p>
        )}

        <AppList
          rules={rules}
          isFound={isFound}
          canReorder={canReorder}
          picked={picked}
          addedNote={addedNote}
          onPickedClose={() => {
            setPicked(null);
            setAddedNote(undefined);
          }}
          onNothingToFocus={() => addButtonRef.current?.focus()}
          onUpdateRule={(rule) => save(updateRule(rule))}
          onDeleteRule={(processName) => save(deleteRule(processName))}
          onReorderRules={(order) => save(reorderRules(order))}
          claudeCodeLine={claudeCodeLine}
          livePresence={livePresence}
        />
      </section>

      {showPicker && (
        <AppPicker
          onClose={() => setShowPicker(false)}
          onAdd={addApp}
          onOpen={(rule) => showCard(rule.process_name)}
          existingRules={rules}
        />
      )}
    </div>
  );
}
