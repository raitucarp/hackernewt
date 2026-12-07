import type { Metadata } from "next";

import { Download } from "@/components/landing/Download";
import { Features } from "@/components/landing/Features";
import { Hero } from "@/components/landing/Hero";
import { Shortcuts } from "@/components/landing/Shortcuts";
import { Speed } from "@/components/landing/Speed";
import { Support } from "@/components/landing/Support";
import { JsonLd } from "@/components/seo/JsonLd";
import { homeSchema } from "@/lib/schema";
import { pageMeta } from "@/lib/seo";
import { site } from "@/lib/site";

const meta = pageMeta({ title: site.tagline, description: site.description, path: "/", imageAlt: "HackerNewt's main window with Top Stories and their comments" });

export const metadata: Metadata = {
  ...meta,
  title: { absolute: `${site.name}: ${site.tagline}` },
  openGraph: { ...meta.openGraph, title: `${site.name}: ${site.tagline}` },
  twitter: { ...meta.twitter, title: `${site.name}: ${site.tagline}` },
};

export default function Home() {
  return (
    <main>
      <JsonLd data={homeSchema()} />
      <Hero />
      <Features />
      <Speed />
      <Shortcuts />
      <Download />
      <Support />
    </main>
  );
}
