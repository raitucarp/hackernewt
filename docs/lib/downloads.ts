import { site } from "./site";

// What each release ships, shared by the landing page's Download section and
// the /download/ page. Asset names match .github/workflows/release.yml, and
// stay the same across versions, so `site.latest` always fetches the newest.

export type Asset = { label: string; file: string };

export type Platform = {
  id: "windows" | "macos" | "linux";
  name: string;
  about: string;
  primary: Asset;
  more: Asset[];
  needs: string;
};

export const platforms: Platform[] = [
  {
    id: "windows",
    name: "Windows",
    about: "One installer, no administrator rights. Adds Start menu and desktop shortcuts; your cache and themes are kept if you uninstall.",
    primary: { label: "Download the installer", file: "HackerNewt-windows-x64-setup.exe" },
    more: [{ label: "Portable .zip", file: "HackerNewt-windows-x64.zip" }],
    needs: "Windows 10 and 11, 64-bit.",
  },
  {
    id: "macos",
    name: "macOS",
    about: "One universal app for Apple silicon and Intel Macs. Open the disk image and drag HackerNewt to Applications.",
    primary: { label: "Download the disk image", file: "HackerNewt-macos-universal.dmg" },
    more: [{ label: "Zipped .app", file: "HackerNewt-macos-universal.zip" }],
    needs: "macOS 11 Big Sur or later.",
  },
  {
    id: "linux",
    name: "Linux",
    about: "A .deb for Debian and Ubuntu, or a tarball for anything else: unpack it and run ./install.sh to add it to your app menu.",
    primary: { label: "Download the .deb", file: "HackerNewt-linux-x86_64.deb" },
    more: [
      { label: "x86_64 .tar.gz", file: "HackerNewt-linux-x86_64.tar.gz" },
      { label: "ARM64 .deb", file: "HackerNewt-linux-aarch64.deb" },
      { label: "ARM64 .tar.gz", file: "HackerNewt-linux-aarch64.tar.gz" },
    ],
    needs: "X11 or Wayland with Vulkan; glibc 2.35 or newer.",
  },
];

export const checksums: Asset = { label: "SHA256SUMS.txt", file: "SHA256SUMS.txt" };

/// The link that always fetches this file from the newest release.
export const latest = (file: string) => `${site.latest}/${file}`;

export const build = [`git clone ${site.repo}`, "cd hackernewt", "cargo run --release -p hackernewt"];
