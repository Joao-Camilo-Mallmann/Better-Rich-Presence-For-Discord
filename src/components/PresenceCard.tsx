import { useEffect, useState } from "react";
import { DiscordUser, PresenceData } from "../types";
import { PresenceActivity } from "./PresenceActivity";

const avatarColors = [
  "#5865F2",
  "#ED4245",
  "#FEE75C",
  "#EB459E",
  "#57F287",
  "#F47B67",
];

interface PresenceCardProps {
  presence: PresenceData | null;
  /** `null` until Discord says who the user is. */
  user: DiscordUser | null;
}

export function PresenceCard({ presence, user }: PresenceCardProps) {
  const name = user?.username ?? "You";
  const avatarUrl = user?.avatar_url;
  const [elapsed, setElapsed] = useState<string>("");
  const [failedAvatarUrl, setFailedAvatarUrl] = useState<string | null>(null);

  useEffect(() => {
    if (!presence?.timestamp) {
      setElapsed("");
      return;
    }

    const updateTimer = () => {
      const diff = Math.max(
        0,
        Math.floor(Date.now() / 1000) - presence.timestamp!,
      );
      const h = Math.floor(diff / 3600);
      const m = Math.floor((diff % 3600) / 60);
      const s = diff % 60;
      const pad = (n: number) => n.toString().padStart(2, "0");
      setElapsed(`${h > 0 ? `${pad(h)}:` : ""}${pad(m)}:${pad(s)} elapsed`);
    };

    updateTimer();
    const interval = setInterval(updateTimer, 1000);
    return () => clearInterval(interval);
  }, [presence?.timestamp]);

  const getAvatarColor = (name: string) =>
    avatarColors[
      name.length > 0 ? name.charCodeAt(0) % avatarColors.length : 0
    ];

  return (
    <div
      className="w-full max-w-[340px] overflow-hidden text-white font-body select-none shrink-0 neo-card bg-surface-indigo"
      style={{ borderRadius: "12px" }}
    >
      <div
        className="h-16"
        style={{
          background: "linear-gradient(120deg, #5865f2 0%, #2c327d 100%)",
          borderBottom: "3px solid var(--neo-border-color)",
        }}
      />
      <div className="px-4 pb-4">
        <div
          className="relative -mt-10 w-[76px] h-[76px] rounded-full"
          style={{
            border: "4px solid var(--neo-border-color)",
            backgroundColor: "var(--surface-black)",
          }}
        >
          {avatarUrl && failedAvatarUrl !== avatarUrl ? (
            <img
              src={avatarUrl}
              alt=""
              className="w-full h-full rounded-full object-cover"
              onError={() => setFailedAvatarUrl(avatarUrl)}
            />
          ) : (
            <div
              className="w-full h-full rounded-full flex items-center justify-center text-2xl font-extrabold text-white"
              style={{ backgroundColor: getAvatarColor(name) }}
            >
              {name.charAt(0).toUpperCase()}
            </div>
          )}
          <div
            className="absolute -bottom-0.5 -right-0.5 w-[22px] h-[22px] rounded-full bg-green-accent"
            style={{ border: "3px solid var(--neo-border-color)" }}
          />
        </div>

        <p className="mt-2 text-[18px] leading-tight font-extrabold font-display truncate">
          {name}
        </p>
        {presence?.details && (
          <p
            className="mt-0.5 text-[13px] leading-snug text-zinc-300 truncate"
            title="How member and friends lists show you"
          >
            Playing <span className="font-semibold text-white">{presence.details}</span>
          </p>
        )}

        <div className="mt-3 p-3 bg-black/35" style={{ borderRadius: "8px" }}>
          <p className="mb-2 text-[12px] font-semibold text-zinc-300">Playing</p>
          <PresenceActivity presence={presence}>
            {elapsed && (
              <div className="mt-1 text-[12px] leading-tight truncate text-zinc-300/80">
                {elapsed}
              </div>
            )}
          </PresenceActivity>
        </div>
      </div>
    </div>
  );
}
