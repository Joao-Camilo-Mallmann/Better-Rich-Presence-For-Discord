import type { ReactNode } from "react";
import { PresenceData } from "../types";
import { AppIcon } from "./AppIcon";

interface PresenceActivityProps {
  presence: PresenceData | null;
  /** Drawn under the lines, e.g. the elapsed time. */
  children?: ReactNode;
}

/** An activity the way Discord draws it: the application's name in bold, then two lines. */
export function PresenceActivity({ presence, children }: PresenceActivityProps) {
  const activityName = presence?.activity_name || "Better Rich Presence";
  const details = presence?.details || "No application running";
  // Discord leaves an empty line out.
  const state = presence?.details ? presence.state : "Waiting for detection...";

  return (
    <div className="flex items-start gap-3 text-left">
      <div
        className="relative w-[60px] h-[60px] flex-shrink-0 flex items-center justify-center overflow-visible neo-border-2 neo-shadow-sm"
        style={{
          backgroundColor: "rgba(255,255,255,0.05)",
          borderRadius: "8px",
        }}
      >
        {presence ? (
          <span className="contents" title={presence.large_text}>
            <AppIcon
              name={presence.large_image}
              label={presence.large_text}
              className="w-full h-full object-contain p-1"
              size={52}
            />
          </span>
        ) : (
          <div className="text-xl font-bold text-zinc-400">?</div>
        )}
        {presence?.small_image && (
          <div
            className="absolute -bottom-1.5 -right-1.5 w-6 h-6 rounded-full flex items-center justify-center overflow-hidden bg-surface-black neo-border-2"
            title={presence.small_text || ""}
          >
            <AppIcon
              name={presence.small_image}
              className="w-4 h-4 object-contain"
              size={16}
            />
          </div>
        )}
      </div>
      <div className="flex flex-col min-w-0 flex-1 justify-center py-0.5 select-text">
        <div className="font-bold text-[13px] text-white leading-tight truncate font-display">
          {activityName}
        </div>
        <div className="text-[12px] text-zinc-300 leading-tight truncate mt-1">
          {details}
        </div>
        {state && (
          <div className="text-[12px] leading-tight truncate mt-1 text-zinc-300/80">
            {state}
          </div>
        )}
        {children}
      </div>
    </div>
  );
}
