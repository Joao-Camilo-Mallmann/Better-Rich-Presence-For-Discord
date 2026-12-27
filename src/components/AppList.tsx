import { useEffect, useRef, useState } from "react";
import { isNoDragTarget, useDragReorder, type DragState } from "../hooks/useDragReorder";
import { AppRule, PresenceData } from "../types";
import { AppRuleCard } from "./AppRuleCard";

interface AppListProps {
  rules: AppRule[];
  /** Whether an app matches the search. The others are only hidden, because their
   *  row may hold text that is not saved yet. */
  isFound: (rule: AppRule) => boolean;
  /** False while a search is active: moving then would hide where an app lands. */
  canReorder: boolean;
  // Each says whether the change was saved.
  onUpdateRule: (rule: AppRule) => Promise<boolean>;
  onDeleteRule: (processName: string) => Promise<boolean>;
  onReorderRules: (newOrder: string[]) => Promise<boolean>;
  /** The app picked in the picker: its card is brought into view and opened. */
  picked: { processName: string } | null;
  /** Said in that card when the app is new. */
  addedNote?: string;
  onPickedClose: () => void;
  /** Called when the last app that can take the focus was removed. */
  onNothingToFocus: () => void;
  /** Live preview line for the Claude Code entry. */
  claudeCodeLine: string;
  /** The presence shown right now, when it carries a language badge. */
  livePresence: PresenceData | null;
}

/** An order the user just made, shown until the saved rules come back. */
interface PendingOrder {
  /** The rules array the order was made from; a refetch replaces it. */
  base: AppRule[];
  order: string[];
}

/** Where the item at `index` is drawn while a drag runs. */
function dragStyle(drag: DragState | null, index: number): React.CSSProperties | undefined {
  if (!drag) return undefined;
  if (index === drag.from) {
    return {
      position: "relative",
      zIndex: 20,
      transform: `translateY(${drag.dy}px) rotate(-1deg)`,
      cursor: "grabbing",
    };
  }
  let offset = 0;
  if (drag.from < drag.to && index > drag.from && index <= drag.to) offset = -drag.shift;
  if (drag.to < drag.from && index >= drag.to && index < drag.from) offset = drag.shift;
  return offset === 0 ? undefined : { transform: `translateY(${offset}px)` };
}

function rowIn(list: HTMLElement | null, processName: string) {
  return [...(list?.children ?? [])].find(
    (item) => (item as HTMLElement).dataset.app === processName,
  );
}

/** Puts focus back after a move: React moves the row's DOM node, which drops focus. */
function restoreFocus(origin: HTMLElement | null) {
  if (!origin) return;
  requestAnimationFrame(() => {
    if (!origin.isConnected) return;
    if (!origin.matches(":disabled")) {
      origin.focus();
      return;
    }
    // The used button is disabled now (the app reached the top or bottom): focus the row.
    const row = origin.closest("li");
    const target =
      row?.querySelector<HTMLElement>("[data-row-focus]") ??
      row?.querySelector<HTMLElement>("button:not(:disabled)");
    target?.focus();
  });
}

export function AppList({
  rules,
  isFound,
  canReorder,
  onUpdateRule,
  onDeleteRule,
  onReorderRules,
  picked,
  addedNote,
  onPickedClose,
  onNothingToFocus,
  claudeCodeLine,
  livePresence,
}: AppListProps) {
  const [pending, setPending] = useState<PendingOrder | null>(null);
  const [announcement, setAnnouncement] = useState("");
  const listRef = useRef<HTMLOListElement>(null);

  /** The editor's buttons are gone once it closes, so its row takes the focus. */
  const focusRow = (processName: string) => {
    requestAnimationFrame(() => {
      rowIn(listRef.current, processName)?.querySelector<HTMLElement>("[data-row-focus]")?.focus();
    });
  };

  // Brings a card picked in the picker into view and puts the keyboard there.
  useEffect(() => {
    if (!picked) return;
    const row = rowIn(listRef.current, picked.processName);
    row?.scrollIntoView({ block: "start" });
    row?.querySelector<HTMLElement>("[data-row-focus]")?.focus({ preventScroll: true });
  }, [picked]);

  // Until the saved order arrives, show the one the user just made.
  const pendingOrder = pending !== null && pending.base === rules ? pending.order : null;
  const shownRules = pendingOrder
    ? pendingOrder.flatMap((name) => rules.filter((r) => r.process_name === name))
    : rules;

  const moveRuleToIndex = async (currentIndex: number, targetIndex: number) => {
    if (
      targetIndex < 0 ||
      targetIndex >= shownRules.length ||
      currentIndex === targetIndex
    )
      return;

    const moved = shownRules[currentIndex];
    const newOrder = shownRules.map((r) => r.process_name);
    newOrder.splice(currentIndex, 1);
    newOrder.splice(targetIndex, 0, moved.process_name);

    setPending({ base: rules, order: newOrder });
    setAnnouncement(
      `${moved.display_name} moved to position ${targetIndex + 1} of ${shownRules.length}.`,
    );
    if (!(await onReorderRules(newOrder))) setPending(null);
  };

  /** A move started from the keyboard or a button: keeps focus where the user was. */
  const moveFrom = (origin: HTMLElement | null, currentIndex: number, targetIndex: number) => {
    moveRuleToIndex(currentIndex, targetIndex);
    restoreFocus(origin);
  };

  const { drag, onPointerDown } = useDragReorder({
    enabled: canReorder,
    onDrop: (from, to) => moveRuleToIndex(from, to),
  });

  /** The removed app's buttons are gone, so the app that takes its place gets the focus. */
  const removeRule = async (index: number) => {
    const names = shownRules.filter(isFound).map((r) => r.process_name);
    const place = names.indexOf(shownRules[index].process_name);
    if (!(await onDeleteRule(names[place]))) return;
    names.splice(place, 1);
    requestAnimationFrame(() => {
      // The user went on to something else, such as the search, while it was removed.
      if (document.activeElement !== document.body) return;
      // The Claude Code entry has no editor and takes no focus.
      const [before, after] = [names.slice(0, place).reverse(), names.slice(place)];
      for (const name of [...after, ...before]) {
        const row = rowIn(listRef.current, name)?.querySelector<HTMLElement>("[data-row-focus]");
        if (row) return row.focus();
      }
      onNothingToFocus();
    });
  };

  const handleRowKeyDown = (event: React.KeyboardEvent<HTMLLIElement>, index: number) => {
    if (!canReorder || !event.altKey || isNoDragTarget(event.target)) return;
    let target = index;
    if (event.key === "ArrowUp") target = index - 1;
    else if (event.key === "ArrowDown") target = index + 1;
    else return;
    event.preventDefault();
    moveFrom(document.activeElement as HTMLElement | null, index, target);
  };

  return (
    <>
      <ol ref={listRef} className="flex flex-col gap-3 pr-1">
        {shownRules.map((rule, idx) => {
          const isPicked = picked?.processName === rule.process_name;
          let itemClass = "list-none";
          // Neighbors slide aside while a drag runs; the drop itself does not animate.
          if (drag && idx !== drag.from) {
            itemClass += " motion-safe:transition-transform motion-safe:duration-150 motion-safe:ease-out";
          }
          return (
            <li
              key={rule.process_name}
              data-app={rule.process_name}
              hidden={!isFound(rule)}
              className={`${itemClass} scroll-my-3`}
              style={dragStyle(drag, idx)}
              onPointerDown={(event) => onPointerDown(event, idx)}
              onDragStart={(event) => event.preventDefault()}
              onKeyDown={(event) => handleRowKeyDown(event, idx)}
            >
              <AppRuleCard
                rule={rule}
                index={idx}
                totalRules={shownRules.length}
                canReorder={canReorder}
                pick={isPicked ? picked : null}
                addedNote={isPicked ? addedNote : undefined}
                onEditorClose={() => {
                  if (isPicked) onPickedClose();
                  focusRow(rule.process_name);
                }}
                lifted={drag !== null && drag.from === idx}
                onUpdate={onUpdateRule}
                onDelete={() => removeRule(idx)}
                onMoveUp={(origin) => moveFrom(origin, idx, idx - 1)}
                onMoveDown={(origin) => moveFrom(origin, idx, idx + 1)}
                onMoveTo={(newIndex) => moveRuleToIndex(idx, newIndex)}
                claudeCodeLine={claudeCodeLine}
                livePresence={livePresence}
              />
            </li>
          );
        })}
      </ol>
      {!rules.some(isFound) && (
        <p className="py-6 text-[13px] leading-snug text-muted-ink">
          No app in your list has that name.
        </p>
      )}
      <p className="sr-only" aria-live="polite">
        {announcement}
      </p>
    </>
  );
}
