import { ogCard } from "@/lib/og";
import { site } from "@/lib/site";

export const dynamic = "force-static";

// The home page's share image, /og.png.
export function GET() {
  return ogCard({ eyebrow: "Desktop app · Open source", title: site.tagline, text: "Live rankings, threads that keep their context, and a job board for people looking for work.", shot: "shots/feed.webp" });
}
