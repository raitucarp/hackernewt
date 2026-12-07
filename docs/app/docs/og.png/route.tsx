import { ogCard } from "@/lib/og";

export const dynamic = "force-static";

// The docs home's share image, /docs/og.png.
export function GET() {
  return ogCard({ eyebrow: "Documentation", title: "Everything HackerNewt does", text: "Lessons, feature tours, how-to guides and reference, with every button, key and setting.", shot: "shots/thread.webp" });
}
