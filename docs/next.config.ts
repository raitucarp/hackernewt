import type { NextConfig } from "next";

// GitHub Pages serves a project site under /<repo>. The Pages workflow
// passes that prefix in; locally the site runs at the root.
const basePath = process.env.PAGES_BASE_PATH ?? "";

const config: NextConfig = {
  output: "export",
  basePath,
  trailingSlash: true,
  images: { unoptimized: true },
};

export default config;
