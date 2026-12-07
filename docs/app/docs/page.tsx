import type { Metadata } from "next";
import Link from "next/link";

import { DocsNav } from "@/components/docs/DocsNav";
import { AppIcon } from "@/components/ui/AppIcon";
import { asset } from "@/lib/asset";
import { groups } from "@/lib/docs";

export const metadata: Metadata = {
  title: "Documentation",
  description: "Every feature of HackerNewt, and what each button, menu and setting does.",
  alternates: { canonical: "/docs/" },
};

// Every docs page as a card in a masonry, grouped like the app's panels.
export default function DocsHome() {
  return (
    <div className="mx-auto grid max-w-[1440px] gap-3 px-3 py-3 lg:grid-cols-[290px_minmax(0,1fr)]">
      <aside className="hidden lg:block">
        <div className="sticky top-[68px] max-h-[calc(100vh-80px)] overflow-y-auto">
          <DocsNav />
        </div>
      </aside>
      <main className="panel min-w-0 p-5 sm:p-8">
        <p className="text-xs font-bold tracking-[0.2em] text-ember uppercase">Documentation</p>
        <h1 className="mt-3 text-3xl font-extrabold tracking-tight sm:text-4xl">Everything HackerNewt does, and every button that does it.</h1>
        <p className="mt-3 max-w-2xl text-muted">
          Each page shows the feature in the real app, then goes through what you can click, hover, right-click or type there. Press{" "}
          <kbd className="rounded-md border border-edge px-1.5 font-mono text-xs">Ctrl K</kbd> to search them all.
        </p>
        {groups().map(([group, pages]) => (
          <section key={group} className="mt-10">
            <h2 className="mb-4 text-sm font-semibold tracking-wide text-muted uppercase">{group}</h2>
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
                    <p className="mt-3 text-sm leading-relaxed text-muted">{p.intro.replace(/\*\*|`/g, "")}</p>
                    <p className="mt-3 text-xs text-subtle">{p.blocks.length} sections</p>
                  </div>
                </Link>
              ))}
            </div>
          </section>
        ))}
      </main>
    </div>
  );
}
