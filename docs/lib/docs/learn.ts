import type { DocPage } from "@/lib/types";

// Tutorials: short lessons to follow from start to finish, in order.
export const learn: DocPage[] = [
  {
    slug: "getting-started",
    kind: "learn",
    title: "Getting started",
    subtitle: "Install, first launch, the layout",
    icon: "sparkles",
    tone: "text-amber",
    group: "Learn",
    intro:
      "HackerNewt is a native desktop reader for Hacker News. It opens on **Top Stories**, keeps everything live, and lays the window out in three panels you can resize.",
    hero: { file: "feed.webp", alt: "HackerNewt's main window: navigation and job board on the left, Top Stories in the middle, live activity on the right" },
    blocks: [
      {
        id: "install",
        title: "Install",
        body: [
          "Get the build for your system from the [Download page](/download/): an installer (no administrator rights needed) or a portable zip for Windows, a universal disk image for macOS, and a `.deb` or a tarball for Linux on x86_64 and ARM64. It also explains first-launch warnings, checksums and building from source.",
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
          "**Left:** Discover (feeds, Rising, Saved, Watching, Following, Inbox) above the [Job board](/docs/job-board/). **Middle:** whatever you're reading: a feed or board, Rising, a thread, a profile, a site, Saved, Watching, Following, the Inbox, the Profile Updates and Live activity pages, or Settings. **Right:** [Profile updates](/docs/profile-updates/) above [Live activity](/docs/live/); click either header to open it as a page.",
          "Drag any divider to resize. The left panel goes from 220 to 480 px (264 by default) and the right from 240 to 560 px (296 by default); the middle never gets narrower than 480 px. The splits inside the left and right panels drag too.",
        ],
        controls: [
          { icon: "back", name: "Back arrow", how: "Click", does: "Appears at the top left of the middle panel when there's somewhere to go back to. Feeds, Saved and the Inbox start a fresh history; threads, profiles, sites and Settings are stacked on top." },
          { name: "Panel dividers", how: "Drag", does: "Resize the panels. Sizes are kept while the app runs." },
          { icon: "plus", name: "+ (top of the left panel)", how: "Click", does: "Opens [Submit a story](/docs/submit/)." },
          { name: "Middle panel", how: "Click", does: "Gives it keyboard focus, so the reading keys (j, k, Enter, o, n, p, 1–8) work in feeds, Rising, Watching and threads." },
        ],
      },
      {
        id: "title-bar",
        title: "The title bar",
        body: ["Across the top: the logo, the search box, and buttons on the right. Title bar buttons act as soon as you press them."],
        controls: [
          { icon: "nav-top", name: "Logo and “HackerNewt”", how: "Click", does: "Goes to **Top Stories** and clears the back history." },
          { icon: "search", name: "Search stories, comments, people…", how: "Type", does: "Searches all of Hacker News as you type (**by:pg** for one person's posts), or opens **#8863**, **@pg** or a pasted Hacker News link directly. See [Search](/docs/search/). **Ctrl+K** jumps here from anywhere." },
          { icon: "offline", name: "Offline badge (“Offline · showing saved and cached”)", how: "Click", does: "Only shown while Hacker News doesn't answer: you're reading what's [saved](/docs/saved/) and cached, and live lists wait instead of reconnecting. It goes away by itself once Hacker News answers again; clicking it checks right away. See [When the network goes](/docs/live-updates/#offline)." },
          { icon: "download", name: "Update button (“Update to 0.1.9”)", how: "Click", does: "Only shown when a newer release is out, and names that release, for example **Update to 0.1.9**. Opens its release page; the **×** inside skips that version until a newer one appears." },
          { icon: "command", name: "Command palette", how: "Click", does: "Opens the [command palette](/docs/command-palette/): type a few letters to go to any page, setting, person or story (**Ctrl+P**)." },
          { icon: "settings", name: "Settings gear", how: "Click", does: "Opens Settings on the tab you used last (**Ctrl+,**)." },
          { icon: "sun", name: "Sun / moon", how: "Click", does: "Switches between your last dark and last light theme, Ember Night and Ember Day at first (**Ctrl+Shift+L**)." },
          { icon: "win-minimize", name: "Minimize, maximize, close", how: "Click", does: "The usual window buttons (hidden on macOS). On Windows, hovering maximize shows Snap Layouts. Empty parts of the bar drag the window." },
        ],
      },
      {
        id: "next",
        title: "Where to go next",
        body: [
          "Take [the ten-minute tour](/docs/tour/) to try every part once, then [follow a conversation](/docs/follow-a-conversation/) or [find a job](/docs/find-a-job/). Each feature has its own page under **Features**, and the **Reference** pages list every key, menu, setting and file.",
        ],
      },
    ],
  },
  {
    slug: "tour",
    kind: "learn",
    title: "A ten-minute tour",
    subtitle: "Try every part of the window once",
    icon: "pulse",
    tone: "text-ember",
    group: "Learn",
    intro: "A guided first session: read the front page, open a thread, meet the people in it, visit the three boards, and change one setting. Each step takes a minute or two.",
    hero: { file: "feed.webp", alt: "Top Stories with reply chains under the first story" },
    blocks: [
      {
        id: "front-page",
        title: "1. Read the front page",
        body: [
          "HackerNewt starts on **Top Stories**. Under each story, its top comments grow into short reply chains, so you can read the conversation without opening anything.",
          "Click once in the middle panel, then press **j** and **k** to move between stories. The selected one gets an ember edge. Press **o** to open its link in your browser.",
        ],
        controls: [
          { name: "j / k", how: "Key", does: "Next and previous story." },
          { name: "Home / End", how: "Key", does: "First and last story on the page." },
          { icon: "external", name: "o", how: "Key", does: "Opens the selected story's link and marks it read." },
          { icon: "bookmark", name: "s", how: "Key", does: "Saves the selected story, or unsaves it." },
        ],
      },
      {
        id: "thread",
        title: "2. Open a thread",
        body: [
          "Press **Enter** (or click a story) to open its thread. Every direct reply is a conversation card with its own replies under a rail. Scroll down: once the story has moved out of view, a bar with its title sticks to the top, so you always know which story the replies belong to.",
          "Press **Esc** to go back to the feed. See [Threads](/docs/threads/) for everything on that page.",
        ],
        shot: { file: "thread.webp", alt: "A thread: the main post, then conversation cards in columns" },
      },
      {
        id: "people",
        title: "3. Meet the people",
        body: [
          "Rest the pointer on any avatar: a profile card opens with the person's banner, [badges](/docs/badges/), karma and about. Click their name to open the full profile, with their latest posts as conversation cards.",
        ],
        shot: { file: "hovercard.webp", alt: "A profile card shown while hovering an avatar" },
      },
      {
        id: "boards",
        title: "4. Visit the boards",
        body: [
          "Press **4**, **5** and **6**. Ask HN, Show HN and Jobs each have a layout of their own: [questions](/docs/ask-hn/) with votes and answers on the left, [launches](/docs/show-hn/) with a logo and an upvote box, and [openings](/docs/jobs/) with the company, role and an **Apply** button. Press **1** to come back to Top Stories.",
        ],
        shot: { file: "show.webp", alt: "The Show HN board: launches with logos, comment and upvote boxes" },
      },
      {
        id: "live",
        title: "5. Watch it live",
        body: [
          "The right panel shows who is active and every new story and comment. New items don't push the list down while you read. Instead a pill at the top counts them, for example **6 new updates · show**; click it to add them to the list. Click the **Live activity** header to open it as a full page.",
        ],
        shot: { file: "live.webp", alt: "The Live activity page with a new updates pill" },
      },
      {
        id: "yours",
        title: "6. Make it yours",
        body: [
          "Press **Ctrl+Shift+L** to switch to the light theme and back. Then press **Ctrl+,** and look through **Appearance** and **Avatars**: everything applies as you click. See [Change the theme and avatars](/docs/change-theme/).",
        ],
      },
    ],
  },
  {
    slug: "follow-a-conversation",
    kind: "learn",
    title: "Follow a conversation",
    subtitle: "From a story to the reply you care about",
    icon: "thread",
    tone: "text-ember",
    group: "Learn",
    intro: "Start from a story, dig into one comment's replies, keep it for later, and get told when someone answers you.",
    hero: { file: "thread-sticky.webp", alt: "A thread scrolled into its replies, with the story pinned on top" },
    blocks: [
      {
        id: "pick",
        title: "1. Pick a story with a busy discussion",
        body: [
          "In any feed, two labels tell you how lively a discussion is: the comment count on the story, and the line above its comments, for example **Top comments · 42 in thread** (42 is every comment in the thread). If you've opened the thread before, a chip such as **+3 new** next to the title counts the comments posted since then.",
        ],
      },
      {
        id: "open",
        title: "2. Open the thread",
        body: [
          "Click the reply count (or the story) to open the thread. Replies are laid out as conversation cards: each direct reply, up to three of its replies, and one reply per level below that.",
          "Reaching **Loading 24 more replies…** at the bottom reveals the next ones without moving what you're reading.",
        ],
      },
      {
        id: "dig",
        title: "3. Dig into one comment",
        body: [
          "Click any comment card to open that comment as its own thread. Its parents come first, oldest at the top, and the pinned bar names whose comment you opened, for example **Reading @tamsin_k's comment**. Press **j** and **k** to move through the parents; **Enter** opens the selected one.",
        ],
        shot: { file: "thread-sticky.webp", alt: "The pinned bar while reading a comment's replies" },
      },
      {
        id: "keep",
        title: "4. Keep it for later",
        body: [
          "Click the bookmark on the card to put it in **Saved**, or right-click → **Save ▸** → **Save to ▸** to file it into a collection. See [Save posts into collections](/docs/save-to-collections/).",
        ],
      },
      {
        id: "reply",
        title: "5. Reply, and hear back",
        body: [
          "Signed in, type in the box under the main post and click **Reply**. The [Inbox](/docs/inbox/) watches your newest posts and collects the answers; a system notification arrives while you're in another app.",
        ],
      },
    ],
  },
  {
    slug: "find-a-job",
    kind: "learn",
    title: "Find a job",
    subtitle: "Search, filter, save and apply",
    icon: "nav-jobs",
    tone: "text-lagoon",
    group: "Learn",
    intro: "HackerNewt shows Hacker News job posts twice: as a full board in the middle and as a searchable list on the left. This lesson uses both.",
    hero: { file: "jobs.webp", alt: "The Jobs board: company logos, roles, tags and Apply buttons" },
    blocks: [
      {
        id: "board",
        title: "1. Browse the board",
        body: [
          "Press **6** (or click **Jobs** on the left). Each opening shows the company and its YC batch, the role in large type, and tags for remote or on-site, location, seniority and area. **New** marks posts from the last two days. See [Jobs board](/docs/jobs/).",
        ],
      },
      {
        id: "narrow",
        title: "2. Narrow it down",
        body: [
          "In the **Job board** on the left, type in **Search roles, companies, batches…** (every word must match), pick **Remote**, and click a role chip such as **Engineering**. Click the active chip again to clear it. See [Job board](/docs/job-board/).",
        ],
      },
      {
        id: "save",
        title: "3. Save the good ones",
        body: ["Click the bookmark on a job card on the left. **Saved** then shows only those. This list is separate from your collections and survives clearing the cache."],
      },
      {
        id: "apply",
        title: "4. Read and apply",
        body: [
          "Click a job to open its post on Hacker News inside the app. **Apply** opens the application link in your browser, or the HN post when the job has no link.",
        ],
      },
      {
        id: "batches",
        title: "Reading the batch chips",
        body: [
          "**YC W25** means Y Combinator's Winter 2025 batch. The chip's glyph is the season: a snowflake for Winter, a sprout for Spring, a sun for Summer, a leaf for Fall.",
        ],
      },
    ],
  },
];
