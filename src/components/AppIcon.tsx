import { Monitor } from "lucide-react";
import { useState } from "react";
import { findByIdOrExecutable } from "../apps/catalog";

const PUBLIC_ICONS_MARKER = "/public/assets/icons/";
const SAFE_ICON_FILE_RE = /^[a-z0-9_-]+\.png$/;

function localIconPath(url: string): string | null {
  const cleanUrl = url.split(/[?#]/)[0];
  if (cleanUrl.endsWith("/public/logo-256.png")) {
    return "/logo-256.png";
  }
  const markerIndex = cleanUrl.indexOf(PUBLIC_ICONS_MARKER);
  if (markerIndex === -1) {
    return null;
  }
  const file = cleanUrl.slice(markerIndex + PUBLIC_ICONS_MARKER.length);
  if (!SAFE_ICON_FILE_RE.test(file)) {
    return null;
  }
  return `/assets/icons/${file}`;
}

interface AppIconProps {
  name: string;
  className?: string;
  size?: number;
  /** The app's name. Its first letter stands in for a missing icon. */
  label?: string;
}

/** What is drawn for an app without an icon. */
function MissingIcon({ className, size, label }: Omit<Required<AppIconProps>, "name">) {
  const box = { width: size, height: size, flexShrink: 0 };
  const letter = label.trim().charAt(0).toUpperCase();
  if (!letter) return <Monitor className={className} style={box} />;
  return (
    <span
      aria-hidden="true"
      className={`${className} flex items-center justify-center text-ink font-display font-black`}
      style={{ ...box, fontSize: Math.round(size * 0.7), lineHeight: 1 }}
    >
      {letter}
    </span>
  );
}

export function AppIcon({ name, className = "", size = 24, label = "" }: AppIconProps) {
  const [errorState, setErrorState] = useState<{
    forName: string;
    stage: "remote" | "failed";
  } | null>(null);

  const activeError =
    errorState && errorState.forName === name ? errorState.stage : null;
  const trimmed = name ? name.trim() : "";

  if (!trimmed || activeError === "failed") {
    return (
      <MissingIcon className={className} size={size} label={label} />
    );
  }

  let resolvedUrl = trimmed;
  const isHttp = trimmed.startsWith("http://");
  const isSafeUrl = trimmed.startsWith("https://") || trimmed.startsWith("/");

  if (isHttp) {
    return (
      <MissingIcon className={className} size={size} label={label} />
    );
  }

  if (!isSafeUrl) {
    const app = findByIdOrExecutable(trimmed);
    if (app && app.icon_url) {
      resolvedUrl = app.icon_url;
    } else {
      return (
        <MissingIcon className={className} size={size} label={label} />
      );
    }
  }

  const localPath = localIconPath(resolvedUrl);
  const hasRemoteFallback =
    resolvedUrl.startsWith("https://") && resolvedUrl !== localPath;

  let imgSrc = resolvedUrl;
  if (localPath && activeError !== "remote") {
    imgSrc = localPath;
  } else if (!localPath && !resolvedUrl.startsWith("https://") && !resolvedUrl.startsWith("/")) {
    return (
      <MissingIcon className={className} size={size} label={label} />
    );
  }

  const handleError = () => {
    if (localPath && activeError !== "remote" && hasRemoteFallback) {
      setErrorState({ forName: name, stage: "remote" });
    } else {
      setErrorState({ forName: name, stage: "failed" });
    }
  };

  return (
    <img
      src={imgSrc}
      alt=""
      className={className}
      style={{ width: size, height: size, objectFit: "contain", flexShrink: 0 }}
      onError={handleError}
    />
  );
}
