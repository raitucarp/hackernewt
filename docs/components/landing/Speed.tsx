import { Section } from "./Section";

const facts = [
  { stat: "Rust + GPUI", label: "Native and GPU-rendered", body: "No browser engine inside. The interface is drawn on the GPU, like a code editor." },
  { stat: "80 ms", label: "Batched updates", body: "Live changes are grouped, and each view redraws only when something it shows actually changes." },
  { stat: "On-screen only", label: "Virtualized lists", body: "Feeds, threads with hundreds of replies, and live activity lay out only the rows you can see." },
  { stat: "Cache-first", label: "Instant start, works offline", body: "Stories, comments, avatars and previews are cached locally, so the last view appears at once." },
];

export function Speed() {
  return (
    <Section eyebrow="Under the hood" title="Fast on purpose." intro="HackerNewt is built so a busy stream of updates never makes reading feel slow.">
      <div className="grid gap-px overflow-hidden rounded-2xl border border-hairline bg-hairline sm:grid-cols-2 lg:grid-cols-4">
        {facts.map((f) => (
          <div key={f.label} className="glow-tile bg-ink-top p-6">
            <p className="text-gradient text-2xl font-extrabold">{f.stat}</p>
            <p className="mt-3 text-sm font-semibold">{f.label}</p>
            <p className="mt-1.5 text-sm leading-relaxed text-muted">{f.body}</p>
          </div>
        ))}
      </div>
    </Section>
  );
}
