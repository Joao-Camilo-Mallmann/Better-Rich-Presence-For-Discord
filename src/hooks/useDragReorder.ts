import { useEffect, useRef, useState } from "react";

/** Pixels the pointer must travel before a press becomes a drag, so a click stays a click. */
const DRAG_THRESHOLD = 5;
/** Distance from the scroll container's edge where the list starts scrolling by itself. */
const SCROLL_EDGE = 48;
/** Largest auto-scroll step per frame, reached at the very edge. */
const MAX_SCROLL_STEP = 14;
/** A press inside one of these never starts a drag: the open editor and text fields. */
const NO_DRAG =
  '[data-no-drag], input, textarea, select, [contenteditable=""], [contenteditable="true"]';

/** The drag in progress, in the units the list needs to draw it. */
export interface DragState {
  /** Index the dragged item started at. */
  from: number;
  /** Index the dragged item lands at when released now. */
  to: number;
  /** Vertical travel since the press, in list pixels (scrolling included). */
  dy: number;
  /** Height of the dragged item plus the gap to its neighbor: how far the others move aside. */
  shift: number;
}

interface DragReorderOptions {
  /** False while reordering is not allowed (for example while the list is filtered). */
  enabled: boolean;
  /** Called once on release when the item lands somewhere else. */
  onDrop: (from: number, to: number) => void;
}

/** Whether a press on this element must leave dragging alone. */
export function isNoDragTarget(target: EventTarget | null): boolean {
  return target instanceof Element && target.closest(NO_DRAG) !== null;
}

function scrollContainerOf(element: HTMLElement): HTMLElement {
  for (let node = element.parentElement; node; node = node.parentElement) {
    const { overflowY } = getComputedStyle(node);
    if (overflowY === "auto" || overflowY === "scroll") return node;
  }
  return (document.scrollingElement as HTMLElement | null) ?? document.documentElement;
}

/** Swallows the click the browser sends after a drag, so the card under the pointer stays as it was. */
function swallowNextClick() {
  const swallow = (event: MouseEvent) => {
    event.stopPropagation();
    event.preventDefault();
  };
  window.addEventListener("click", swallow, { capture: true, once: true });
  setTimeout(() => window.removeEventListener("click", swallow, { capture: true }), 0);
}

/**
 * Pointer-driven reordering for a vertical list whose items are the direct
 * children of one element. Call `onPointerDown` from each item; while a drag
 * runs, `drag` says how to draw it. Mouse and pen only: a touch press keeps
 * scrolling the list.
 */
export function useDragReorder({ enabled, onDrop }: DragReorderOptions) {
  const [drag, setDrag] = useState<DragState | null>(null);
  // Ends the running drag without dropping; set while a press is being tracked.
  const abortRef = useRef<(() => void) | null>(null);

  useEffect(() => () => abortRef.current?.(), []);

  const onPointerDown = (event: React.PointerEvent<HTMLElement>, index: number) => {
    if (!enabled || event.button !== 0 || event.pointerType === "touch") return;
    if (isNoDragTarget(event.target)) return;
    const item = event.currentTarget;
    const list = item.parentElement;
    if (!list) return;
    // A press whose release happened outside the window is still tracked: drop it.
    abortRef.current?.();

    const drop = onDrop;
    const pointerId = event.pointerId;
    const startX = event.clientX;
    const startY = event.clientY;
    let lastY = startY;
    let active = false;
    let frame = 0;
    let to = index;
    // Filled in when the drag starts.
    let scroller = document.documentElement;
    let startScroll = 0;
    let middles: number[] = [];
    let shift = 0;
    let minDy = 0;
    let maxDy = 0;

    const measure = () => {
      scroller = scrollContainerOf(list);
      startScroll = scroller.scrollTop;
      const rects = Array.from(list.children).map((child) => child.getBoundingClientRect());
      middles = rects.map((rect) => rect.top + startScroll + rect.height / 2);
      const own = rects[index];
      const after = rects[index + 1];
      const before = rects[index - 1];
      let gap = 0;
      if (after) gap = after.top - own.bottom;
      else if (before) gap = own.top - before.bottom;
      shift = own.height + gap;
      // Keep the dragged item inside the list, so it never grows the scroll area,
      // but always let its middle pass the first and last item's middle.
      const last = rects.length - 1;
      minDy = Math.min(rects[0].top - own.top, middles[0] - middles[index] - 1);
      maxDy = Math.max(rects[last].bottom - own.bottom, middles[last] - middles[index] + 1);
    };

    const update = () => {
      const travel = lastY - startY + scroller.scrollTop - startScroll;
      const dy = Math.min(Math.max(travel, minDy), maxDy);
      const center = middles[index] + dy;
      let next = index;
      for (let i = 0; i < index; i++) {
        if (center < middles[i]) {
          next = i;
          break;
        }
      }
      for (let i = middles.length - 1; i > index; i--) {
        if (center > middles[i]) {
          next = i;
          break;
        }
      }
      to = next;
      setDrag({ from: index, to, dy, shift });
    };

    const autoScroll = () => {
      const isPage = scroller === document.scrollingElement;
      const top = isPage ? 0 : scroller.getBoundingClientRect().top;
      const bottom = isPage ? window.innerHeight : scroller.getBoundingClientRect().bottom;
      let step = 0;
      if (lastY < top + SCROLL_EDGE) {
        step = -Math.min(MAX_SCROLL_STEP, Math.ceil(((top + SCROLL_EDGE - lastY) / SCROLL_EDGE) * MAX_SCROLL_STEP));
      } else if (lastY > bottom - SCROLL_EDGE) {
        step = Math.min(MAX_SCROLL_STEP, Math.ceil(((lastY - bottom + SCROLL_EDGE) / SCROLL_EDGE) * MAX_SCROLL_STEP));
      }
      if (step !== 0) {
        const before = scroller.scrollTop;
        scroller.scrollTop = before + step;
        if (scroller.scrollTop !== before) update();
      }
      frame = requestAnimationFrame(autoScroll);
    };

    const begin = () => {
      active = true;
      measure();
      // Capture keeps the moves coming outside the list; the drag works without it.
      try {
        item.setPointerCapture(pointerId);
      } catch {
        // The pointer is gone already; the release ends the drag as usual.
      }
      window.getSelection()?.removeAllRanges();
      document.body.style.userSelect = "none";
      document.body.style.cursor = "grabbing";
      frame = requestAnimationFrame(autoScroll);
      update();
    };

    const finish = (commit: boolean) => {
      window.removeEventListener("pointermove", handleMove);
      window.removeEventListener("pointerup", handleUp);
      window.removeEventListener("pointercancel", handleCancel);
      window.removeEventListener("keydown", handleKey, true);
      abortRef.current = null;
      if (!active) return;
      cancelAnimationFrame(frame);
      document.body.style.userSelect = "";
      document.body.style.cursor = "";
      if (item.hasPointerCapture(pointerId)) item.releasePointerCapture(pointerId);
      setDrag(null);
      if (commit && to !== index) drop(index, to);
    };

    function handleMove(moveEvent: PointerEvent) {
      if (moveEvent.pointerId !== pointerId) return;
      lastY = moveEvent.clientY;
      if (active) {
        update();
      } else if (Math.hypot(moveEvent.clientX - startX, moveEvent.clientY - startY) >= DRAG_THRESHOLD) {
        begin();
      }
    }

    function handleUp(upEvent: PointerEvent) {
      if (upEvent.pointerId !== pointerId) return;
      if (active) swallowNextClick();
      finish(true);
    }

    function handleCancel(cancelEvent: PointerEvent) {
      if (cancelEvent.pointerId === pointerId) finish(false);
    }

    function handleKey(keyEvent: KeyboardEvent) {
      if (keyEvent.key !== "Escape" || !active) return;
      keyEvent.preventDefault();
      keyEvent.stopPropagation();
      // The button is still down: its release must not open the card either.
      window.addEventListener("pointerup", swallowNextClick, { capture: true, once: true });
      finish(false);
    }

    window.addEventListener("pointermove", handleMove);
    window.addEventListener("pointerup", handleUp);
    window.addEventListener("pointercancel", handleCancel);
    window.addEventListener("keydown", handleKey, true);
    abortRef.current = () => finish(false);
  };

  return { drag, onPointerDown };
}
