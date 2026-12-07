import Link from "next/link";

import { site } from "@/lib/site";

export function Footer() {
  return (
    <footer className="border-t border-hairline">
      <div className="mx-auto flex max-w-6xl flex-wrap items-center gap-x-6 gap-y-2 px-5 py-8 text-sm text-subtle">
        <p>
          Made by{" "}
          <a href={site.github} className="font-semibold text-muted hover:text-fg">
            {site.author}
          </a>
        </p>
        <Link href="/docs/" className="hover:text-fg">
          Docs
        </Link>
        <a href={site.website} className="hover:text-fg">
          Website
        </a>
        <a href={site.repo} className="hover:text-fg">
          GitHub
        </a>
        <a href={site.kofi} className="hover:text-fg">
          Ko-fi
        </a>
        <p className="w-full sm:ml-auto sm:w-auto">MIT licensed · Not affiliated with Y Combinator.</p>
      </div>
    </footer>
  );
}
