"use client";

import Link from "next/link";
import { useRouter } from "next/navigation";
import { useEffect, useMemo, useRef, useState } from "react";

import { AppIcon, type AppIconName } from "./AppIcon";

export type FindEntry = { title: string; page: string; href: string; icon: AppIconName; text: string };

// The title bar's search pill, like the app's: Ctrl+K (or /) opens it, typing
// filters every docs page and section, arrows and Enter pick one.
export function QuickFind({ entries }: { entries: FindEntry[] }) {
  const [open, setOpen] = useState(false);
  const [query, setQuery] = useState("");
  const [at, setAt] = useState(0);
  const input = useRef<HTMLInputElement>(null);
  const router = useRouter();

  const hits = useMemo(() => {
    const words = query.toLowerCase().split(/\s+/).filter(Boolean);
    const found = entries.filter((e) => words.every((w) => `${e.title} ${e.page} ${e.text}`.toLowerCase().includes(w)));
    // Title matches first, then where the page or summary says it, then the body.
    const rank = (e: FindEntry) => {
      const title = e.title.toLowerCase();
      const page = e.page.toLowerCase();
      return words.every((w) => title.includes(w)) ? 0 : words.every((w) => `${title} ${page}`.includes(w)) ? 1 : 2;
    };
    return found.map((e, i) => [rank(e), i, e] as const).sort((a, b) => a[0] - b[0] || a[1] - b[1]).map(([, , e]) => e).slice(0, 12);
  }, [entries, query]);

  useEffect(() => {
    function onKey(event: KeyboardEvent) {
      const typing = event.target instanceof HTMLElement && /INPUT|TEXTAREA/.test(event.target.tagName);
      if ((event.key === "k" && (event.ctrlKey || event.metaKey)) || (event.key === "/" && !typing)) {
        event.preventDefault();
        setOpen(true);
      }
    }
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);

  useEffect(() => {
    if (open) input.current?.focus();
  }, [open]);

  function close() {
    setOpen(false);
    setQuery("");
    setAt(0);
  }

  function onInputKey(event: React.KeyboardEvent) {
    if (event.key === "Escape") close();
    if (event.key === "ArrowDown") setAt((i) => Math.min(i + 1, hits.length - 1));
    if (event.key === "ArrowUp") setAt((i) => Math.max(i - 1, 0));
    if (event.key === "Enter" && hits[at]) {
      router.push(hits[at].href);
      close();
    }
  }

  return (
    <>
      <button
        type="button"
        onClick={() => setOpen(true)}
        className="flex h-9 w-full max-w-md items-center gap-2.5 rounded-full border border-edge bg-surface px-3.5 text-sm text-subtle transition-colors hover:border-ember/50"
      >
        <AppIcon name="search" className="size-[15px] text-ember" />
        <span className="truncate">Search the docs…</span>
        <kbd className="ml-auto hidden rounded-md border border-edge px-1.5 font-mono text-[11px] text-muted sm:block">Ctrl K</kbd>
      </button>
      {open && (
        <div className="fixed inset-0 z-50 flex items-start justify-center bg-black/40 px-4 pt-24 backdrop-blur-sm" onMouseDown={close}>
          <div className="w-full max-w-xl overflow-hidden rounded-2xl border border-edge bg-surface shadow-2xl" onMouseDown={(e) => e.stopPropagation()}>
            <div className="flex items-center gap-2.5 border-b border-hairline px-4">
              <AppIcon name="search" className="size-4 text-ember" />
              <input
                ref={input}
                value={query}
                onChange={(e) => {
                  setQuery(e.target.value);
                  setAt(0);
                }}
                onKeyDown={onInputKey}
                placeholder="Search features, buttons, settings…"
                className="h-12 w-full bg-transparent text-sm text-fg outline-none placeholder:text-subtle"
              />
              <kbd className="rounded-md border border-edge px-1.5 font-mono text-[11px] text-muted">Esc</kbd>
            </div>
            <ul className="max-h-96 overflow-y-auto p-2">
              {hits.length === 0 && <li className="px-3 py-6 text-center text-sm text-muted">Nothing matches “{query}”.</li>}
              {hits.map((hit, i) => (
                <li key={hit.href}>
                  <Link
                    href={hit.href}
                    onClick={close}
                    onMouseEnter={() => setAt(i)}
                    className={`flex items-center gap-3 rounded-xl px-3 py-2.5 ${i === at ? "bg-surface-hover" : ""}`}
                  >
                    <span className="flex size-8 items-center justify-center rounded-lg bg-sunken text-ember ring-1 ring-edge">
                      <AppIcon name={hit.icon} className="size-4" />
                    </span>
                    <span className="min-w-0">
                      <span className="block truncate text-sm font-semibold text-fg">{hit.title}</span>
                      <span className="block truncate text-xs text-muted">{hit.page}</span>
                    </span>
                  </Link>
                </li>
              ))}
            </ul>
          </div>
        </div>
      )}
    </>
  );
}
