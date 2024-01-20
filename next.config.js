/** @type {import('next').NextConfig} */
const nextConfig = {
  experimental: {
    serverComponentsExternalPackages: [
      "re2",
      "require-one-of",
      // "@metascraper/helpers",
      // "metascraper-youtube",
      // "memoize-one",
    ],
  },
};

module.exports = nextConfig;
