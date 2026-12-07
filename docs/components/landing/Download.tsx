import { site } from "@/lib/site";
import { AppIcon } from "@/components/ui/AppIcon";
import { Section } from "./Section";

type Platform = {
  name: string;
  about: string;
  primary: { label: string; asset: string };
  more: { label: string; asset: string }[];
  needs: string;
};

// Asset names match .github/workflows/release.yml.
const platforms: Platform[] = [
  {
    name: "Windows",
    about: "One installer, no administrator rights. Adds Start menu and desktop shortcuts; your cache and themes are kept if you uninstall.",
    primary: { label: "Download the installer", asset: "HackerNewt-windows-x64-setup.exe" },
    more: [{ label: "Portable .zip", asset: "HackerNewt-windows-x64.zip" }],
    needs: "Windows 10 and 11, 64-bit.",
  },
  {
    name: "macOS",
    about: "One universal app for Apple silicon and Intel Macs. Open the disk image and drag HackerNewt to Applications.",
    primary: { label: "Download the disk image", asset: "HackerNewt-macos-universal.dmg" },
    more: [{ label: "Zipped .app", asset: "HackerNewt-macos-universal.zip" }],
    needs: "macOS 11 Big Sur or later.",
  },
  {
    name: "Linux",
    about: "A .deb for Debian and Ubuntu, or a tarball for anything else: unpack it and run ./install.sh to add it to your app menu.",
    primary: { label: "Download the .deb", asset: "HackerNewt-linux-x86_64.deb" },
    more: [
      { label: "x86_64 .tar.gz", asset: "HackerNewt-linux-x86_64.tar.gz" },
      { label: "ARM64 .deb", asset: "HackerNewt-linux-aarch64.deb" },
      { label: "ARM64 .tar.gz", asset: "HackerNewt-linux-aarch64.tar.gz" },
    ],
    needs: "X11 or Wayland with Vulkan; glibc 2.35 or newer.",
  },
];

const build = [`git clone ${site.repo}`, "cd hackernewt", "cargo run --release -p hackernewt"];

function Card({ platform }: { platform: Platform }) {
  return (
    <div className="flex flex-col rounded-2xl border border-edge bg-surface p-7">
      <h3 className="text-lg font-semibold">{platform.name}</h3>
      <p className="mt-2 text-sm text-muted">{platform.about}</p>
      <div className="mt-auto pt-6">
        <a
          href={`${site.latest}/${platform.primary.asset}`}
          className="bg-accent flex w-fit items-center gap-2 rounded-full px-5 py-2.5 text-sm font-semibold text-white transition-opacity hover:opacity-90"
        >
          <AppIcon name="download" className="size-4" />
          {platform.primary.label}
        </a>
        <p className="mt-3 flex flex-wrap gap-x-3 gap-y-1 text-xs">
          {platform.more.map((m) => (
            <a key={m.asset} href={`${site.latest}/${m.asset}`} className="text-muted underline-offset-4 hover:text-fg hover:underline">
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
