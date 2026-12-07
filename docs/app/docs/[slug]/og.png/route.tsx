import { kinds, page, pages } from "@/lib/docs";
import { ogCard } from "@/lib/og";
import { clip } from "@/lib/seo";

export const dynamic = "force-static";
export const dynamicParams = false;

export function generateStaticParams() {
  return pages.map((p) => ({ slug: p.slug }));
}

// Each docs page's share image, /docs/<slug>/og.png: its title, a line
// about it, and its screenshot when it has one.
export async function GET(_: Request, { params }: { params: Promise<{ slug: string }> }) {
  const doc = page((await params).slug);
  if (!doc) return new Response("Not found", { status: 404 });
  const kind = kinds[doc.kind].title;
  return ogCard({
    eyebrow: kind === doc.group ? `Docs · ${kind}` : `${kind} · ${doc.group}`,
    title: doc.title,
    text: clip(doc.intro, doc.hero ? 110 : 170),
    shot: doc.hero ? `shots/${doc.hero.file}` : undefined,
  });
}
