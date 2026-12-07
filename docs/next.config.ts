import type { NextConfig } from "next";

// GitHub Pages serves a project site under /<repo>. The Pages workflow
// passes that prefix in; locally the site runs at the root.
const basePath = process.env.PAGES_BASE_PATH ?? "";

const config: NextConfig = {
  output: "export",
  basePath,
  trailingSlash: true,
  images: { unoptimized: true },
  // Plain <img> and CSS masks need the prefix too (see lib/asset.ts).
  env: { NEXT_PUBLIC_BASE_PATH: basePath },
};

export default config;
