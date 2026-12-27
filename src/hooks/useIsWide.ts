import { useSyncExternalStore } from "react";

/** The same width as `--breakpoint-wide` in globals.css. */
const wide = window.matchMedia("(min-width: 840px)");

const subscribe = (onChange: () => void) => {
  wide.addEventListener("change", onChange);
  return () => wide.removeEventListener("change", onChange);
};

/** Whether the window has room for the Now view beside the others. */
export const useIsWide = () => useSyncExternalStore(subscribe, () => wide.matches);
