import { kinds, sections } from "@/lib/docs";
import { absolute, clip } from "@/lib/seo";
import { site } from "@/lib/site";

export const dynamic = "force-static";

// /llms.txt: the site in plain text for AI assistants and answer engines,
// after the llmstxt.org format: a title, a summary, then links by section.
export function GET() {
  const lines = [`# ${site.name}`, "", `> ${site.description}`, "", `- [Download](${absolute("/download/")}): installers for Windows, macOS and Linux`, `- [Source code](${site.repo})`, ""];
  for (const { kind, groups } of sections()) {
    lines.push(`## ${kinds[kind].title}`, "");
    for (const [, docs] of groups) {
      for (const doc of docs) lines.push(`- [${doc.title}](${absolute(`/docs/${doc.slug}/`)}): ${clip(doc.intro, 200)}`);
    }
    lines.push("");
  }
  return new Response(lines.join("\n"), { headers: { "Content-Type": "text/plain; charset=utf-8" } });
}
