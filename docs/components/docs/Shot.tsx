import { asset } from "@/lib/asset";
import type { Shot as ShotData } from "@/lib/types";

// A capture of the desktop app in a window frame. Click for full size.
export function Shot({ shot, priority = false }: { shot: ShotData; priority?: boolean }) {
  const src = asset(`/shots/${shot.file}`);
  return (
    <figure className="mt-5">
      <a href={src} target="_blank" rel="noreferrer" className="group block overflow-hidden rounded-2xl border border-edge bg-sunken shadow-xl shadow-black/30">
        <div className="flex h-7 items-center gap-1.5 border-b border-hairline px-3">
          <span className="size-2.5 rounded-full bg-rose/70" />
          <span className="size-2.5 rounded-full bg-amber/70" />
          <span className="size-2.5 rounded-full bg-live/70" />
        </div>
        {/* eslint-disable-next-line @next/next/no-img-element -- static export, already sized */}
        <img src={src} alt={shot.alt} loading={priority ? "eager" : "lazy"} className="block w-full transition-transform duration-500 group-hover:scale-[1.01]" />
      </a>
      {shot.caption && <figcaption className="mt-2.5 text-center text-xs text-subtle">{shot.caption}</figcaption>}
    </figure>
  );
}
