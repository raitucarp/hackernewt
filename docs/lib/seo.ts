import type { Metadata } from "next";

import { site } from "@/lib/site";

// Search results and link previews show about this many characters.
const DESCRIPTION = 158;

/** Docs text without its **bold**, `code` and [link](/x/) markup. */
export function plain(text: string): string {
  return text
    .replace(/\*\*([^*]+)\*\*/g, "$1")
    .replace(/`([^`]+)`/g, "$1")
    .replace(/\[([^\]]+)\]\([^)]+\)/g, "$1")
    .replace(/\s+/g, " ")
    .trim();
}

/** `text` cut at a word to fit a search result, with an ellipsis if cut. */
export function clip(text: string, max = DESCRIPTION): string {
  const flat = plain(text);
  if (flat.length <= max) return flat;
  const cut = flat.slice(0, max - 1);
  const word = cut.lastIndexOf(" ");
  return `${(word > max * 0.6 ? cut.slice(0, word) : cut).replace(/[\s,;:.–—-]+$/, "")}…`;
}

type Page = {
  /** The page's own title; the layout adds "· HackerNewt". */
  title: string;
  description: string;
  /** Path with a trailing slash, e.g. `/docs/feeds/`. */
  path: string;
  /** Docs pages are articles; the rest are pages of the website. */
  article?: boolean;
  /** Words that say what the page is about. */
  keywords?: string[];
  /** What the share image shows, for people who can't see it. */
  imageAlt?: string;
};

/**
 * Title, description, canonical address, and the Open Graph and X (Twitter)
 * cards for one page. The share image is the page's `og.png` route
 * (see lib/og.tsx), a real .png file so every network accepts it.
 */
export function pageMeta({ title, description, path, article, keywords, imageAlt }: Page): Metadata {
  const text = clip(description);
  const full = `${title} · ${site.name}`;
  const image = { url: `${path}og.png`, width: 1200, height: 630, type: "image/png", alt: imageAlt ?? `${title}: ${site.name}` };
  return {
    title,
    description: text,
    keywords: keywords ?? [...site.keywords],
    alternates: { canonical: path },
    openGraph: {
      title: full,
      description: text,
      url: path,
      siteName: site.name,
      locale: "en_US",
      type: article ? "article" : "website",
      images: [image],
    },
    twitter: { card: "summary_large_image", title: full, description: text, images: [image] },
  };
}

/** The absolute address of a path on the site. */
export function absolute(path: string): string {
  return new URL(path, site.url).toString();
}
