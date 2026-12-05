import Image from "next/image";

import logo from "@/public/logo.svg";
import { site } from "@/lib/site";
import { Icon } from "./Icon";

const links = [
  ["Features", "#features"],
  ["Shortcuts", "#shortcuts"],
  ["Download", "#download"],
] as const;

export function Nav() {
  return (
    <header className="sticky top-0 z-20 border-b border-hairline/80 bg-ink/75 backdrop-blur-md">
      <nav className="mx-auto flex h-16 max-w-6xl items-center gap-6 px-5">
        <a href="#top" className="flex items-center gap-2.5 font-bold">
          <Image src={logo} alt="" width={30} height={30} priority />
          <span className="text-gradient text-lg">HackerNewt</span>
        </a>
        <div className="ml-auto hidden items-center gap-6 text-sm text-muted sm:flex">
          {links.map(([label, href]) => (
            <a key={href} href={href} className="transition-colors hover:text-fg">
              {label}
            </a>
          ))}
          <a href={site.repo} className="transition-colors hover:text-fg">
            GitHub
          </a>
        </div>
        <a
          href={site.kofi}
          className="ml-auto flex items-center gap-1.5 rounded-full border border-edge bg-surface px-3.5 py-1.5 text-xs font-semibold text-fg transition-colors hover:border-rose/60 sm:ml-0"
        >
          <Icon name="heart" className="size-3.5 text-rose" />
          Support
        </a>
      </nav>
    </header>
  );
}
