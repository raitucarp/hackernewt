import Image from "next/image";
import Link from "next/link";

import logo from "@/public/logo.svg";
import { findEntries } from "@/lib/docs";
import { site } from "@/lib/site";
import { AppIcon } from "./AppIcon";
import { QuickFind } from "./QuickFind";
import { ThemeToggle } from "./ThemeToggle";

// The app's title bar: logo on the left, the search pill in the middle,
// round icon buttons on the right.
export function TitleBar() {
  return (
    <header className="sticky top-0 z-30 border-b border-hairline/80 bg-ink/80 backdrop-blur-md">
      <div className="mx-auto flex h-14 max-w-[1440px] items-center gap-4 px-4">
        <Link href="/" className="flex shrink-0 items-center gap-2.5 font-bold">
          <Image src={logo} alt="" width={28} height={28} priority />
          <span className="text-lg">HackerNewt</span>
        </Link>
        <nav className="ml-4 hidden items-center gap-1 text-sm lg:flex">
          <Link href="/#features" className="rounded-full px-3 py-1.5 text-muted transition-colors hover:bg-surface-hover hover:text-fg">
            Features
          </Link>
          <Link href="/docs/" className="rounded-full px-3 py-1.5 text-muted transition-colors hover:bg-surface-hover hover:text-fg">
            Docs
          </Link>
          <Link href="/download/" className="rounded-full px-3 py-1.5 text-muted transition-colors hover:bg-surface-hover hover:text-fg">
            Download
          </Link>
        </nav>
        <div className="flex flex-1 justify-center">
          <QuickFind entries={findEntries()} />
        </div>
        <div className="flex shrink-0 items-center gap-1">
          <a href={site.repo} title="Source on GitHub" aria-label="Source on GitHub" className="flex size-9 items-center justify-center rounded-full text-muted hover:bg-surface-hover hover:text-fg">
            <AppIcon name="code" className="size-[18px]" />
          </a>
          <ThemeToggle />
          <a
            href={site.kofi}
            className="ml-1 hidden items-center gap-1.5 rounded-full border border-edge bg-surface px-3.5 py-1.5 text-xs font-semibold text-fg transition-colors hover:border-rose/60 sm:flex"
          >
            <AppIcon name="heart" className="size-3.5 text-rose" />
            Support
          </a>
        </div>
      </div>
    </header>
  );
}
