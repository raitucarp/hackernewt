import type { DocPage } from "@/lib/types";

export const start: DocPage[] = [
  {
    slug: "getting-started",
    title: "Getting started",
    subtitle: "Install, first launch, the layout",
    icon: "sparkles",
    tone: "text-amber",
    group: "Start",
    intro:
      "HackerNewt is a native desktop reader for Hacker News. It opens on **Top Stories**, keeps everything live, and lays the window out in three panels you can resize.",
    hero: { file: "feed.webp", alt: "HackerNewt's main window: navigation and job board on the left, Top Stories in the middle, live activity on the right" },
    blocks: [
      {
        id: "install",
        title: "Install",
        body: [
          "Download the build for your system from the **Download** section of the home page. Windows gets an installer (no administrator rights needed) or a portable zip, macOS a universal disk image, and Linux a `.deb` or a tarball for x86_64 and ARM64.",
          "Every release lists `SHA256SUMS.txt` and carries a build-provenance attestation you can check with `gh attestation verify`.",
        ],
      },
      {
        id: "first-launch",
        title: "First launch",
        body: [
          "The window opens maximized the first time. After that, its size, position and maximized or full-screen state are remembered, as long as that spot is still on a connected display. The smallest window is 1080 × 640.",
          "Stories, comments, avatars and link previews are cached on your computer, so the next launch shows your last view straight away and then catches up. Closing the last window quits the app.",
        ],
      },
      {
        id: "layout",
        title: "The three panels",
        body: [
          "**Left:** Discover (feeds, Saved, Inbox) above the Job board. **Middle:** whatever you're reading: a feed, a thread, a profile, a site, Saved, the Inbox, the Profile Updates and Live activity pages, or Settings. **Right:** Profile updates above Live activity; click either header to open it as a page.",
          "Drag any divider to resize. The left panel goes from 220 to 480 px (264 by default) and the right from 240 to 560 px (296 by default); the middle never gets narrower than 480 px. The splits inside the left and right panels drag too.",
        ],
        controls: [
          { icon: "back", name: "Back arrow", how: "Click", does: "Appears at the top left of the middle panel when there's somewhere to go back to. Feeds, Saved and the Inbox start a fresh history; threads, profiles, sites and Settings are stacked on top." },
          { name: "Panel dividers", how: "Drag", does: "Resize the panels. Sizes are kept while the app runs." },
          { name: "Middle panel", how: "Click", does: "Gives it keyboard focus, so the reading keys (j, k, Enter, o, n, p, 1–6) work in feeds and threads." },
        ],
      },
      {
        id: "title-bar",
        title: "The title bar",
        body: ["Across the top: the logo, the search box, and round buttons on the right. Title bar buttons act as soon as you press them."],
        controls: [
          { icon: "nav-top", name: "Logo and “HackerNewt”", how: "Click", does: "Goes to **Top Stories** and clears the back history." },
          { icon: "search", name: "Search stories, comments, people…", how: "Type", does: "Searches all of Hacker News as you type. See [Search](/docs/search/). **Ctrl+K** jumps here from anywhere." },
          { icon: "download", name: "Update to {version}", how: "Click", does: "Only shown when a newer release is out. Opens its release page; the **×** inside skips that version until a newer one appears." },
          { icon: "settings", name: "Settings gear", how: "Click", does: "Opens Settings on the tab you used last (**Ctrl+,**)." },
          { icon: "sun", name: "Sun / moon", how: "Click", does: "Switches between your last dark and last light theme, Ember Night and Ember Day at first (**Ctrl+Shift+L**)." },
          { icon: "win-minimize", name: "Minimize, maximize, close", how: "Click", does: "The usual window buttons (hidden on macOS). On Windows, hovering maximize shows Snap Layouts. Empty parts of the bar drag the window." },
        ],
      },
    ],
  },
];
