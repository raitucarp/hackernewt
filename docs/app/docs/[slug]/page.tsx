import type { Metadata } from "next";
import Link from "next/link";
import { notFound } from "next/navigation";

import { BlockView } from "@/components/docs/BlockView";
import { DocsNav } from "@/components/docs/DocsNav";
import { Shot } from "@/components/docs/Shot";
import { AppIcon } from "@/components/ui/AppIcon";
import { Rich } from "@/components/ui/Rich";
import { JsonLd } from "@/components/seo/JsonLd";
import { neighbours, page, pages } from "@/lib/docs";
import { docSchema } from "@/lib/schema";
import { pageMeta } from "@/lib/seo";
import { site } from "@/lib/site";

export function generateStaticParams() {
  return pages.map((p) => ({ slug: p.slug }));
}

export async function generateMetadata({ params }: { params: Promise<{ slug: string }> }): Promise<Metadata> {
  const doc = page((await params).slug);
  if (!doc) return {};
  return pageMeta({
    title: doc.title,
    description: doc.intro,
    path: `/docs/${doc.slug}/`,
    article: true,
    keywords: [doc.title, doc.group, "HackerNewt", ...site.keywords],
    imageAlt: doc.hero ? `${doc.title}: ${doc.hero.alt}` : undefined,
  });
}

// A docs page in the app's three panels: navigation on the left, the page
// in the middle (with a header bar and back arrow, like the app's center
// panel), and "On this page" on the right.
export default async function DocPageView({ params }: { params: Promise<{ slug: string }> }) {
  const doc = page((await params).slug);
  if (!doc) notFound();
  const [prev, next] = neighbours(doc.slug);
  return (
    <div className="mx-auto grid max-w-[1440px] gap-3 px-3 py-3 lg:grid-cols-[290px_minmax(0,1fr)] xl:grid-cols-[290px_minmax(0,1fr)_250px]">
      <aside className="hidden lg:block">
        <div className="sticky top-[68px] max-h-[calc(100vh-80px)] overflow-y-auto">
          <DocsNav active={doc.slug} />
        </div>
      </aside>
      <main className="panel min-w-0 overflow-hidden">
        <JsonLd data={docSchema(doc)} />
        <div className="flex h-[52px] items-center gap-2.5 border-b border-hairline px-3.5">
          <Link href="/docs/" title="All docs" className="flex size-8 items-center justify-center rounded-full hover:bg-surface-hover">
            <AppIcon name="back" className="size-4" />
          </Link>
          <span className="text-lg font-bold">{doc.title}</span>
          <span className="ml-auto hidden items-center gap-2 text-xs text-muted sm:flex">
            <span className="live-dot size-2 rounded-full bg-live" />
            {doc.group}
          </span>
        </div>
        <header className="doc-hero px-5 pt-8 pb-8 sm:px-8">
          <span className={`doc-icon flex size-12 items-center justify-center rounded-2xl bg-sunken ${doc.tone}`}>
            <AppIcon name={doc.icon} className="size-6" />
          </span>
          <h1 className="mt-5 text-3xl font-extrabold tracking-tight sm:text-4xl">{doc.title}</h1>
          <p className="prose-doc mt-3 max-w-3xl text-lg text-muted">
            <Rich text={doc.intro} />
          </p>
          {doc.hero && <Shot shot={doc.hero} priority />}
        </header>
        {doc.blocks.map((block) => (
          <BlockView key={block.id} block={block} />
        ))}
        <footer className="grid gap-3 border-t border-hairline p-5 sm:grid-cols-2 sm:p-8">
          {prev ? (
            <Link href={`/docs/${prev.slug}/`} className="card px-4 py-3 hover:border-ember/40">
              <span className="text-xs text-muted">Previous</span>
              <span className="block font-semibold">{prev.title}</span>
            </Link>
          ) : (
            <span />
          )}
          {next && (
            <Link href={`/docs/${next.slug}/`} className="card px-4 py-3 text-right hover:border-ember/40">
              <span className="text-xs text-muted">Next</span>
              <span className="block font-semibold">{next.title}</span>
            </Link>
          )}
        </footer>
      </main>
      <aside className="hidden xl:block">
        <div className="sticky top-[68px] flex flex-col gap-3">
          <nav className="panel p-4" aria-label="On this page">
            <p className="flex items-center gap-2 text-xs font-semibold tracking-wide text-muted uppercase">
              <AppIcon name="pulse" className="size-3.5 text-ember" />
              On this page
            </p>
            <ul className="mt-3 space-y-1 text-sm">
              {doc.blocks.map((b) => (
                <li key={b.id}>
                  <a href={`#${b.id}`} className="block rounded-lg px-2 py-1 text-muted hover:bg-surface-hover hover:text-fg">
                    {b.title}
                  </a>
                </li>
              ))}
            </ul>
          </nav>
          <Link href="/download/" className="panel flex items-center gap-3 p-4 hover:border-ember/40">
            <span className="bg-accent flex size-9 items-center justify-center rounded-xl text-white">
              <AppIcon name="download" className="size-4" />
            </span>
            <span>
              <span className="block text-sm font-semibold">Get HackerNewt</span>
              <span className="block text-xs text-muted">Windows, macOS, Linux</span>
            </span>
          </Link>
        </div>
      </aside>
    </div>
  );
}
