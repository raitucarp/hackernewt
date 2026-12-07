import type { ReactNode } from "react";

// A page section with a small eyebrow, a heading and an intro line.
export function Section({ id, eyebrow, title, intro, children }: { id?: string; eyebrow: string; title: ReactNode; intro?: string; children: ReactNode }) {
  return (
    <section id={id} className="section-rule mx-auto max-w-6xl scroll-mt-20 px-5 py-20">
      <p className="eyebrow text-xs font-bold tracking-[0.2em] text-ember uppercase">{eyebrow}</p>
      <h2 className="mt-4 max-w-2xl text-3xl font-bold tracking-tight text-balance sm:text-4xl">{title}</h2>
      {intro && <p className="mt-4 max-w-2xl text-muted">{intro}</p>}
      <div className="mt-12">{children}</div>
    </section>
  );
}
