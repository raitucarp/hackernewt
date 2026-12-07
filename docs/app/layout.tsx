import type { Metadata } from "next";
import { Inter, JetBrains_Mono } from "next/font/google";
import type { ReactNode } from "react";

import { Footer } from "@/components/landing/Footer";
import { Spotlight } from "@/components/ui/Spotlight";
import { TitleBar } from "@/components/ui/TitleBar";
import { themeScript } from "@/components/ui/ThemeToggle";
import { site } from "@/lib/site";
import "./globals.css";

const inter = Inter({ subsets: ["latin"], variable: "--font-inter" });
const mono = JetBrains_Mono({ subsets: ["latin"], variable: "--font-mono-face" });

export const metadata: Metadata = {
  metadataBase: new URL(site.url),
  alternates: { canonical: "/" },
  title: { default: "HackerNewt — Hacker News, live, on your desktop", template: "%s · HackerNewt" },
  description: site.description,
  authors: [{ name: site.author, url: site.website }],
  openGraph: { title: "HackerNewt", description: site.description, type: "website", url: site.url, images: ["/shots/feed.webp"] },
};

export default function RootLayout({ children }: { children: ReactNode }) {
  return (
    <html lang="en" className={`${inter.variable} ${mono.variable}`} suppressHydrationWarning>
      <head>
        <script dangerouslySetInnerHTML={{ __html: themeScript }} />
      </head>
      <body className="font-sans antialiased">
        <TitleBar />
        {children}
        <Footer />
        <Spotlight />
      </body>
    </html>
  );
}
