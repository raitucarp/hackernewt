import { asset } from "@/lib/asset";

// The desktop app's own icon set (crates/hackernewt/assets/icons, copied to
// public/icons by scripts/icons.mjs), painted in the current text colour.
export const appIcons = [
  "back",
  "bookmark-filled",
  "bookmark",
  "browser",
  "calendar",
  "check",
  "chevron-right",
  "clock",
  "code",
  "comment",
  "copy",
  "database",
  "dice",
  "download",
  "external",
  "folder",
  "globe",
  "heart",
  "inbox",
  "info",
  "karma",
  "keyboard",
  "leaf",
  "link",
  "minus",
  "moon",
  "nav-ask",
  "nav-best",
  "nav-jobs",
  "nav-new",
  "nav-show",
  "nav-top",
  "palette",
  "pin",
  "plus",
  "pulse",
  "refresh",
  "search",
  "send",
  "settings",
  "smile",
  "snowflake",
  "sparkles",
  "sprout",
  "sun",
  "sync",
  "thread",
  "type",
  "upvote",
  "user",
  "users",
  "win-close",
  "win-maximize",
  "win-minimize",
  "win-restore",
] as const;

export type AppIconName = (typeof appIcons)[number];

export function AppIcon({ name, className = "size-4" }: { name: AppIconName; className?: string }) {
  const url = `url(${asset(`/icons/${name}.svg`)})`;
  return <span aria-hidden="true" className={`app-icon ${className}`} style={{ maskImage: url, WebkitMaskImage: url }} />;
}
