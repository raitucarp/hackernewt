import Image from "next/image";

import shot from "@/public/screenshot.png";
import { site } from "@/lib/site";
import { Icon } from "./Icon";

export function Hero() {
  return (
    <section id="top" className="mx-auto max-w-6xl px-5 pt-20 pb-16 text-center sm:pt-28">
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
          <Icon name="download" className="size-5" />
          Download
        </a>
        <a
          href={site.repo}
          className="flex items-center gap-2 rounded-full border border-edge bg-surface px-6 py-3 font-semibold transition-colors hover:bg-surface-hover"
        >
          <Icon name="code" className="size-5 text-muted" />
          View source
        </a>
      </div>
      <p className="mt-4 text-xs text-subtle">Free and open source · MIT · Windows, macOS and Linux</p>
      <div className="relative mx-auto mt-16 max-w-5xl">
        <div className="bg-accent absolute -inset-6 -z-10 rounded-[2.5rem] opacity-20 blur-3xl" />
        <Image
          src={shot}
          alt="HackerNewt showing Top Stories with comment chains, the job board and live activity"
          className="rounded-2xl border border-edge shadow-2xl shadow-black/60"
          placeholder="empty"
          priority
        />
      </div>
    </section>
  );
}
