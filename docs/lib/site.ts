// Everything the page links to, in one place.
export const site = {
  name: "HackerNewt",
  tagline: "Hacker News, live, on your desktop",
  description:
    "A fast, native desktop reader for Hacker News: live rankings, threads that keep their context, and a job board built for people looking for work.",
  url: "https://hackernewt.raitucarp.name",
  repo: "https://github.com/raitucarp/hackernewt",
  releases: "https://github.com/raitucarp/hackernewt/releases/latest",
  // Release assets keep their names across versions (see
  // .github/workflows/release.yml), so these always fetch the newest build.
  latest: "https://github.com/raitucarp/hackernewt/releases/latest/download",
  author: "@raitucarp",
  github: "https://github.com/raitucarp",
  website: "https://raitucarp.name",
  kofi: "https://ko-fi.com/raitucarp",
  // What people search for when they look for an app like this.
  keywords: [
    "Hacker News",
    "Hacker News client",
    "Hacker News reader",
    "Hacker News desktop app",
    "HN reader",
    "Y Combinator",
    "news reader",
    "open source",
    "Windows",
    "macOS",
    "Linux",
  ],
} as const;
