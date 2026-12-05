import { features } from "@/lib/features";
import { Icon } from "./Icon";
import { Section } from "./Section";

export function Features() {
  return (
    <Section
      id="features"
      eyebrow="Features"
      title="Everything Hacker News is, minus the friction."
      intro="Built for people who read HN every day: it stays live and calm, and it never loses your place."
    >
      <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
        {features.map((f) => (
          <article key={f.title} className="rounded-2xl border border-hairline bg-surface/60 p-6 transition-colors hover:border-edge hover:bg-surface">
            <div className={`flex size-10 items-center justify-center rounded-xl bg-sunken ring-1 ring-edge ${f.tone}`}>
              <Icon name={f.icon} />
            </div>
            <h3 className="mt-5 font-semibold">{f.title}</h3>
            <p className="mt-2 text-sm leading-relaxed text-muted">{f.body}</p>
          </article>
        ))}
      </div>
    </Section>
  );
}
