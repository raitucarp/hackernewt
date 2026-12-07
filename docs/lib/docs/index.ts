import type { FindEntry } from "@/components/ui/QuickFind";
import type { DocPage } from "@/lib/types";
import { start } from "./start";
import { reading } from "./reading";
import { people } from "./people";
import { you } from "./you";
import { yours } from "./yours";
import { reference } from "./reference";

/** Every docs page, in reading order. Group order follows this list. */
export const pages: DocPage[] = [...start, ...reading, ...people, ...you, ...yours, ...reference];

export function page(slug: string): DocPage | undefined {
  return pages.find((p) => p.slug === slug);
}

/** Pages by group, in order. */
export function groups(): [string, DocPage[]][] {
  const out: [string, DocPage[]][] = [];
  for (const p of pages) {
    const last = out.at(-1);
    if (last && last[0] === p.group) last[1].push(p);
    else out.push([p.group, [p]]);
  }
  return out;
}

/** The pages before and after `slug`. */
export function neighbours(slug: string): [DocPage | undefined, DocPage | undefined] {
  const at = pages.findIndex((p) => p.slug === slug);
  return [pages[at - 1], pages[at + 1]];
}

/** What the title bar's search looks through: every page and section. */
export function findEntries(): FindEntry[] {
  return pages.flatMap((p) => [
    { title: p.title, page: p.subtitle, href: `/docs/${p.slug}/`, icon: p.icon, text: p.intro },
    ...p.blocks.map((b) => ({
      title: b.title,
      page: p.title,
      href: `/docs/${p.slug}/#${b.id}`,
      icon: p.icon,
      text: [...(b.body ?? []), ...(b.controls ?? []).map((c) => `${c.name} ${c.does}`)].join(" "),
    })),
  ]);
}
