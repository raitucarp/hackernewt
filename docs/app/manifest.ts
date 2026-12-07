import type { MetadataRoute } from "next";

import { site } from "@/lib/site";

export const dynamic = "force-static";

// Lets browsers and phones name the site and colour their UI to match it.
export default function manifest(): MetadataRoute.Manifest {
  return {
    name: `${site.name}: ${site.tagline}`,
    short_name: site.name,
    description: site.description,
    start_url: "/",
    display: "standalone",
    background_color: "#0b0c10",
    theme_color: "#f76b2a",
    icons: [{ src: "/logo.svg", sizes: "any", type: "image/svg+xml" }],
  };
}
