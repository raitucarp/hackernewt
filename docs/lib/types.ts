import type { AppIconName } from "@/components/ui/AppIcon";

/** A capture of the desktop app, in public/shots. */
export type Shot = { file: string; alt: string; caption?: string };

/** One thing on screen and what using it does. */
export type Control = {
  icon?: AppIconName;
  /** The label or name, as the app shows it. */
  name: string;
  /** How it's used: Click, Right-click, Hover, Type, Scroll, Drag or a key. */
  how?: string;
  does: string;
};

/** A section of a docs page. Text may use **bold** and `code`. */
export type Block = {
  id: string;
  title: string;
  body?: string[];
  shot?: Shot;
  controls?: Control[];
  tip?: string;
};

export type DocPage = {
  slug: string;
  title: string;
  /** One line under the title, like the app's navigation rows. */
  subtitle: string;
  icon: AppIconName;
  /** Tailwind text colour for the icon, e.g. "text-ember". */
  tone: string;
  group: string;
  intro: string;
  hero?: Shot;
  blocks: Block[];
};
