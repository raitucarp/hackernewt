import type { DocPage } from "@/lib/types";

export const reference: DocPage[] = [
  {
    slug: "shortcuts",
    title: "Keyboard shortcuts",
    subtitle: "Read without the mouse",
    icon: "keyboard",
    tone: "text-amber",
    group: "Reference",
    intro: "On macOS, use ⌘ where this says Ctrl. Reading keys work when the middle panel has focus: click a story once, or press Esc in a text field.",
    hero: { file: "settings-shortcuts.webp", alt: "Settings, Shortcuts: the full list" },
    blocks: [
      {
        id: "anywhere",
        title: "Anywhere",
        controls: [
          { icon: "search", name: "Search", how: "Ctrl K", does: "Puts the cursor in the search box." },
          { icon: "settings", name: "Settings", how: "Ctrl ,", does: "Opens Settings." },
          { icon: "sun", name: "Dark / light theme", how: "Ctrl Shift L", does: "Flips between your last dark and light themes." },
          { icon: "back", name: "Back", how: "Alt ←", does: "Goes back (⌘ [ on macOS)." },
        ],
      },
      {
        id: "reading",
        title: "Reading a feed or thread",
        controls: [
          { name: "Next story or post", how: "J  ↓", does: "Selects the next one and scrolls it into view." },
          { name: "Previous story or post", how: "K  ↑", does: "Selects the previous one." },
          { name: "Open the selected thread", how: "Enter", does: "In a thread, opens the selected parent, or the main post's link." },
          { name: "Open the link in your browser", how: "O", does: "And marks the story read." },
          { name: "Next / previous page", how: "N  P", does: "Feeds only." },
          { name: "Back", how: "Esc  Backspace", does: "Same as the back arrow." },
          { name: "Search", how: "/", does: "Puts the cursor in the search box." },
          { name: "Top, New, Best, Ask HN, Show HN, Jobs", how: "1 – 6", does: "Switches feed." },
        ],
      },
    ],
  },
  {
    slug: "menus",
    title: "Menus and previews",
    subtitle: "Right-click, hover, JSON",
    icon: "copy",
    tone: "text-violet",
    group: "Reference",
    intro: "Right-click any story, comment or job for everything you can do with it; hover links and avatars to peek without leaving the page.",
    hero: { file: "menu.webp", alt: "The right-click menu on a story" },
    blocks: [
      {
        id: "item-menu",
        title: "The item menu",
        body: ["On any card, anywhere. Entries that don't apply (no text, no title, no link) are left out. Copies confirm with a small toast."],
        controls: [
          { icon: "copy", name: "Copy text / Copy title / Copy ID", how: "Click", does: "The body as plain text, the title, or the number." },
          { icon: "link", name: "Copy Hacker News link / Copy article link", how: "Click", does: "The `news.ycombinator.com/item?id=` link, or the article's own." },
          { icon: "thread", name: "Open thread", how: "Click", does: "Opens it in the app." },
          { icon: "globe", name: "Open on Hacker News / Open article", how: "Click", does: "In your browser." },
          { icon: "user", name: "View author", how: "Click", does: "Opens the author's profile." },
          { icon: "globe", name: "More from this site", how: "Click", does: "Opens the [site view](/docs/domains/) for the story's domain." },
          { icon: "bookmark", name: "Save to ▸", how: "Click", does: "Tick collections on or off, or **New collection…**." },
          { icon: "code", name: "View as JSON", how: "Click", does: "The raw item from the API in a viewer you can select and copy from (**Copy JSON**)." },
        ],
      },
      {
        id: "json",
        title: "JSON viewer",
        shot: { file: "json.webp", alt: "The JSON viewer showing an item" },
      },
      {
        id: "previews",
        title: "Hover previews",
        controls: [
          { icon: "link", name: "A link in a post", how: "Hover", does: "A preview of the page (image, title, description), or of the HN story or comment it points to." },
          { icon: "user", name: "An avatar", how: "Hover", does: "The person's profile card." },
          { icon: "clock", name: "A time", how: "Hover", does: "The full date and time in UTC." },
        ],
      },
    ],
  },
  {
    slug: "about",
    title: "Updates and files",
    subtitle: "Versions, logs, where things are kept",
    icon: "info",
    tone: "text-lagoon",
    group: "Reference",
    intro: "Settings → **About** shows the version and checks for new ones. Nothing is ever downloaded or installed for you.",
    hero: { file: "settings-about.webp", alt: "Settings, About: version, updates and credits" },
    blocks: [
      {
        id: "updates",
        title: "Updates",
        controls: [
          { icon: "download", name: "Check for updates", how: "Click", does: "On by default: once a day HackerNewt asks GitHub for the newest version. Turning it on checks right away." },
          { icon: "refresh", name: "Check now", how: "Click", does: "Checks immediately: “You're up to date”, or “HackerNewt x is out” with **Get x**, which opens the release page." },
          { icon: "download", name: "Update to x (title bar)", how: "Click", does: "Opens the release page; its **×** skips that version." },
        ],
      },
      {
        id: "files",
        title: "Where things are kept",
        body: [
          "Everything lives in one folder: `%LOCALAPPDATA%\\HackerNewt\\HackerNewt\\data` on Windows, `~/Library/Application Support/dev.HackerNewt.HackerNewt` on macOS, `$XDG_DATA_HOME/hackernewt` on Linux. Inside: the database (cache, settings, sign-in), `collections.json` (bookmarks), `themes/` and `logs/`.",
          "If `collections.json` can't be read, it's kept as `collections.json.bad` instead of being overwritten.",
        ],
      },
      {
        id: "privacy",
        title: "Privacy",
        body: [
          "HackerNewt talks to the official Hacker News API, Hacker News search (Algolia), news.ycombinator.com when you sign in, vote or reply, DiceBear for avatars, the pages you preview, and GitHub once a day for updates. There's no account of its own and no analytics.",
        ],
      },
    ],
  },
];
