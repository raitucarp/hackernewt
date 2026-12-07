import type { Control, DocPage } from "@/lib/types";

/** The parts every post card shares, wherever it appears. */
export const cardControls: Control[] = [
  { name: "The card", how: "Click", does: "Opens the thread. Right-click it for the [item menu](/docs/menus/). When you select it with the **j** and **k** keys, it gets an orange edge." },
  { icon: "user", name: "Avatar", how: "Hover", does: "Rest the pointer on it for under half a second and a profile card appears: badges, karma, submissions, join date and about text. Click the avatar, or the name in the card, to open the profile." },
  { name: "Author name", how: "Click", does: "Opens the author's profile." },
  { icon: "clock", name: "Time (“3h”)", how: "Hover", does: "Shows the full time, e.g. `2026-12-07 05:39 UTC`." },
  { icon: "globe", name: "Domain", how: "Click", does: "Opens the [site view](/docs/domains/): every story HN has from that site. Its tooltip names the site, for example “More from fernhollow.dev”." },
  { icon: "copy", name: "#id", how: "Click", does: "Copies the item's number; a toast says “Copied ID …”." },
  { name: "Badge", does: "**Ask HN**, **Show HN**, **Launch HN**, **Job** or **Poll**, when it applies." },
  { name: "New-comments chip (“+3 new”)", does: "Appears beside a story's title when comments were posted since you last opened it. “+3 new” means three new comments. Stories you've already read have a dimmed title." },
  { name: "Show more / Show less", how: "Click", does: "In feeds, long text is cut off after 7 lines (5 on small cards). Click **Show more** to read the rest, and **Show less** to fold it again. Conversation cards and a thread's main post always show the full text." },
  { icon: "link", name: "Links in the text", how: "Hover", does: "A preview pops up: the linked page's card, or the Hacker News story or comment it points to. Clicking a link to a Hacker News item or user opens it in the app; other links open in your browser." },
  { icon: "comment", name: "Reply count", how: "Click", does: "Opens the thread (tooltip “Open thread”). On a story, the number counts every comment; on a comment, only its direct replies." },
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
      "Six live story lists, 30 stories a page. In Top, New and Best, every story's top comments grow into reply chains laid out in columns, so you can follow the conversation without opening anything. Ask HN, Show HN and Jobs each open a board of their own.",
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
          "Below the story, a line such as **Top comments · 42 in thread** (42 is the story's total number of comments) introduces its first 5 comments. Change how many in [Data & sync](/docs/data/). Each comment grows into a reply chain: the comment, its first reply, that reply's first reply, and so on, up to the **Reply chain depth** setting (3 by default). A vertical line joins the chain, as on X (Twitter). Deleted and flagged-dead replies are skipped.",
          "The chains and the story's link preview are laid out in columns: 3 by default, fewer when the window is too narrow. Each card goes into whichever column is shortest at that moment, using the card's real height, so the columns end at about the same level with no gaps.",
        ],
        shot: { file: "feed.webp", alt: "Reply chains in three level columns", caption: "Reply chains and the link preview tile, laid out in columns." },
      },
      {
        id: "sticky",
        title: "The pinned story bar",
        body: [
          "Keep scrolling down a story in a feed until its title has scrolled off the top. A bar then sticks to the top of the feed, so you still know which story the comments belong to. It shows the story's title and a line such as “742 points · 16 comments · driftwoodnotes.app”.",
          "The bar goes away when you scroll back up to the story, or on to the next story.",
        ],
        shot: { file: "feed-sticky.webp", alt: "The pinned bar at the top of the feed while reading a story's comments" },
        controls: [
          { icon: "thread", name: "The bar", how: "Click", does: "Scrolls back up to that story's title." },
          { icon: "thread", name: "Open thread", how: "Click", does: "Opens the story's full thread." },
        ],
      },
      {
        id: "pages",
        title: "Pages",
        body: ["A feed shows 30 stories per page. Below the 30th story is a pager: back and forward arrows, one dot per page, and a label such as **Page 2 of 17**. Click a dot or an arrow to change page, or press **n** for the next page and **p** for the previous one. Changing page also clears the story you selected with the keyboard."],
      },
      {
        id: "read",
        title: "What counts as read",
        body: ["A story counts as read once you open its thread, or open its link with the **Open link** button, its link preview or the **o** key. Its title then dims. The next time you see it, a chip such as **+3 new** counts only the comments posted since then."],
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
      "A thread shows the post you opened with its parents above it, a reply box, and every direct reply as a **conversation card**, laid out in columns: the reply, up to three replies under it, and one reply per level below that.",
    hero: { file: "thread.webp", alt: "A thread with conversation cards in three columns" },
    blocks: [
      {
        id: "parents",
        title: "Parents and the main post",
        body: [
          "If you opened a comment rather than a story, the comments it answers come first (up to 16 of them), oldest at the top. Each says who it replies to, for example **Replying to @mirelle**. Then comes the post you opened, in a framed card that always shows its full text. Opening a story's thread marks the story as read.",
        ],
      },
      {
        id: "pinned",
        title: "Pinned story bar",
        body: [
          "Scroll down until the post you opened has moved out of view, and a bar sticks to the top of the thread. It shows the story author's avatar, the story's title, and a line such as “by mirelle · 742 points · 16 comments · driftwoodnotes.app · 6h”.",
          "If you opened a comment rather than the story, the bar still shows the story it belongs to, plus a second line saying whose comment you are reading, for example “Reading @tamsin_k's comment”.",
        ],
        shot: { file: "thread-sticky.webp", alt: "A thread scrolled into its replies, with the story pinned at the top" },
        controls: [{ icon: "upvote", name: "The pinned bar (marked “Top” on the right)", how: "Click", does: "Scrolls back to the top of the thread." }],
      },
      {
        id: "reply-box",
        title: "Replying",
        controls: [
          { icon: "comment", name: "Sign in", how: "Click", does: "Signed out, the box reads “Sign in to Hacker News to reply and vote.”; this opens Settings → Account." },
          { icon: "send", name: "Post your reply → Reply", how: "Click", does: "Signed in: type your reply (the box grows up to 12 lines tall) and click **Reply**. The box shows “Posting…”, then “Reply posted. It shows up here within a few seconds.” If posting fails, the reason appears in red under the box." },
        ],
      },
      {
        id: "conversations",
        title: "Conversation cards",
        body: [
          "Under a heading such as **16 replies**, each direct reply to the post gets one card. Inside the card, a line runs down from the reply's avatar, labelled with its own reply count (for example **3 replies**). Under it come up to three of its replies. Each of those continues with its first reply, one per level, down to the **Reply chain depth** setting. All of them are drawn at the same indent and joined by the line.",
          "Each card goes into whichever column is shortest, by the card's real height, and the last few are arranged so the columns end at about the same level. A long thread shows 24 replies at first. Scroll to the end and **Loading 24 more replies…** appears while the next 24 load, without moving what you're reading.",
        ],
        shot: { file: "thread.webp", alt: "Conversation cards: a reply with its replies nested under a rail" },
        controls: cardControls.slice(0, 3),
      },
      {
        id: "keys",
        title: "Keyboard",
        controls: [
          { name: "j / ↓, k / ↑", how: "Key", does: "Move the selection between the comments above the post and the post itself. The first press selects the post you opened." },
          { name: "Enter", how: "Key", does: "On a comment above the post, opens that comment's thread. On the post you opened, opens its link." },
          { name: "o", how: "Key", does: "Opens the post's link in your browser (or its Hacker News page, if it has no link) and marks it read." },
          { name: "Esc, Backspace, Alt+←", how: "Key", does: "Goes back to where you were before." },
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
        body: ["Above the first question is the board's title, **Questions**, with one line on how to read the board and, on the right, how many posts the list holds (for example **5 posts**). The page header keeps the live status, such as **Live · 5 stories**, and the **Rankings updated · show** pill, as in every [feed](/docs/feeds/#live)."],
      },
      {
        id: "question",
        title: "A question",
        body: [
          "On the left are three counts, for example **388 votes**, **4 answers** and **6 replies**. Votes are the question's points. Answers are the replies made directly to the question; replies count every comment in the discussion. With no answers, the answer count is plain text. With one to nine answers it gets a green outline, and with ten or more the box is filled in green.",
          "On the right is the question without its “Ask HN:” prefix, the first two lines of its text, and under them who asked: their face, name and karma, then how long ago, for example “quietlamp 8k asked 5h ago”.",
        ],
        controls: [
          { name: "The question", how: "Click", does: "Opens its thread." },
          { name: "The question", how: "Right-click", does: "The [item menu](/docs/menus/): copy, open on HN, save to a collection, view as JSON and more." },
          { icon: "user", name: "Asker's name", how: "Click", does: "Opens their profile." },
          { name: "j / k, Enter, o", how: "Key", does: "**j** and **k** select the next or previous question (it gets an orange tint). **Enter** opens its thread. **o** opens it on Hacker News." },
        ],
      },
      {
        id: "pages",
        title: "Pages",
        body: ["30 questions per page, with the same pager as the feeds: click a dot or an arrow, or press **n** for the next page and **p** for the previous one. The order and the counts come straight from Hacker News; HackerNewt doesn't change them."],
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
        body: ["Above the first launch is the board's title, **Launches**, with one line on what the board is and, on the right, how many posts the list holds (for example **6 posts**). The live status and the **Rankings updated · show** pill work as in every [feed](/docs/feeds/#live)."],
      },
      {
        id: "launch",
        title: "A launch",
        body: [
          "Each launch starts with its rank (**1.**, **2.**, and so on), the product's name, and its tagline underneath. Both come from the post's title: “Show HN: Driftwood – a local-first notes app” becomes the name **Driftwood** and the tagline “A local-first notes app”. When the title has no clear split, the whole title becomes the name. [How the boards read titles](/docs/reading-titles/) has the rules.",
          "The logo is the site's own icon. Posts without a link, and sites without an icon, get the name's first letter on a coloured, patterned tile; the colours and pattern come from the name, so each launch looks different. Under the tagline are the site (news.ycombinator.com for posts without a link), and the maker's face, name and karma with how long ago it was posted, for example “mirelle 8.4k launched 6h ago”.",
        ],
        controls: [
          { name: "The launch", how: "Click", does: "Opens its thread." },
          { name: "The launch", how: "Right-click", does: "The [item menu](/docs/menus/), including **Open article** to visit the project." },
          { icon: "user", name: "Maker's name", how: "Click", does: "Opens their profile." },
          { icon: "comment", name: "Comment box", how: "Click", does: "Opens the discussion (tooltip “Open the discussion”). Shows the number of comments." },
          { icon: "upvote", name: "Upvote box", how: "Click", does: "Signed in: upvotes, or takes your vote back (“Upvote” / “Take back your upvote”); it fills in once you've voted. Signed out: opens Settings → Account (“Sign in to vote”)." },
          { name: "j / k, Enter, o", how: "Key", does: "**j** and **k** select the next or previous launch. **Enter** opens its thread. **o** opens the project's link in your browser." },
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
        body: ["The site's icon and name, and how many stories Hacker News has from it, for example “214 stories on Hacker News”. While the first page loads it says “Looking for stories…”. Subdomains count too: `github.com` includes `gist.github.com`."],
        controls: [
          { icon: "external", name: "Open site", how: "Click", does: "Opens the site's home page in your browser, for example `https://fernhollow.dev/`." },
          { icon: "globe", name: "View on HN", how: "Click", does: "Opens the site's page on Hacker News, for example `news.ycombinator.com/from?site=fernhollow.dev`." },
          { name: "Newest", how: "Click", does: "Newest first (the default)." },
          { name: "Popular", how: "Click", does: "Most relevant and popular first. Switching reloads from the first page." },
        ],
      },
      {
        id: "stories",
        title: "Stories",
        body: ["Each story is a conversation card with its top replies under it, 30 stories at a time."],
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
          "Results appear a quarter of a second after you stop typing, 24 at a time. A line on top says how many matched and how long the search took, for example **1.2k results · 18 ms**. Each result is labelled **Story** or **Comment** and shows the author, how long ago it was posted, its points, and a short excerpt with your words highlighted. Comments also say which story they're on.",
        ],
        controls: [
          { name: "Top", how: "Click", does: "Best matches first (the default)." },
          { name: "Latest", how: "Click", does: "Newest first." },
          { icon: "thread", name: "A result", how: "Click", does: "Opens its thread; a comment opens focused on that comment." },
          { name: "Outside the list", how: "Click", does: "Closes the results. Click back in the search box to reopen the last results; clear the text to close them for good." },
        ],
      },
    ],
  },
];
