import { AppIcon } from "@/components/ui/AppIcon";
import { Rich } from "@/components/ui/Rich";
import type { Control } from "@/lib/types";

// "What each element does": one row per button, field or gesture, with the
// app's icon, how it's used (as a small key cap) and the result.
export function Controls({ controls }: { controls: Control[] }) {
  return (
    <ul className="card mt-5 divide-y divide-hairline overflow-hidden">
      {controls.map((c) => (
        <li key={`${c.name}-${c.how ?? ""}`} className="flex gap-3.5 px-4 py-3">
          <span className="mt-0.5 flex size-7 shrink-0 items-center justify-center rounded-lg bg-sunken text-ember ring-1 ring-edge">
            {c.icon ? <AppIcon name={c.icon} className="size-3.5" /> : <span className="size-1.5 rounded-full bg-ember" />}
          </span>
          <div className="min-w-0 flex-1">
            <div className="flex flex-wrap items-center gap-x-2 gap-y-1">
              <span className="text-sm font-semibold text-fg">{c.name}</span>
              {c.how && <kbd className="rounded-md border border-b-2 border-edge bg-surface px-1.5 font-mono text-[10.5px] font-semibold text-muted">{c.how}</kbd>}
            </div>
            <p className="prose-doc mt-0.5 text-sm leading-relaxed text-muted">
              <Rich text={c.does} />
            </p>
          </div>
        </li>
      ))}
    </ul>
  );
}
