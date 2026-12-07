import type { DocPage } from "@/lib/types";

export const you: DocPage[] = [
  {
    slug: "account",
    kind: "feature",
    title: "Account",
    subtitle: "Sign in, upvote and reply",
    icon: "upvote",
    tone: "text-rose",
    group: "You",
    intro: "Reading needs no account. Sign in with your Hacker News username to upvote and reply from the app.",
    hero: { file: "settings-account.webp", alt: "Settings, Account tab: sign-in form and the Inbox section" },
    blocks: [
      {
        id: "sign-in",
        title: "Signing in",
        body: [
          "Open **Settings → Account** (or click **Sign in** under any thread, or the points of any post). Your password goes straight to news.ycombinator.com and is never saved; HackerNewt keeps only the session cookie on this computer.",
        ],
        controls: [
          { name: "Username, Password", how: "Type", does: "Your Hacker News login. **Enter** in the password field signs in." },
          { icon: "user", name: "Sign in", how: "Click", does: "Shows “Signing in…”, then “Signed in as @you”, or the error. The password field is cleared either way." },
          { icon: "user", name: "Sign out", how: "Click", does: "Forgets the session cookie and this session's votes." },
        ],
      },
      {
        id: "voting",
        title: "Voting and replying",
        body: [
          "The **points** button on any card upvotes; click again to take it back. It lights at once and turns back if Hacker News refuses. Reply in the box under a thread's main post (see [Threads](/docs/threads/)). If your session expires, you're signed out and asked again.",
        ],
      },
    ],
  },
  {
    slug: "saved",
    kind: "feature",
    title: "Saved",
    subtitle: "Bookmarks and collections",
    icon: "bookmark",
    tone: "text-rose",
    group: "You",
    intro: "Bookmark any story or comment, sort bookmarks into collections you name, and read them later with their replies.",
    hero: { file: "saved.webp", alt: "Saved: collection chips and bookmarked posts as conversation cards" },
    blocks: [
      {
        id: "saving",
        title: "Saving",
        controls: [
          { icon: "bookmark", name: "Bookmark on a card", how: "Click", does: "Adds it to **Saved**, or removes it from every collection when lit." },
          { icon: "bookmark", name: "Save to ▸", how: "Right-click", does: "In the [item menu](/docs/menus/): tick or untick any collection, or **New collection…** to make one and add the post to it." },
        ],
      },
      {
        id: "page",
        title: "The Saved page",
        body: [
          "Open **Saved** in the left panel (its line says how many bookmarks you have). Newest bookmarks come first, as conversation cards. Posts that haven't loaded or were deleted show their saved title; click to open them.",
        ],
        controls: [
          { name: "All / a collection", how: "Click", does: "Shows every bookmark, or one collection's, with counts." },
          { icon: "plus", name: "New collection", how: "Click", does: "Asks for a name (**Create**) and shows the new, empty collection." },
          { name: "A collection you made", how: "Right-click", does: "**Rename…**, or **Delete collection** (right away; its posts stay in your other collections)." },
          { icon: "folder", name: "Folder", how: "Click", does: "Shows `collections.json` in your file manager (“Show the collections file”)." },
        ],
        tip: "Bookmarks live in `collections.json` in the app's data folder; clearing the cache never touches them.",
      },
    ],
  },
  {
    slug: "inbox",
    kind: "feature",
    title: "Inbox and notifications",
    subtitle: "Know when someone replies",
    icon: "inbox",
    tone: "text-amber",
    group: "You",
    intro:
      "Hacker News doesn't tell you when someone answers you. The Inbox does: it watches the 30 newest posts of your account, or any username, and collects the replies. A system notification arrives while you're in another app.",
    hero: { file: "inbox.webp", alt: "The Inbox: replies to a user's posts, newest first" },
    blocks: [
      {
        id: "start",
        title: "Choosing whose replies",
        body: ["Signed in, the Inbox follows your account. Otherwise, pick any username: replies are public, so no sign-in is needed."],
        controls: [
          { icon: "inbox", name: "Watch a username", how: "Click", does: "Asks for a name (a leading @ is fine) and starts watching it." },
          { name: "Watch another name", how: "Click", does: "Switches to another username." },
          { name: "Use my account / Stop watching", how: "Click", does: "Goes back to your account, or to nobody when signed out." },
          { icon: "refresh", name: "Check now", how: "Click", does: "Checks immediately. Otherwise checks run every 5 minutes and soon after a watched post changes (not while sync is paused)." },
        ],
      },
      {
        id: "replies",
        title: "Replies",
        body: [
          "Each reply sits under a line saying what it answers: **On your comment “…”**, **On your story “…”**. Click that line to open the parent's thread; the reply itself is a normal card. Replies you haven't seen are tagged **New**, and the **Inbox** row in the left panel shows how many with a badge (99+ at most). Opening the page marks them seen.",
          "The first time a name is watched, its existing replies don't count as new.",
        ],
      },
      {
        id: "notifications",
        title: "System notifications",
        body: [
          "When new replies arrive and no HackerNewt window is in front, you get one notification per reply. Its title names who answered and what they answered, for example **mirelle replied to your comment** or **mirelle replied to your story**, and its text is the start of the reply. When more than three replies arrive at once, you get a single notification instead, for example **5 new replies**.",
          "Clicking a notification brings HackerNewt forward and opens that reply, or the Inbox for the summary. Each reply is announced once, never after you've read it, and not again after a restart.",
        ],
        controls: [{ name: "Notify me about new replies", how: "Click", does: "In **Settings → Account → Inbox**. On by default." }],
        tip: "If notifications never appear, check that HackerNewt is allowed in your system's notification settings. Posts from people you follow have their own notifications and switch; see [Following](/docs/following/#notifications).",
      },
    ],
  },
  {
    slug: "jobs",
    kind: "feature",
    title: "Jobs board",
    subtitle: "Openings with company, role and Apply",
    icon: "nav-jobs",
    tone: "text-lagoon",
    group: "You",
    intro:
      "**Jobs** (key **6**) shows Hacker News job posts in the middle panel, laid out like a job board: the company's logo, the company and its YC batch, the role in large type, where and how you'd work, and an **Apply** button.",
    hero: { file: "jobs.webp", alt: "The Jobs board: company logos, roles, tags and Apply buttons" },
    blocks: [
      {
        id: "title",
        title: "The board's title",
        body: ["Above the first opening: **Startup jobs**, a line on what the board is, and how many posts the list holds. The order is Hacker News's own (newest first), and it updates live; scrolled down, a new order waits behind **Rankings updated · show**."],
      },
      {
        id: "opening",
        title: "An opening",
        body: [
          "Everything is read from the post's title, e.g. “Lumenkit (YC W25) Is Hiring Founding Rust Engineers (Remote)”: the company, its [YC batch chip](/docs/job-board/#card), the roles, and tags for work mode (**Remote** in green, **Hybrid**, **On-site**), location, seniority and area. A short tagline from the title shows under them when there is one. [How the boards read titles](/docs/reading-titles/) has the details.",
          "The logo is the company site's icon, or the company's first letter on a tile patterned from its name. On the right: **New** for posts from the last 48 hours, the age, and **Apply**.",
        ],
        controls: [
          { name: "The opening", how: "Click", does: "Opens the job post's thread." },
          { name: "The opening", how: "Right-click", does: "The [item menu](/docs/menus/)." },
          { icon: "external", name: "Apply", how: "Click", does: "Opens the application link in your browser, or the HN post when it has none." },
          { name: "j / k, Enter, o", how: "Key", does: "Select an opening, open its thread, or open its link." },
        ],
        tip: "To search, filter by Remote or role, or bookmark jobs, use the [Job board](/docs/job-board/) in the left panel: it lists the same posts.",
      },
    ],
  },
  {
    slug: "job-board",
    kind: "feature",
    title: "Job board",
    subtitle: "Search, filter and save jobs on the left",
    icon: "nav-jobs",
    tone: "text-lagoon",
    group: "You",
    intro:
      "The lower left panel lists the same Hacker News job posts as the [Jobs board](/docs/jobs/), as compact cards you can search, filter and bookmark. Its header shows how many jobs are listed, for example **8 open**, and a dot that shows whether the list is live.",
    hero: { file: "feed.webp", alt: "The main window, with the Job board in the lower left panel" },
    blocks: [
      {
        id: "filter",
        title: "Finding jobs",
        controls: [
          { icon: "search", name: "Search roles, companies, batches…", how: "Type", does: "Filters as you type; every word must match." },
          { name: "All / Remote / YC / Saved", how: "Click", does: "Every job, remote only, YC companies, or jobs you bookmarked here. Changing it clears the role chip." },
          { name: "Role chips", how: "Click", does: "Engineering, Data, Product, Design, Research, Sales, Marketing, Operations, Support, with counts. Click the active one again to clear it." },
        ],
      },
      {
        id: "card",
        title: "A job card",
        body: [
          "Company initial and name, YC batch, **New** for the last 48 hours, the roles in a larger title, then work mode, location, seniority and area, and the company's tagline.",
          "The batch is a small chip, e.g. **YC W25**, with a glyph for its season (a snowflake for Winter, a sprout for Spring, a sun for Summer, a leaf for Fall) and a faint colour of its own: blue, green, amber or rust, shifting slightly with the year. It's kept quiet, so the role stays the first thing you read.",
          "**Apply** is a soft, lightly filled button in the accent colour, so it's easy to find without pulling your eye from the role.",
        ],
        controls: [
          { name: "The card", how: "Click", does: "Opens the job post's thread. Right-click for the item menu." },
          { icon: "bookmark", name: "Bookmark", how: "Click", does: "Keeps the job in the **Saved** filter. This list is separate from your collections and survives clearing the cache." },
          { icon: "external", name: "Apply", how: "Click", does: "Opens the application link in your browser (or the HN post if it has none)." },
        ],
      },
    ],
  },
];
