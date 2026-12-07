import type { Metadata } from "next";
import Link from "next/link";

import { DocsNav } from "@/components/docs/DocsNav";
import { JsonLd } from "@/components/seo/JsonLd";
import { AppIcon } from "@/components/ui/AppIcon";
import { asset } from "@/lib/asset";
import { kinds, sections } from "@/lib/docs";
import { breadcrumbs } from "@/lib/schema";
import { pageMeta } from "@/lib/seo";

export const metadata: Metadata = pageMeta({
  title: "Documentation",
  description: "Lessons, feature tours, how-to guides, reference and explanations for HackerNewt: every button, menu, key and setting.",
  path: "/docs/",
});

// Every docs page as a card in a masonry: Learn, Features (by area), How-to
// guides, Reference and Explanation, each with a line saying what it's for.
export default function DocsHome() {
  return (
    <div className="mx-auto grid max-w-[1440px] gap-3 px-3 py-3 lg:grid-cols-[290px_minmax(0,1fr)]">
      <aside className="hidden lg:block">
        <div className="sticky top-[68px] max-h-[calc(100vh-80px)] overflow-y-auto">
          <DocsNav />
        </div>
      </aside>
      <main className="panel min-w-0 overflow-hidden p-5 sm:p-8">
        <JsonLd
          data={breadcrumbs([
            ["Home", "/"],
            ["Docs", "/docs/"],
          ])}
        />
        <div className="doc-hero -mx-5 -mt-5 px-5 pt-5 pb-2 sm:-mx-8 sm:-mt-8 sm:px-8 sm:pt-8">
        <p className="eyebrow text-xs font-bold tracking-[0.2em] text-ember uppercase">Documentation</p>
        <h1 className="mt-3 text-3xl font-extrabold tracking-tight sm:text-4xl">Everything HackerNewt does, and <span className="text-gradient">every button</span> that does it.</h1>
        <p className="mt-3 max-w-2xl text-muted">
          Each page shows the feature in the real app, then goes through what you can click, hover, right-click or type there. Press{" "}
          <kbd className="rounded-md border border-edge px-1.5 font-mono text-xs">Ctrl K</kbd> to search them all.
        </p>
        <nav className="mt-6 flex flex-wrap gap-2 text-sm" aria-label="Kinds of docs">
          {sections().map(({ kind }) => (
            <a key={kind} href={`#${kind}`} className="rounded-full border border-edge px-3.5 py-1.5 text-muted transition-colors hover:border-ember/50 hover:text-fg">
              {kinds[kind].title}
            </a>
          ))}
          <Link href="/download/" className="rounded-full border border-edge px-3.5 py-1.5 text-muted transition-colors hover:border-ember/50 hover:text-fg">
            Download
          </Link>
        </nav>
        </div>
        {sections().map(({ kind, groups }) => (
          <section key={kind} id={kind} className="mt-12 scroll-mt-20">
            <h2 className="text-2xl font-extrabold tracking-tight">{kinds[kind].title}</h2>
            <p className="mt-1 text-sm text-muted">{kinds[kind].blurb}</p>
            {groups.map(([group, pages]) => (
              <div key={group} className="mt-6">
                {kind === "feature" && <h3 className="mb-4 text-sm font-semibold tracking-wide text-muted uppercase">{group}</h3>}
                <div className="masonry masonry-3">
                  {pages.map((p) => (
                    <Link key={p.slug} href={`/docs/${p.slug}/`} className="card group block overflow-hidden transition-colors hover:border-ember/40">
                      {p.hero && (
                        // eslint-disable-next-line @next/next/no-img-element -- static export
                        <img src={asset(`/shots/${p.hero.file}`)} alt="" loading="lazy" className="block aspect-[16/9] w-full border-b border-hairline object-cover object-top" />
                      )}
                      <div className="p-4">
                        <div className="flex items-center gap-3">
                          <span className={`flex size-9 items-center justify-center rounded-xl bg-sunken ring-1 ring-edge ${p.tone}`}>
                            <AppIcon name={p.icon} className="size-[18px]" />
                          </span>
                          <span>
                            <span className="block font-semibold group-hover:text-ember">{p.title}</span>
                            <span className="block text-xs text-muted">{p.subtitle}</span>
                          </span>
                        </div>
                        <p className="mt-3 text-sm leading-relaxed text-muted">{p.intro.replace(/\*\*|`|\[|\]\([^)]*\)/g, "")}</p>
                        <p className="mt-3 text-xs text-subtle">{p.blocks.length} {p.blocks.length === 1 ? "section" : "sections"}</p>
                      </div>
                    </Link>
                  ))}
                </div>
              </div>
            ))}
          </section>
        ))}
      </main>
    </div>
  );
}
