import { readFileSync } from "node:fs";
import { join } from "node:path";

import { absolute, plain } from "@/lib/seo";
import { site } from "@/lib/site";
import type { DocPage } from "@/lib/types";

/** The app's version, read from the workspace Cargo.toml at build time. */
export function version(): string | undefined {
  try {
    const toml = readFileSync(join(process.cwd(), "..", "Cargo.toml"), "utf8");
    return /^\s*version\s*=\s*"([^"]+)"/m.exec(toml)?.[1];
  } catch {
    return undefined;
  }
}

const author = { "@type": "Person", name: "raitucarp", url: site.website };

/** The website, and the app it is about, for the home page. */
export function homeSchema(): object[] {
  return [
    { "@context": "https://schema.org", "@type": "WebSite", name: site.name, url: site.url, description: site.description, inLanguage: "en" },
    {
      "@context": "https://schema.org",
      "@type": "SoftwareApplication",
      name: site.name,
      description: site.description,
      url: site.url,
      downloadUrl: absolute("/download/"),
      image: absolute("/og.png"),
      screenshot: absolute("/shots/feed.webp"),
      applicationCategory: "UtilitiesApplication",
      applicationSubCategory: "News reader",
      operatingSystem: "Windows, macOS, Linux",
      softwareVersion: version(),
      license: "https://opensource.org/licenses/MIT",
      isAccessibleForFree: true,
      offers: { "@type": "Offer", price: "0", priceCurrency: "USD" },
      author,
      codeRepository: site.repo,
    },
  ];
}

/** Where a page sits on the site, for the trail search results show. */
export function breadcrumbs(trail: [string, string][]): object {
  return {
    "@context": "https://schema.org",
    "@type": "BreadcrumbList",
    itemListElement: trail.map(([name, path], i) => ({ "@type": "ListItem", position: i + 1, name, item: absolute(path) })),
  };
}

/** A docs page as a technical article about the app. */
export function docSchema(doc: DocPage): object[] {
  const path = `/docs/${doc.slug}/`;
  return [
    {
      "@context": "https://schema.org",
      "@type": "TechArticle",
      headline: doc.title,
      description: plain(doc.intro),
      url: absolute(path),
      image: absolute(`${path}og.png`),
      inLanguage: "en",
      author,
      publisher: author,
      about: { "@type": "SoftwareApplication", name: site.name, url: site.url },
      articleSection: doc.group,
    },
    breadcrumbs([
      ["Home", "/"],
      ["Docs", "/docs/"],
      [doc.title, path],
    ]),
  ];
}
