import { AppIcon } from "@/components/ui/AppIcon";
import { Rich } from "@/components/ui/Rich";
import type { Block } from "@/lib/types";
import { Controls } from "./Controls";
import { Shot } from "./Shot";

// One section of a docs page: heading, text, screenshot, the element list
// and a tip, in that order.
export function BlockView({ block }: { block: Block }) {
  return (
    <section id={block.id} className="scroll-mt-20 border-t border-hairline px-5 py-8 sm:px-8">
      <h2 className="text-xl font-bold tracking-tight">
        <a href={`#${block.id}`} className="hover:text-ember">
          {block.title}
        </a>
      </h2>
      <div className="prose-doc">
        {block.body?.map((p) => (
          <p key={p}>
            <Rich text={p} />
          </p>
        ))}
      </div>
      {block.shot && <Shot shot={block.shot} />}
      {block.controls && <Controls controls={block.controls} />}
      {block.tip && (
        <p className="mt-5 flex gap-2.5 rounded-xl border border-amber/30 bg-amber/5 px-4 py-3 text-sm text-muted">
          <AppIcon name="sparkles" className="mt-0.5 size-4 text-amber" />
          <span>
            <Rich text={block.tip} />
          </span>
        </p>
      )}
    </section>
  );
}
