import type { MetadataRoute } from "next";

import { pages } from "@/lib/docs";
import { absolute } from "@/lib/seo";

export const dynamic = "force-static";

// Every page of the site, for search engines. Docs pages carry their
// screenshot so image search can find it.
export default function sitemap(): MetadataRoute.Sitemap {
  const now = new Date();
  return [
    { url: absolute("/"), lastModified: now, changeFrequency: "weekly", priority: 1, images: [absolute("/shots/feed.webp")] },
    { url: absolute("/download/"), lastModified: now, changeFrequency: "weekly", priority: 0.9 },
    { url: absolute("/docs/"), lastModified: now, changeFrequency: "weekly", priority: 0.8 },
    ...pages.map((doc) => ({
      url: absolute(`/docs/${doc.slug}/`),
      lastModified: now,
      changeFrequency: "monthly" as const,
      priority: doc.kind === "learn" || doc.kind === "feature" ? 0.7 : 0.6,
      images: doc.hero ? [absolute(`/shots/${doc.hero.file}`)] : undefined,
    })),
  ];
}
