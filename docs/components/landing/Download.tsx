import Link from "next/link";

import { build, latest, platforms, type Platform } from "@/lib/downloads";
import { site } from "@/lib/site";
import { AppIcon } from "@/components/ui/AppIcon";
import { Section } from "./Section";

function Card({ platform }: { platform: Platform }) {
  return (
    <div className="flex flex-col rounded-2xl border border-edge bg-surface p-7">
      <h3 className="text-lg font-semibold">{platform.name}</h3>
      <p className="mt-2 text-sm text-muted">{platform.about}</p>
      <div className="mt-auto pt-6">
        <a
          href={latest(platform.primary.file)}
          className="bg-accent flex w-fit items-center gap-2 rounded-full px-5 py-2.5 text-sm font-semibold text-white transition-opacity hover:opacity-90"
        >
          <AppIcon name="download" className="size-4" />
          {platform.primary.label}
        </a>
        <p className="mt-3 flex flex-wrap gap-x-3 gap-y-1 text-xs">
          {platform.more.map((m) => (
            <a key={m.file} href={latest(m.file)} className="text-muted underline-offset-4 hover:text-fg hover:underline">
              {m.label}
            </a>
          ))}
        </p>
        <p className="mt-2 text-xs text-subtle">{platform.needs}</p>
      </div>
    </div>
  );
}

export function Download() {
  return (
    <Section id="download" eyebrow="Download" title="Get HackerNewt.">
      <p className="-mt-6 mb-8 text-sm text-muted">
        First time? The{" "}
        <Link href="/download/" className="text-fg underline underline-offset-4">
          install guide
        </Link>{" "}
        covers the first-launch warnings, checking a download, updates and uninstalling.
      </p>
      <div className="grid gap-4 lg:grid-cols-3">
        {platforms.map((p) => (
          <Card key={p.name} platform={p} />
        ))}
      </div>
      <div className="mt-4 grid gap-4 lg:grid-cols-[1fr_1.4fr]">
        <div className="rounded-2xl border border-hairline bg-surface/60 p-7 text-sm text-muted">
          <h3 className="text-base font-semibold text-fg">Every release</h3>
          <p className="mt-2">
            Release notes, older versions and <code className="font-mono text-[13px]">SHA256SUMS.txt</code> are on{" "}
            <a href={site.releases} className="text-fg underline underline-offset-4">
              GitHub Releases
            </a>
            . Each file carries a build-provenance attestation you can check with{" "}
            <code className="font-mono text-[13px]">gh attestation verify</code>.
          </p>
        </div>
        <div className="rounded-2xl border border-hairline bg-surface/60 p-7">
          <h3 className="text-base font-semibold">Build from source</h3>
          <p className="mt-2 text-sm text-muted">With the Rust toolchain from rustup:</p>
          <pre className="mt-4 overflow-x-auto rounded-xl border border-hairline bg-sunken p-4 font-mono text-[13px] leading-relaxed text-fg">
            {build.map((line) => (
              <div key={line}>
                <span className="text-subtle select-none">$ </span>
                {line}
              </div>
            ))}
          </pre>
        </div>
      </div>
    </Section>
  );
}
