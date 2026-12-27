import { ArrowUp } from "lucide-react";
import type { ReactNode } from "react";
import { ClaudeCodeChats } from "../components/ClaudeCodeChats";
import { PresenceCard } from "../components/PresenceCard";
import { BandState } from "../components/StatusBand";
import { usePresence } from "../hooks/usePresence";

/** One line of guidance for states where the preview is not what Discord shows. */
const GUIDANCE: Partial<Record<BandState, string>> = {
  off: "Sharing is off, so friends see nothing. Turn on Share above to show this card.",
  disconnected:
    "Discord isn't connected, so friends see nothing. Open the Discord desktop app and Better RPC connects on its own.",
};

interface DashboardProps {
  bandState: BandState;
}

interface NothingShownProps {
  title: string;
  hint: string;
  children: ReactNode;
}

/** Replaces the preview while Better RPC sends nothing. */
function NothingShown({ title, hint, children }: NothingShownProps) {
  return (
    <div className="flex flex-col items-center gap-4">
      <section
        className="w-full max-w-[340px] flex flex-col gap-2 p-4 bg-surface-indigo neo-card neo-shadow-sm"
        style={{ borderRadius: "8px" }}
      >
        <h2 className="text-[15px] font-extrabold font-display uppercase text-ink">{title}</h2>
        <p className="text-[13px] leading-snug text-ink">{children}</p>
        <p className="text-[12px] leading-snug text-muted-ink">{hint}</p>
      </section>
      <ClaudeCodeChats />
    </div>
  );
}

/** The "Now" view: a preview of the Discord profile card with the current activity. */
export function Dashboard({ bandState }: DashboardProps) {
  const { presence, priorityInfo, discordUser } = usePresence();
  const guidance = GUIDANCE[bandState];
  const dimmed = guidance !== undefined;

  if (bandState === "paused") {
    return (
      <NothingShown
        title="Discord shows your game"
        hint="You can change this in Settings, under Let Discord show my games."
      >
        Better RPC shows nothing until you close it. Then your apps come back.
      </NothingShown>
    );
  }

  if (bandState === "live" && !presence) {
    return (
      <NothingShown
        title="Friends see nothing right now"
        hint="Your status shows when you use another app."
      >
        Better RPC has no app to show. Apps you switched off, password managers and some
        private windows stay hidden.
      </NothingShown>
    );
  }

  return (
    <div className="flex flex-col items-center gap-4">
      <span
        className="neo-tilt self-center text-[12px] font-extrabold font-display uppercase tracking-wider px-2.5 py-0.5 bg-magenta-accent text-ink-dark neo-border-2"
        style={{
          boxShadow: "3px 3px 0 var(--neo-shadow-color)",
          borderRadius: "4px",
        }}
      >
        What friends see
      </span>

      <div
        className={`w-full flex justify-center transition-opacity duration-150 ${dimmed ? "opacity-40 grayscale" : ""}`}
      >
        <PresenceCard presence={presence} user={discordUser} />
      </div>

      {guidance && (
        <p className="w-full max-w-[340px] text-center text-[13px] leading-snug text-muted-ink">
          {guidance}
        </p>
      )}

      {priorityInfo.active && bandState === "live" && (
        <div
          className="w-full max-w-[340px] flex items-start gap-3 p-3 bg-surface-indigo neo-border-2 neo-shadow-sm"
          style={{ borderRadius: "8px" }}
        >
          <span
            aria-hidden
            className="shrink-0 w-6 h-6 flex items-center justify-center bg-magenta-accent text-ink-dark neo-border-2"
            style={{ borderRadius: "4px" }}
          >
            <ArrowUp size={14} strokeWidth={3} />
          </span>
          <p className="text-[13px] leading-snug text-ink">
            Showing{" "}
            <strong className="font-bold">
              {priorityInfo.prioritized_app || "an app"}
            </strong>{" "}
            instead of{" "}
            <strong className="font-bold">
              {priorityInfo.foreground_app || "the app in focus"}
            </strong>
            , the app in focus.{" "}
            <span className="text-muted-ink">
              With My list first, the top open app in your list shows.
            </span>
          </p>
        </div>
      )}

      <ClaudeCodeChats />
    </div>
  );
}
