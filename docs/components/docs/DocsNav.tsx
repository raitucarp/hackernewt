import Link from "next/link";

import { AppIcon } from "@/components/ui/AppIcon";
import { groups } from "@/lib/docs";

// The left panel, drawn like the app's Discover list: an icon tile, a title
// and a one-line subtitle per page; the open page is tinted ember.
export function DocsNav({ active }: { active?: string }) {
  return (
    <nav className="panel p-2" aria-label="Documentation">
      <Link href="/docs/" className="flex items-center gap-2 px-3 pt-2.5 pb-2 text-xs font-semibold tracking-wide text-muted uppercase hover:text-fg">
        <AppIcon name="info" className="size-3.5 text-ember" />
        Documentation
      </Link>
      {groups().map(([group, pages]) => (
        <div key={group} className="mt-2">
          <p className="px-3 pt-2 pb-1 text-[11px] font-semibold tracking-wider text-subtle uppercase">{group}</p>
          {pages.map((page) => {
            const on = page.slug === active;
            return (
              <Link
                key={page.slug}
                href={`/docs/${page.slug}/`}
                aria-current={on ? "page" : undefined}
                className={`flex items-center gap-3 rounded-xl px-2.5 py-2 transition-colors ${on ? "bg-ember/10 ring-1 ring-ember/25" : "hover:bg-surface-hover"}`}
              >
                <span className={`flex size-8 shrink-0 items-center justify-center rounded-lg ${on ? "bg-accent text-white" : `bg-sunken ring-1 ring-edge ${page.tone}`}`}>
                  <AppIcon name={page.icon} className="size-4" />
                </span>
                <span className="min-w-0">
                  <span className="block truncate text-sm font-semibold text-fg">{page.title}</span>
                  <span className="block truncate text-xs text-muted">{page.subtitle}</span>
                </span>
              </Link>
            );
          })}
        </div>
      ))}
    </nav>
  );
}
