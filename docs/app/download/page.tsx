import type { Metadata } from "next";
import Link from "next/link";
import type { ReactNode } from "react";

import { AppIcon, type AppIconName } from "@/components/ui/AppIcon";
import { Rich } from "@/components/ui/Rich";
import { checksums, latest, platforms, type Platform } from "@/lib/downloads";
import { pageMeta } from "@/lib/seo";
import { site } from "@/lib/site";

export const metadata: Metadata = pageMeta({
  title: "Download for Windows, macOS and Linux",
  description: "Download HackerNewt for Windows, macOS and Linux, install it, check the file, keep it up to date, and remove it again.",
  path: "/download/",
  keywords: ["HackerNewt download", "Hacker News app Windows", "Hacker News app macOS", "Hacker News app Linux", ...site.keywords],
});

type Part = { id: string; title: string; icon: AppIconName };

const parts: Part[] = [
  { id: "windows", title: "Windows", icon: "download" },
  { id: "macos", title: "macOS", icon: "download" },
  { id: "linux", title: "Linux", icon: "download" },
  { id: "verify", title: "Check the download", icon: "shield" },
  { id: "updates", title: "Updating", icon: "refresh" },
  { id: "data", title: "Where your data lives", icon: "folder" },
  { id: "uninstall", title: "Uninstalling", icon: "minus" },
  { id: "source", title: "Build from source", icon: "code" },
  { id: "requirements", title: "System requirements", icon: "info" },
];

// One command per line, with a "$ " or "> " that copying leaves out.
function Commands({ lines, prompt = "$" }: { lines: string[]; prompt?: string }) {
  return (
    <pre className="mt-3 overflow-x-auto rounded-xl border border-hairline bg-sunken p-4 font-mono text-[13px] leading-relaxed text-fg">
      {lines.map((line) => (
        <div key={line}>
          <span className="text-subtle select-none">{prompt} </span>
          {line}
        </div>
      ))}
    </pre>
  );
}

function Steps({ steps }: { steps: string[] }) {
  return (
    <ol className="mt-3 space-y-2">
      {steps.map((step, i) => (
        <li key={step} className="flex gap-3">
          <span className="mt-0.5 flex size-6 shrink-0 items-center justify-center rounded-full bg-sunken text-xs font-semibold text-fg ring-1 ring-edge">{i + 1}</span>
          <span className="prose-doc">
            <Rich text={step} />
          </span>
        </li>
      ))}
    </ol>
  );
}

function P({ text }: { text: string }) {
  return (
    <p className="prose-doc mt-3 leading-relaxed text-muted">
      <Rich text={text} />
    </p>
  );
}

function Note({ title, children }: { title: string; children: ReactNode }) {
  return (
    <div className="mt-4 rounded-xl border border-amber-500/30 bg-amber-500/5 p-4 text-sm">
      <p className="flex items-center gap-2 font-semibold">
        <AppIcon name="shield" className="size-4 text-amber-500" />
        {title}
      </p>
      <div className="text-muted">{children}</div>
    </div>
  );
}

function H3({ children }: { children: ReactNode }) {
  return <h3 className="mt-6 font-semibold">{children}</h3>;
}

// A titled section of the page, like a docs block.
function Part({ part, children }: { part: Part; children: ReactNode }) {
  return (
    <section id={part.id} className="scroll-mt-20 border-t border-hairline px-5 py-8 sm:px-8">
      <h2 className="flex items-center gap-3 text-2xl font-bold tracking-tight">
        <span className="flex size-9 items-center justify-center rounded-xl bg-sunken text-ember ring-1 ring-edge">
          <AppIcon name={part.icon} className="size-[18px]" />
        </span>
        {part.title}
      </h2>
      <div className="max-w-3xl">{children}</div>
    </section>
  );
}

function Card({ platform }: { platform: Platform }) {
  return (
    <div className="card flex flex-col p-5">
      <h2 className="text-lg font-semibold">{platform.name}</h2>
      <p className="mt-2 text-sm text-muted">{platform.about}</p>
      <div className="mt-auto pt-5">
        <a href={latest(platform.primary.file)} className="bg-accent flex w-fit items-center gap-2 rounded-full px-5 py-2.5 text-sm font-semibold text-white transition-opacity hover:opacity-90">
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
        <a href={`#${platform.id}`} className="mt-3 inline-block text-xs text-ember underline-offset-4 hover:underline">
          How to install on {platform.name}
        </a>
      </div>
    </div>
  );
}

const part = (id: string) => parts.find((p) => p.id === id)!;

// The download page: the three platform cards, then everything around
// installing: first-launch warnings, checksums, updates, data, removal.
export default function DownloadPage() {
  return (
    <div className="mx-auto grid max-w-[1440px] gap-3 px-3 py-3 xl:grid-cols-[minmax(0,1fr)_250px]">
      <main className="panel min-w-0 overflow-hidden">
        <div className="flex h-[52px] items-center gap-2.5 border-b border-hairline px-3.5">
          <Link href="/" title="Home" className="flex size-8 items-center justify-center rounded-full hover:bg-surface-hover">
            <AppIcon name="back" className="size-4" />
          </Link>
          <span className="text-lg font-bold">Download</span>
          <a href={site.releases} className="ml-auto flex items-center gap-1.5 text-xs text-muted hover:text-fg">
            All releases
            <AppIcon name="external" className="size-3.5" />
          </a>
        </div>
        <header className="doc-hero px-5 pt-8 pb-8 sm:px-8">
          <p className="text-xs font-bold tracking-[0.2em] text-ember uppercase">Download</p>
          <h1 className="mt-3 text-3xl font-extrabold tracking-tight sm:text-4xl">Get <span className="text-gradient">HackerNewt</span>.</h1>
          <p className="mt-3 max-w-2xl text-muted">
            Free and open source, for Windows, macOS and Linux. These links always fetch the newest release; older versions and release notes are on{" "}
            <a href={site.releases} className="text-fg underline underline-offset-4">
              GitHub Releases
            </a>
            .
          </p>
          <div className="mt-8 grid gap-3 lg:grid-cols-3">
            {platforms.map((p) => (
              <Card key={p.id} platform={p} />
            ))}
          </div>
        </header>

        <Part part={part("windows")}>
          <P text="The installer needs no administrator rights: it installs for you alone, into `%LOCALAPPDATA%\Programs\HackerNewt`." />
          <Steps
            steps={[
              "Download `HackerNewt-windows-x64-setup.exe` and open it.",
              "Follow the installer. It adds HackerNewt to the Start menu and the desktop.",
              "Open **HackerNewt** from the Start menu.",
            ]}
          />
          <Note title="Windows may warn you the first time">
            <P text="The installer isn't code-signed, so Microsoft Defender SmartScreen may show **Windows protected your PC**. That warning is about the missing signature, not about anything found in the file. If you got it from this page or GitHub Releases (and, if you like, [checked it](#verify)), click **More info**, then **Run anyway**." />
          </Note>
          <H3>Portable zip</H3>
          <P text="`HackerNewt-windows-x64.zip` holds the app on its own. Unzip it anywhere and run `hackernewt.exe`; nothing is installed, and no shortcuts are made." />
        </Part>

        <Part part={part("macos")}>
          <P text="One universal app runs natively on Apple silicon and Intel Macs." />
          <Steps
            steps={[
              "Download `HackerNewt-macos-universal.dmg` and open it.",
              "Drag **HackerNewt** onto the **Applications** shortcut beside it.",
              "Eject the disk image, then open HackerNewt from Applications or Launchpad.",
            ]}
          />
          <Note title="macOS may stop the first launch">
            <P text="Releases are signed and notarized by Apple when the release build has a Developer ID; otherwise they are only ad-hoc signed, and Gatekeeper says it can't check the app for malicious software. To open it anyway, go to **System Settings → Privacy & Security**, scroll to the message about HackerNewt and click **Open Anyway**. On macOS 14 and older you can also Control-click the app in Applications and choose **Open**." />
            <P text="If macOS instead says HackerNewt **is damaged and can't be opened**, that is the same quarantine check on an unnotarized download. Clear it in Terminal:" />
            <Commands lines={["xattr -dr com.apple.quarantine /Applications/HackerNewt.app"]} />
          </Note>
          <H3>Zipped app</H3>
          <P text="`HackerNewt-macos-universal.zip` is the bare `HackerNewt.app`. Unzip it and move it to Applications yourself." />
        </Part>

        <Part part={part("linux")}>
          <P text="Builds are made for x86_64 and ARM64 (aarch64). Pick the `.deb` on Debian, Ubuntu and their relatives, and the tarball anywhere else." />
          <H3>.deb</H3>
          <P text="The package is called `hackernewt` and installs `/usr/bin/hackernewt` with a menu entry. apt pulls in the libraries it needs." />
          <Commands lines={["sudo apt install ./HackerNewt-linux-x86_64.deb"]} />
          <H3>Tarball</H3>
          <P text="The tarball unpacks to a `HackerNewt` folder with an `install.sh`. By default it installs for you alone, under `~/.local` (the app in `~/.local/bin`, plus a menu entry and an icon). Set `PREFIX` to install for everyone." />
          <Commands lines={["tar -xzf HackerNewt-linux-x86_64.tar.gz", "cd HackerNewt", "./install.sh", "# or, for every user:", "sudo PREFIX=/usr/local ./install.sh"]} />
          <P text="Make sure `~/.local/bin` is on your `PATH` if you want to start it from a terminal as `hackernewt`." />
        </Part>

        <Part part={part("verify")}>
          <P text="Every release has a `SHA256SUMS.txt` listing a SHA-256 checksum for each file. Download it next to your file and compare." />
          <p className="mt-3 text-sm">
            <a href={latest(checksums.file)} className="inline-flex items-center gap-1.5 text-ember underline-offset-4 hover:underline">
              <AppIcon name="download" className="size-3.5" />
              {checksums.label}
            </a>
          </p>
          <H3>Windows (PowerShell)</H3>
          <P text="Print the hash, then find the same text on the file's line in `SHA256SUMS.txt`." />
          <Commands prompt=">" lines={["(Get-FileHash .\\HackerNewt-windows-x64-setup.exe -Algorithm SHA256).Hash.ToLower()"]} />
          <H3>macOS</H3>
          <Commands lines={["shasum -a 256 -c SHA256SUMS.txt --ignore-missing"]} />
          <H3>Linux</H3>
          <Commands lines={["sha256sum -c SHA256SUMS.txt --ignore-missing"]} />
          <P text="Both print `OK` next to each file you have. `--ignore-missing` skips the files you didn't download." />
          <H3>Build provenance</H3>
          <P text="Each file also carries a signed attestation that it was built by this repository's release workflow on GitHub. With the GitHub CLI:" />
          <Commands lines={["gh attestation verify HackerNewt-macos-universal.dmg --repo raitucarp/hackernewt"]} />
          <P text="Step by step: [Check a download](/docs/verify-download/)." />
        </Part>

        <Part part={part("updates")}>
          <P text="HackerNewt asks GitHub for the newest release when it starts and once a day after that. When there's a newer one, a button naming it appears in the title bar, beside the settings button, for example **Update to 0.1.9**." />
          <Steps
            steps={[
              "Click that **Update to …** button. It opens the release page in your browser; nothing is downloaded or installed for you.",
              "Download the file for your system and install it the same way as the first time. Your settings, saved items and cache stay.",
              "Not now? Click the cross beside it to skip that version. A newer one brings the button back.",
            ]}
          />
          <P text="**Settings → About** shows the version you're running, has **Check now**, and turns the daily check off. See [About and updates](/docs/about/)." />
        </Part>

        <Part part={part("data")}>
          <P text="Everything HackerNewt keeps is on your machine, in two folders: one for data (the database, your themes, `collections.json`, logs) and one for cache (images and link previews)." />
          <div className="mt-4 overflow-x-auto">
            <table className="w-full text-left text-sm">
              <thead className="text-xs text-muted uppercase">
                <tr>
                  <th className="py-2 pr-4 font-semibold">System</th>
                  <th className="py-2 pr-4 font-semibold">Data</th>
                  <th className="py-2 font-semibold">Cache</th>
                </tr>
              </thead>
              <tbody className="font-mono text-[13px] [&_td]:border-t [&_td]:border-hairline [&_td]:py-2 [&_td]:pr-4 [&_td]:align-top">
                <tr>
                  <td className="font-sans">Windows</td>
                  <td>%LOCALAPPDATA%\HackerNewt\HackerNewt\data</td>
                  <td>%LOCALAPPDATA%\HackerNewt\HackerNewt\cache</td>
                </tr>
                <tr>
                  <td className="font-sans">macOS</td>
                  <td>~/Library/Application Support/dev.HackerNewt.HackerNewt</td>
                  <td>~/Library/Caches/dev.HackerNewt.HackerNewt</td>
                </tr>
                <tr>
                  <td className="font-sans">Linux</td>
                  <td>~/.local/share/hackernewt</td>
                  <td>~/.cache/hackernewt</td>
                </tr>
              </tbody>
            </table>
          </div>
          <P text="On Linux those follow `$XDG_DATA_HOME` and `$XDG_CACHE_HOME` when set. In the app, **Show log file** (Settings → Data & sync), the themes **Open folder** (Settings → Appearance) and the folder button on **Saved** take you into the data folder. What's in each: [Files and folders](/docs/files/)." />
        </Part>

        <Part part={part("uninstall")}>
          <P text="Removing the app leaves your data folders alone, so a reinstall picks up where you left off. Delete those folders too (see [above](#data)) to remove everything." />
          <H3>Windows</H3>
          <P text="Open **Settings → Apps → Installed apps**, find **HackerNewt** and choose **Uninstall**. For the portable zip, delete the folder you unzipped." />
          <H3>macOS</H3>
          <P text="Drag **HackerNewt** from Applications to the Trash." />
          <H3>Linux</H3>
          <P text="Remove the package, or run the tarball's script again with `--uninstall` (with the same `PREFIX` you installed with)." />
          <Commands lines={["sudo apt remove hackernewt", "# or, from the unpacked tarball:", "./install.sh --uninstall"]} />
        </Part>

        <Part part={part("source")}>
          <P text="HackerNewt is written in Rust. The toolchain version is pinned in `rust-toolchain.toml`, and rustup installs it on first use." />
          <Commands lines={[`git clone ${site.repo}`, "cd hackernewt", "cargo build --release -p hackernewt"]} />
          <P text="The app is then `target/release/hackernewt` (`hackernewt.exe` on Windows). `cargo run --release -p hackernewt` builds and starts it in one go." />
          <H3>What each system needs first</H3>
          <ul className="mt-3 list-disc space-y-2 pl-5">
            <li className="prose-doc">
              <Rich text="**Windows**: Visual Studio Build Tools with the C++ workload." />
            </li>
            <li className="prose-doc">
              <Rich text="**macOS**: Xcode (the Metal shaders compile with `xcrun metal`; on Xcode 26 run `xcodebuild -downloadComponent MetalToolchain` once)." />
            </li>
            <li className="prose-doc">
              <Rich text="**Linux** (Debian/Ubuntu names): `pkg-config clang cmake libxkbcommon-dev libxkbcommon-x11-dev libwayland-dev libx11-xcb-dev libxcb1-dev libvulkan-dev libfontconfig1-dev libfreetype-dev`." />
            </li>
          </ul>
          <P text="Set `RUST_LOG=hackernewt=debug` to see what the app is doing. For the screenshot and demo flags, see [Command-line flags](/docs/flags/)." />
        </Part>

        <Part part={part("requirements")}>
          <ul className="mt-3 list-disc space-y-2 pl-5">
            {platforms.map((p) => (
              <li key={p.id} className="prose-doc">
                <Rich text={`**${p.name}**: ${p.needs}`} />
              </li>
            ))}
          </ul>
          <P text="HackerNewt draws with the GPU (Direct3D on Windows, Metal on macOS, Vulkan on Linux). It needs the internet to fetch Hacker News, and shows what it has cached when you're offline. What it connects to: [Privacy and the network](/docs/privacy/)." />
        </Part>
      </main>

      <aside className="hidden xl:block">
        <div className="sticky top-[68px] flex flex-col gap-3">
          <nav className="panel p-4" aria-label="On this page">
            <p className="flex items-center gap-2 text-xs font-semibold tracking-wide text-muted uppercase">
              <AppIcon name="pulse" className="size-3.5 text-ember" />
              On this page
            </p>
            <ul className="mt-3 space-y-1 text-sm">
              {parts.map((p) => (
                <li key={p.id}>
                  <a href={`#${p.id}`} className="block rounded-lg px-2 py-1 text-muted hover:bg-surface-hover hover:text-fg">
                    {p.title}
                  </a>
                </li>
              ))}
            </ul>
          </nav>
          <Link href="/docs/getting-started/" className="panel flex items-center gap-3 p-4 hover:border-ember/40">
            <span className="flex size-9 items-center justify-center rounded-xl bg-sunken text-ember ring-1 ring-edge">
              <AppIcon name="sprout" className="size-4" />
            </span>
            <span>
              <span className="block text-sm font-semibold">Getting started</span>
              <span className="block text-xs text-muted">Your first ten minutes</span>
            </span>
          </Link>
        </div>
      </aside>
    </div>
  );
}
