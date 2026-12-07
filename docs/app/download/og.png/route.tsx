import { ogCard } from "@/lib/og";

export const dynamic = "force-static";

// The download page's share image, /download/og.png.
export function GET() {
  return ogCard({ eyebrow: "Download", title: "Get HackerNewt", text: "Installers for Windows, macOS and Linux, with checksums and update notices.", shot: "shots/settings-about.webp" });
}
