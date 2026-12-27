import { Check, X } from "lucide-react";
import { useLayoutEffect, useRef, useState, type ReactNode } from "react";
import { useIsWide } from "../hooks/useIsWide";
import { usePresence } from "../hooks/usePresence";
import { PresenceData } from "../types";
import { PresenceActivity } from "./PresenceActivity";
import { PresenceCard } from "./PresenceCard";

/** What a music app looks like without any setup. */
const EXAMPLE: PresenceData = {
  activity_name: "Better Rich Presence",
  details: "Spotify",
  state: "Playing media",
  large_image: "spotify.exe",
  large_text: "Spotify",
  timestamp: 0,
};

const SEEN = ["The app you are using", "What you do in it, like “Designing”", "File and project names in code editors"];
const NOT_SEEN = ["Page, document and song titles, unless you turn them on", "Pages you open in private windows", "Password managers, unless you add them to your list"];

/** A piece of the app on the colored side of the guide. */
function Piece({ children }: { children: ReactNode }) {
  return (
    <div
      className="w-full max-w-[300px] p-3 bg-surface-indigo text-ink neo-border neo-shadow-sm"
      style={{ borderRadius: "8px" }}
    >
      {children}
    </div>
  );
}

function Facts({ title, items, seen }: { title: string; items: string[]; seen: boolean }) {
  const Icon = seen ? Check : X;
  return (
    <div>
      <h3 className="mb-1 text-[13px] text-ink">{title}</h3>
      <ul className="flex flex-col gap-1">
        {items.map((item) => (
          <li key={item} className="flex gap-2 text-[13px] leading-snug">
            <Icon
              size={14}
              strokeWidth={3.5}
              aria-hidden
              className={`mt-0.5 shrink-0 ${seen ? "text-green-accent" : "text-muted-ink"}`}
            />
            {item}
          </li>
        ))}
      </ul>
    </div>
  );
}

interface Step {
  title: string;
  text: string[];
  picture: ReactNode;
}

interface FirstRunGuideProps {
  onComplete: () => Promise<void>;
}

/** Shown once on a new installation, and again from Settings: what the app does,
 *  what it needs, and what friends can see. */
export function FirstRunGuide({ onComplete }: FirstRunGuideProps) {
  const { connectionInfo, discordUser } = usePresence();
  const isWide = useIsWide();
  const [index, setIndex] = useState(0);
  const [isSaving, setIsSaving] = useState(false);
  const [saveFailed, setSaveFailed] = useState(false);
  const dialogRef = useRef<HTMLDialogElement>(null);
  const nextRef = useRef<HTMLButtonElement>(null);

  // A modal dialog keeps the keyboard inside and gives focus back when it closes.
  // That needs it to close before React removes it.
  useLayoutEffect(() => {
    const dialog = dialogRef.current;
    dialog?.showModal();
    nextRef.current?.focus();
    return () => dialog?.close();
  }, []);

  const steps: Step[] = [
    {
      title: "Friends see what you're doing",
      text: [
        "Better Rich Presence shows the app you are using on your Discord profile. When you switch apps, it changes by itself.",
        "There is nothing to set up.",
      ],
      picture: (
        <>
          <span
            className="neo-tilt px-2.5 py-0.5 text-[12px] font-extrabold font-display uppercase tracking-wider bg-magenta-accent text-ink-dark neo-border-2"
            style={{ boxShadow: "3px 3px 0 var(--neo-shadow-color)", borderRadius: "4px" }}
          >
            What friends see
          </span>
          {isWide ? (
            <PresenceCard presence={EXAMPLE} user={discordUser} />
          ) : (
            <Piece>
              <PresenceActivity presence={EXAMPLE} />
            </Piece>
          )}
        </>
      ),
    },
    {
      title: "Keep Discord open",
      text: [
        "Better Rich Presence works with the Discord app on this computer. Open it and sign in there as usual.",
        "It never asks for your password, and you need no browser extension.",
      ],
      picture: (
        <Piece>
          <p className="flex items-center gap-2.5 text-[14px] font-bold font-display">
            <span
              aria-hidden
              className={`w-3.5 h-3.5 shrink-0 neo-border-2 ${connectionInfo.connected ? "bg-green-accent" : "bg-yellow-accent"}`}
            />
            {connectionInfo.connected ? "Connected to Discord" : "Looking for Discord"}
          </p>
          <p className="mt-1 text-[13px] leading-snug text-muted-ink">
            {connectionInfo.connected
              ? "All good. You can leave it like this."
              : "Open the Discord app and this turns green. You can also do it later."}
          </p>
        </Piece>
      ),
    },
    {
      title: "You decide what they see",
      text: [
        "To show nothing, turn off Share at the top of the window. To hide one app, add it in Apps and switch it off.",
        "Everyone who can see your Discord profile can see your status.",
      ],
      picture: (
        <Piece>
          <div className="flex flex-col gap-3">
            <Facts title="Friends see" items={SEEN} seen />
            <Facts title="Friends don't see" items={NOT_SEEN} seen={false} />
          </div>
        </Piece>
      ),
    },
  ];
  const step = steps[index];
  const isLast = index === steps.length - 1;

  // A second Escape closes a dialog whatever `onCancel` says. Until it is saved
  // that the guide was seen, it has to stay.
  const reopen = () => {
    const dialog = dialogRef.current;
    if (dialog && !dialog.open) dialog.showModal();
  };

  const finish = async () => {
    if (isSaving) return;
    setIsSaving(true);
    setSaveFailed(false);
    try {
      await onComplete();
    } catch {
      setSaveFailed(true);
      setIsSaving(false);
      reopen();
    }
  };

  const goBack = () => {
    setIndex(index - 1);
    // The first step has no Back button to keep the focus.
    if (index === 1) nextRef.current?.focus();
  };

  let nextLabel = isLast ? "Get started" : "Continue";
  if (isSaving) nextLabel = "Saving…";

  return (
    <dialog
      ref={dialogRef}
      aria-labelledby="first-run-title"
      aria-describedby="first-run-text"
      className="m-auto w-[calc(100%-32px)] max-w-[460px] h-[min(600px,calc(100%-32px))] max-h-none flex flex-col overflow-hidden bg-surface-indigo text-ink neo-card backdrop:bg-black/70 wide:max-w-[800px] wide:h-[470px]"
      style={{ borderRadius: "12px" }}
      onCancel={(event) => {
        event.preventDefault();
        finish();
      }}
      onClose={() => {
        if (!isSaving) reopen();
      }}
    >
      <div className="flex-1 min-h-0 overflow-y-auto wide:grid wide:grid-cols-[360px_1fr]">
        <div className="flex flex-col items-center justify-center gap-4 px-5 py-6 min-h-[190px] bg-primary dot-grid border-[var(--neo-border-color)] border-b-[3px] wide:border-b-0 wide:border-r-[3px]">
          {step.picture}
        </div>
        <div aria-live="polite" className="flex flex-col gap-3 p-5 wide:justify-center wide:px-8">
          <h2 id="first-run-title" className="text-[20px] leading-tight">
            {step.title}
          </h2>
          <div id="first-run-text" className="flex flex-col gap-2 text-[14px] leading-relaxed">
            {step.text.map((paragraph) => (
              <p key={paragraph}>{paragraph}</p>
            ))}
          </div>
        </div>
      </div>

      <div
        className="shrink-0 px-5 py-3 bg-surface-indigo"
        style={{ borderTop: "3px solid var(--neo-border-color)" }}
      >
        {saveFailed && (
          <p
            role="alert"
            className="mb-3 px-3 py-2 text-[13px] leading-snug font-semibold text-ink-dark bg-danger neo-border-2"
          >
            Couldn't save that you've seen this guide. Try again.
          </p>
        )}
        <div className="flex items-center gap-3">
          <button
            type="button"
            className="mr-auto whitespace-nowrap text-[13px] font-semibold text-muted-ink underline underline-offset-2 hover:text-ink"
            onClick={finish}
            disabled={isSaving}
          >
            Skip guide
          </button>
          <span className="whitespace-nowrap text-[13px] text-muted-ink max-[400px]:sr-only">
            {index + 1} of {steps.length}
          </span>
          {index > 0 && (
            <button
              type="button"
              className="neo-btn px-3 py-2 text-[12px] bg-surface-onyx text-ink"
              style={{ borderRadius: "6px" }}
              onClick={goBack}
              disabled={isSaving}
            >
              Back
            </button>
          )}
          <button
            ref={nextRef}
            type="button"
            className="neo-btn whitespace-nowrap px-4 py-2 text-[12px] bg-primary text-white"
            style={{ borderRadius: "6px" }}
            onClick={isLast ? finish : () => setIndex(index + 1)}
            disabled={isSaving}
          >
            {nextLabel}
          </button>
        </div>
      </div>
    </dialog>
  );
}
