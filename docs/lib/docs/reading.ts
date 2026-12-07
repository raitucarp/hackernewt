import type { Control, DocPage } from "@/lib/types";

/** The parts every post card shares, wherever it appears. */
export const cardControls: Control[] = [
  { name: "The card", how: "Click", does: "Opens the thread. Right-click for the [item menu](/docs/menus/); j/k selection tints it with an ember edge." },
  { icon: "user", name: "Avatar", how: "Hover", does: "After a moment, a profile card with karma, submissions, join date and about. Click the avatar or the name in it to open the profile." },
  { name: "Author name", how: "Click", does: "Opens the author's profile." },
  { icon: "clock", name: "Time (“3h”)", how: "Hover", does: "Shows the full time, e.g. `2026-12-07 05:39 UTC`." },
  { icon: "globe", name: "Domain", how: "Click", does: "Opens the [site view](/docs/domains/): every story HN has from that site. Tooltip “More from {domain}”." },
  { icon: "copy", name: "#id", how: "Click", does: "Copies the item's number; a toast says “Copied ID …”." },
  { name: "Badge", does: "**Ask HN**, **Show HN**, **Launch HN**, **Job** or **Poll**, when it applies." },
  { name: "+N new", does: "On a story's title: how many comments arrived since you last opened it. Read stories have a dimmed title." },
  { name: "Show more / Show less", how: "Click", does: "Long bodies are clamped in feeds (7 lines, 5 on small cards); this expands them. Conversation cards and a thread's main post always show the full text." },
  { icon: "link", name: "Links in the text", how: "Hover", does: "A preview pops up: the linked page's card, or the HN story or comment itself. Click: HN item and user links open in the app, others in your browser." },
  { icon: "comment", name: "Reply count", how: "Click", does: "Opens the thread (“Open thread”). Stories count all comments, comments their direct replies." },
  { icon: "upvote", name: "Points", how: "Click", does: "Upvotes, or takes your vote back. Signed out, it opens Settings → Account (“Sign in to vote”)." },
  { icon: "external", name: "Open link", how: "Click", does: "Opens the article in your browser and marks the story read. Only on items with a link." },
  { icon: "bookmark", name: "Bookmark", how: "Click", does: "Saves to the **Saved** collection (“Saved”), or removes it from every collection when it's lit." },
  { icon: "copy", name: "Copy", how: "Click", does: "Copies the `news.ycombinator.com/item?id=…` link." },
  { icon: "globe", name: "Globe", how: "Click", does: "Opens the item on news.ycombinator.com in your browser." },
];

export const reading: DocPage[] = [
  {
    slug: "feeds",
    kind: "feature",
    title: "Feeds",
    subtitle: "Top, New, Best, Ask, Show, Jobs",
    icon: "nav-top",
    tone: "text-ember",
    group: "Reading",
    intro:
      "Six live story lists, 30 stories a page. In Top, New and Best, every story's top comments grow into reply chains laid out as a masonry, so you can follow the conversation without opening anything. Ask HN, Show HN and Jobs each open a board of their own.",
    hero: { file: "feed.webp", alt: "Top Stories with the first story's comments as reply chains in three columns" },
    blocks: [
      {
        id: "lists",
        title: "Choosing a feed",
        controls: [
          { icon: "nav-top", name: "Top Stories", how: "1", does: "“Trending now”: the front page." },
          { icon: "nav-new", name: "New Stories", how: "2", does: "“Fresh off the press”: newest submissions." },
          { icon: "nav-best", name: "Best Stories", how: "3", does: "“All-time favourites”." },
          { icon: "nav-ask", name: "Ask HN", how: "4", does: "“Questions to the community”. Opens the [Ask HN board](/docs/ask-hn/)." },
          { icon: "nav-show", name: "Show HN", how: "5", does: "“Things people built”. Opens the [Show HN board](/docs/show-hn/)." },
          { icon: "nav-jobs", name: "Jobs", how: "6", does: "“YC companies hiring”. Opens the [Jobs board](/docs/jobs/)." },
        ],
        tip: "The feed you came from stays highlighted while you read one of its threads. Clicking a feed starts a fresh back history.",
      },
      {
        id: "live",
        title: "Live rankings",
        body: [
          "The header shows the connection, e.g. **Live · 500 stories**, with a dot: green when live, amber while connecting, rose while reconnecting, teal when polling, grey when paused. Change it in [Data & sync](/docs/data/).",
          "At the top of a feed, new rankings apply at once. Scrolled down, they wait behind a **Rankings updated · show** pill, so nothing moves under you; click it to take the new order and jump to the first story.",
        ],
      },
      {
        id: "story",
        title: "A story card",
        body: ["Every story, comment and reply uses the same card, so these work everywhere: feeds, threads, profiles, sites, Saved, the Inbox and Live activity."],
        controls: cardControls,
      },
      {
        id: "comments",
        title: "Comments under each story",
        body: [
          "Below the story, **Top comments · {n} in thread** introduces its first comments (5 by default). Each grows into a reply chain: the comment, its first reply, that reply's first reply, up to the **Reply chain depth** (3), joined by a thread line like X. Deleted and dead replies are skipped.",
          "Chains and the link preview flow into columns (3 by default, fewer when the window is narrow). Each card goes into the shortest column, using its real height, so columns end level with no holes.",
        ],
        shot: { file: "feed.webp", alt: "Reply chains in three level columns", caption: "Reply chains and the link preview tile, laid out in columns." },
      },
      {
        id: "sticky",
        title: "The pinned story bar",
        body: ["Scroll more than a little way into a story's comments and a bar pins to the top with its title and **{points} points · {comments} comments · {domain}**."],
        shot: { file: "feed-sticky.webp", alt: "The pinned bar at the top of the feed while reading a story's comments" },
        controls: [
          { icon: "thread", name: "The bar", how: "Click", does: "Scrolls back to the top of that story." },
          { icon: "thread", name: "Open thread", how: "Click", does: "Opens the story's full thread." },
        ],
      },
      {
        id: "pages",
        title: "Pages",
        body: ["After the 30th story, a pager: arrows, one dot per page and **Page x of y**. **n** and **p** do the same from the keyboard. Changing page clears the selection."],
      },
      {
        id: "read",
        title: "What counts as read",
        body: ["Opening a story's thread, its link (button, preview or **o**) marks it read: its title dims, and next time **+N new** counts only the comments that came after."],
      },
    ],
  },
  {
    slug: "threads",
    kind: "feature",
    title: "Threads",
    subtitle: "A post, its parents and every reply",
    icon: "thread",
    tone: "text-ember",
    group: "Reading",
    intro:
      "A thread shows the post you opened with its parents above it, a reply box, and every direct reply as a **conversation card** in a masonry: the reply, up to three replies under it, and one reply per level below that.",
    hero: { file: "thread.webp", alt: "A thread with conversation cards in three columns" },
    blocks: [
      {
        id: "parents",
        title: "Parents and the main post",
        body: [
          "If you opened a comment, its parents (up to 16) come first, oldest at the top, each saying **Replying to @…**. Then the post itself in a framed card, never clamped. Opening a story's thread marks it read.",
        ],
      },
      {
        id: "pinned",
        title: "Pinned story bar",
        body: [
          "Scroll past the main post and a bar stays pinned at the top: the author's avatar, the story's title, and **by {author} · {n} points · {n} comments · {site} · {age}**. When you opened a comment, a second line says **Reading @{name}'s comment**.",
        ],
        shot: { file: "thread-sticky.webp", alt: "A thread scrolled into its replies, with the story pinned at the top" },
        controls: [{ icon: "upvote", name: "The pinned bar (“Top”)", how: "Click", does: "Scrolls back to the top of the thread." }],
      },
      {
        id: "reply-box",
        title: "Replying",
        controls: [
          { icon: "comment", name: "Sign in", how: "Click", does: "Signed out, the box reads “Sign in to Hacker News to reply and vote.”; this opens Settings → Account." },
          { icon: "send", name: "Post your reply → Reply", how: "Click", does: "Signed in: type (the box grows to 12 lines) and click **Reply**. It shows “Posting…”, then “Reply posted. It shows up here within a few seconds.” Errors appear in red." },
        ],
      },
      {
        id: "conversations",
        title: "Conversation cards",
        body: [
          "Under **{n} replies**, each direct reply is one card. Inside it, a rail runs down from the avatar with **1 reply** or **{n} replies**, then up to three of its replies, each continuing one reply per level (to the **Reply chain depth**), drawn flat and joined by a thread line.",
          "Cards drop into the shortest column by their real height, and the last few are arranged so the columns end level. Reaching **Loading 24 more replies…** reveals the next 24 without moving what you're reading.",
        ],
        shot: { file: "thread.webp", alt: "Conversation cards: a reply with its replies nested under a rail" },
        controls: cardControls.slice(0, 3),
      },
      {
        id: "keys",
        title: "Keyboard",
        controls: [
          { name: "j / ↓, k / ↑", how: "Key", does: "Move between the parents and the main post. The first press selects the main post." },
          { name: "Enter", how: "Key", does: "Opens the selected parent's thread, or the main post's link." },
          { name: "o", how: "Key", does: "Opens the main post's link (or its HN page) and marks it read." },
          { name: "Esc, Backspace, Alt+←", how: "Key", does: "Back." },
        ],
      },
    ],
  },
  {
    slug: "ask-hn",
    kind: "feature",
    title: "Ask HN board",
    subtitle: "Questions with votes and answers",
    icon: "nav-ask",
    tone: "text-amber",
    group: "Reading",
    intro:
      "**Ask HN** (key **4**) is laid out like a Q&A site: each question with its votes, answers and replies stacked on the left, then the question, the start of its text and who asked. The order is Hacker News's own ranking, and it updates live like any feed.",
    hero: { file: "ask.webp", alt: "The Ask HN board: questions with vote, answer and reply counts on the left" },
    blocks: [
      {
        id: "title",
        title: "The board's title",
        body: ["Above the first question: **Questions**, a line on how to read the board, and how many posts the list holds. The page header keeps the live status (**Live · {n} stories**) and the **Rankings updated · show** pill, as in every [feed](/docs/feeds/#live)."],
      },
      {
        id: "question",
        title: "A question",
        body: [
          "On the left: **{n} votes** (its points), **{n} answers** and **{n} replies**. Answers are the question's direct replies; replies count the whole discussion. With no answers the count is plain; with some it gets a green outline, and with ten or more the box is filled in green.",
          "On the right: the question without its “Ask HN:” prefix, the first two lines of its text, and under them the asker's face, name and karma with **asked {time} ago**.",
        ],
        controls: [
          { name: "The question", how: "Click", does: "Opens its thread." },
          { name: "The question", how: "Right-click", does: "The [item menu](/docs/menus/): copy, open on HN, save to a collection, view as JSON and more." },
          { icon: "user", name: "Asker's name", how: "Click", does: "Opens their profile." },
          { name: "j / k, Enter, o", how: "Key", does: "Select the next or previous question (tinted ember), open its thread, or open it on Hacker News." },
        ],
      },
      {
        id: "pages",
        title: "Pages",
        body: ["30 questions a page, with the same pager as the feeds (**n** and **p** from the keyboard). The rank and counts come straight from Hacker News; HackerNewt adds nothing to them."],
      },
    ],
  },
  {
    slug: "show-hn",
    kind: "feature",
    title: "Show HN board",
    subtitle: "Launches with a logo and an upvote box",
    icon: "rocket",
    tone: "text-rose",
    group: "Reading",
    intro:
      "**Show HN** (key **5**) is laid out like a launch board: each project with its rank, a logo, its name and tagline, where it lives and who made it, and on the right a comment box and a tall upvote box.",
    hero: { file: "show.webp", alt: "The Show HN board: ranked launches with logos, comment and upvote boxes" },
    blocks: [
      {
        id: "title",
        title: "The board's title",
        body: ["Above the first launch: **Launches**, a line on what the board is, and how many posts the list holds. Live status and the **Rankings updated · show** pill work as in every [feed](/docs/feeds/#live)."],
      },
      {
        id: "launch",
        title: "A launch",
        body: [
          "**{rank}.** and the product's name, then its tagline. Both come from the title: “Show HN: Driftwood – a local-first notes app” becomes **Driftwood** and “A local-first notes app”. When the title has no clear split, the whole title is the name. [How the boards read titles](/docs/reading-titles/) has the rules.",
          "The logo is the site's own icon. Text-only posts, and sites without an icon, get the name's first letter on a tile patterned from the name, so every launch looks different. Under the tagline: the site (or news.ycombinator.com for text posts), and the maker's face, name and karma with **launched {time} ago**.",
        ],
        controls: [
          { name: "The launch", how: "Click", does: "Opens its thread." },
          { name: "The launch", how: "Right-click", does: "The [item menu](/docs/menus/), including **Open article** to visit the project." },
          { icon: "user", name: "Maker's name", how: "Click", does: "Opens their profile." },
          { icon: "comment", name: "Comment box", how: "Click", does: "Opens the discussion (tooltip “Open the discussion”). Shows the number of comments." },
          { icon: "upvote", name: "Upvote box", how: "Click", does: "Signed in: upvotes, or takes your vote back (“Upvote” / “Take back your upvote”); it fills in once you've voted. Signed out: opens Settings → Account (“Sign in to vote”)." },
          { name: "j / k, Enter, o", how: "Key", does: "Select a launch, open its thread, or open its link." },
        ],
      },
    ],
  },
  {
    slug: "domains",
    kind: "feature",
    title: "Sites",
    subtitle: "Every story from one domain",
    icon: "globe",
    tone: "text-lagoon",
    group: "Reading",
    intro:
      "Click the domain on any story (or right-click → **More from this site**) to see every story Hacker News has from that site, like HN's own “from” page, as conversation cards.",
    hero: { file: "domain.webp", alt: "The site view for one domain, with its stories as cards" },
    blocks: [
      {
        id: "header",
        title: "The header",
        body: ["The site's icon and name, and how many stories HN has from it (“Looking for stories…” while the first page loads). Subdomains count too: `github.com` includes `gist.github.com`."],
        controls: [
          { icon: "external", name: "Open site", how: "Click", does: "Opens `https://{domain}/` in your browser." },
          { icon: "globe", name: "View on HN", how: "Click", does: "Opens `news.ycombinator.com/from?site={domain}`." },
          { name: "Newest", how: "Click", does: "Newest first (the default)." },
          { name: "Popular", how: "Click", does: "Most relevant and popular first. Switching reloads from the first page." },
        ],
      },
      {
        id: "stories",
        title: "Stories",
        body: ["Each story is a conversation card with its top replies under it, 30 a page."],
        controls: [
          { icon: "refresh", name: "Show more", how: "Click", does: "Loads the next 30." },
          { icon: "refresh", name: "Try again", how: "Click", does: "Shown with “Couldn't reach Hacker News search…”; retries the page that failed." },
        ],
      },
    ],
  },
  {
    slug: "search",
    kind: "feature",
    title: "Search",
    subtitle: "Every story and comment, as you type",
    icon: "search",
    tone: "text-ember",
    group: "Reading",
    intro: "The box in the title bar searches all of Hacker News, stories and comments, as you type. **Ctrl+K** (or **/** while reading) puts the cursor there.",
    hero: { file: "search.webp", alt: "Search results under the title bar" },
    blocks: [
      {
        id: "results",
        title: "Results",
        body: [
          "Results appear a quarter of a second after you stop typing: 24 at a time, with **{n} results · {ms} ms** on top. Each shows **Story** or **Comment**, the author, age and points, and an excerpt with your words highlighted. Comments also say which story they're on.",
        ],
        controls: [
          { name: "Top", how: "Click", does: "Best matches first (the default)." },
          { name: "Latest", how: "Click", does: "Newest first." },
          { icon: "thread", name: "A result", how: "Click", does: "Opens its thread; a comment opens focused on that comment." },
          { name: "Outside the list", how: "Click", does: "Closes it. Clicking back in the box reopens the last results; clearing the text closes them." },
        ],
      },
    ],
  },
];
