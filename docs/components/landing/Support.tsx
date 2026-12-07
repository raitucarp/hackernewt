import { site } from "@/lib/site";
import { AppIcon } from "@/components/ui/AppIcon";

export function Support() {
  return (
    <section className="mx-auto max-w-6xl px-5 py-20">
      <div className="reveal glow-frame rounded-3xl">
      <div className="relative overflow-hidden rounded-3xl bg-surface p-10 text-center sm:p-14">
        <div className="bg-accent absolute -top-24 left-1/2 size-72 -translate-x-1/2 rounded-full opacity-20 blur-3xl" />
        <div className="relative">
          <AppIcon name="heart" className="mx-auto size-10 text-rose" />
          <h2 className="mt-5 text-3xl font-bold tracking-tight text-balance">Free, independent, made by one person.</h2>
          <p className="mx-auto mt-4 max-w-xl text-muted">
            HackerNewt is built by{" "}
            <a href={site.github} className="font-semibold text-fg hover:text-ember">
              {site.author}
            </a>
            . If it saves you time every day, a coffee on Ko-fi keeps it improving.
          </p>
          <div className="mt-8 flex flex-wrap items-center justify-center gap-3">
            <a
              href={site.kofi}
              className="bg-accent flex items-center gap-2 rounded-full px-6 py-3 font-semibold text-white shadow-[0_10px_40px_-10px_rgb(244_63_110/0.7)] transition-opacity hover:opacity-90"
            >
              <AppIcon name="heart" className="size-5" />
              Support on Ko-fi
            </a>
            <a href={site.website} className="rounded-full border border-edge px-6 py-3 font-semibold transition-colors hover:bg-surface-hover">
              raitucarp.name
            </a>
          </div>
        </div>
      </div>
      </div>
    </section>
  );
}
