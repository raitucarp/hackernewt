import Link from "next/link";

import { AppIcon } from "@/components/ui/AppIcon";
import { asset } from "@/lib/asset";
import { site } from "@/lib/site";

// The opening: what it is, the two main buttons, and the app itself in a
// window frame.
export function Hero() {
  return (
    <section id="top" className="mx-auto max-w-6xl px-5 pt-16 pb-14 text-center sm:pt-24">
      <p className="mx-auto inline-flex items-center gap-2 rounded-full border border-edge bg-surface/70 px-3.5 py-1 text-xs text-muted">
        <span className="live-dot size-2 rounded-full bg-live" />
        Streaming live from the official Hacker News API
      </p>
      <h1 className="mx-auto mt-6 max-w-3xl text-5xl font-extrabold tracking-tight text-balance sm:text-7xl">
        Hacker News, <span className="text-gradient">live</span>, on your desktop.
      </h1>
      <p className="mx-auto mt-6 max-w-2xl text-lg text-balance text-muted">{site.description}</p>
      <div className="mt-9 flex flex-wrap items-center justify-center gap-3">
        <a
          href="#download"
          className="bg-accent flex items-center gap-2 rounded-full px-6 py-3 font-semibold text-white shadow-[0_10px_40px_-10px_rgb(247_107_42/0.7)] transition-opacity hover:opacity-90"
        >
          <AppIcon name="download" className="size-5" />
          Download
        </a>
        <Link href="/docs/" className="flex items-center gap-2 rounded-full border border-edge bg-surface px-6 py-3 font-semibold transition-colors hover:bg-surface-hover">
          <AppIcon name="info" className="size-5 text-muted" />
          Read the docs
        </Link>
      </div>
      <p className="mt-4 text-xs text-subtle">Free and open source · MIT · Windows, macOS and Linux</p>
      <div className="relative mx-auto mt-14 max-w-6xl">
        <div className="bg-accent absolute -inset-6 -z-10 rounded-[2.5rem] opacity-20 blur-3xl" />
        <div className="overflow-hidden rounded-2xl border border-edge bg-sunken shadow-2xl shadow-black/50">
          <div className="flex h-8 items-center gap-1.5 border-b border-hairline px-3.5">
            <span className="size-2.5 rounded-full bg-rose/70" />
            <span className="size-2.5 rounded-full bg-amber/70" />
            <span className="size-2.5 rounded-full bg-live/70" />
            <span className="mx-auto text-xs text-subtle">HackerNewt</span>
          </div>
          {/* eslint-disable-next-line @next/next/no-img-element -- static export */}
          <img
            src={asset("/shots/feed.webp")}
            alt="HackerNewt: Top Stories with conversation cards in a masonry, the job board on the left and live activity on the right"
            className="block w-full"
          />
        </div>
      </div>
    </section>
  );
}
