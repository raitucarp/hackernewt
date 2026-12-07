import type { FindEntry } from "@/components/ui/QuickFind";
import type { DocKind, DocPage } from "@/lib/types";
import { explanation } from "./explanation";
import { howto } from "./howto";
import { learn } from "./learn";
import { people } from "./people";
import { reading } from "./reading";
import { reference } from "./reference";
import { you } from "./you";
import { yours } from "./yours";

/** Every docs page, in reading order. Kind and group order follow this list. */
export const pages: DocPage[] = [...learn, ...reading, ...people, ...you, ...yours, ...howto, ...reference, ...explanation];

/** Diátaxis's four kinds of docs plus the feature tours, as the sidebar and index name them. */
export const kinds: Record<DocKind, { title: string; blurb: string }> = {
  learn: { title: "Learn", blurb: "Short lessons to follow from start to finish." },
  feature: { title: "Features", blurb: "Every part of the app, and what each button in it does." },
  howto: { title: "How-to guides", blurb: "One goal each, in as few steps as it takes." },
  reference: { title: "Reference", blurb: "Keys, menus, settings, flags, files and badges, to look up." },
  explanation: { title: "Explanation", blurb: "How HackerNewt works, and why it works that way." },
};

/** Pages by kind, each split into its groups, in order. */
export function sections(): { kind: DocKind; groups: [string, DocPage[]][] }[] {
  const out: { kind: DocKind; groups: [string, DocPage[]][] }[] = [];
  for (const [group, list] of groups()) {
    const kind = list[0].kind;
    const last = out.at(-1);
    if (last && last.kind === kind) last.groups.push([group, list]);
    else out.push({ kind, groups: [[group, list]] });
  }
  return out;
}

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
