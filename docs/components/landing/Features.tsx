import Image from "next/image";
import Link from "next/link";

import logo from "@/public/logo.svg";
import { AppIcon } from "@/components/ui/AppIcon";
import { asset } from "@/lib/asset";
import { features } from "@/lib/features";
import { Section } from "./Section";

// Each feature drawn as one of the app's post cards (avatar, name, handle,
// title, body, action bar), in a masonry like the app's.
export function Features() {
  return (
    <Section
      id="features"
      eyebrow="Features"
      title="Everything Hacker News is, minus the friction."
      intro="Built for people who read HN every day: it stays live and calm, and it never loses your place. Every card links to the docs for that feature."
    >
      <div className="masonry masonry-3">
        {features.map((f) => (
          <Link key={f.title} href={`/docs/${f.doc}/`} className="card group block overflow-hidden transition-colors hover:border-ember/40">
            <article className="flex gap-3 p-4">
              <Image src={logo} alt="" width={36} height={36} className="size-9 shrink-0 rounded-full" />
              <div className="min-w-0 flex-1">
                <p className="flex items-center gap-1.5 text-sm">
                  <span className="font-bold">HackerNewt</span>
                  <span className="truncate text-subtle">@{f.doc}</span>
                  <span className={`ml-auto ${f.tone}`}>
                    <AppIcon name={f.icon} className="size-4" />
                  </span>
                </p>
                <h3 className="mt-1 font-semibold group-hover:text-ember">{f.title}</h3>
                <p className="mt-1.5 text-sm leading-relaxed text-muted">{f.body}</p>
                {f.shot && (
                  // eslint-disable-next-line @next/next/no-img-element -- static export
                  <img src={asset(`/shots/${f.shot}`)} alt="" loading="lazy" className="mt-3 block aspect-[16/10] w-full rounded-xl border border-edge object-cover object-top" />
                )}
                <p className="mt-3 flex items-center gap-5 text-xs text-subtle">
                  <span className="flex items-center gap-1.5">
                    <AppIcon name="comment" className="size-3.5" />
                    Docs
                  </span>
                  <span className="flex items-center gap-1.5">
                    <AppIcon name="bookmark" className="size-3.5" />
                    {f.doc}
                  </span>
                  <span className="ml-auto flex items-center gap-1 font-semibold text-ember">
                    Read more
                    <AppIcon name="external" className="size-3" />
                  </span>
                </p>
              </div>
            </article>
          </Link>
        ))}
      </div>
    </Section>
  );
}
