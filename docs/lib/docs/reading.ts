import type { Control, DocPage } from "@/lib/types";

/** The parts every post card shares, wherever it appears. */
export const cardControls: Control[] = [
  { name: "The card", how: "Click", does: "Opens the thread. Right-click it for the [item menu](/docs/menus/). When you select it with the **j** and **k** keys, it gets an orange edge." },
  { icon: "user", name: "Avatar", how: "Hover", does: "Rest the pointer on it for under half a second and a profile card appears: badges, karma, submissions, join date and about text. Click the avatar, or the name in the card, to open the profile." },
  { name: "Author name", how: "Click  Hover", does: "Click to open the author's profile. Rest the pointer on it and the same profile card as the avatar's appears, with a **Follow** button." },
  { icon: "clock", name: "Time (“3h”)", how: "Hover", does: "Shows the full date and time on your computer's clock, e.g. “Monday, December 7, 2026 at 12:39”. Every relative time in HackerNewt does this." },
  { icon: "globe", name: "Domain", how: "Click", does: "Opens the [site view](/docs/domains/): every story HN has from that site. Its tooltip names the site, for example “More from fernhollow.dev”." },
  { icon: "copy", name: "#id", how: "Click", does: "Copies the item's number; a toast says “Copied ID …”." },
  { name: "Badge", does: "**Ask HN**, **Show HN**, **Launch HN**, **Job** or **Poll**, when it applies." },
  { name: "New-comments chip (“+3 new”)", does: "Appears beside a story's title when comments were posted since you last opened it. “+3 new” means three new comments. Stories you've already read have a dimmed title." },
  { name: "Show more / Show less", how: "Click", does: "In feeds, long text is cut off after 7 lines (5 on small cards). Click **Show more** to read the rest, and **Show less** to fold it again. Conversation cards and a thread's main post always show the full text." },
  { icon: "link", name: "Links in the text", how: "Hover", does: "A preview pops up: the linked page's card, or the Hacker News story or comment it points to. Clicking a link to a Hacker News item or user opens it in the app; other links open in your browser." },
  { icon: "comment", name: "Reply count", how: "Click", does: "Opens the thread (tooltip “Open thread”). On a story, the number counts every comment; on a comment, only its direct replies." },
  { icon: "upvote", name: "Points", how: "Click", does: "Upvotes, or takes your vote back; the arrow lights and the number goes up at once. If Hacker News refuses, both go back and a message says why, with a **Sign in** button when your session has expired. Signed out, it opens Settings → Account (“Sign in to vote”)." },
  { icon: "external", name: "Open link", how: "Click", does: "Opens the article in your browser and marks the story read. Only on items with a link." },
  { icon: "bookmark", name: "Bookmark", how: "Click", does: "Saves to the **Saved** collection (“Saved”), or removes it from every collection when it's lit. Removing shows a message with **Undo**, which puts it back in the same collections with its note." },
  { icon: "eye", name: "Eye", how: "Click", does: "Stories and polls only: [watches](/docs/watching/) the story for new comments (“Watch for new comments”), or stops when it's lit (“Stop watching”)." },
  { icon: "copy", name: "Copy", how: "Click", does: "Copies the `news.ycombinator.com/item?id=…` link." },
  { icon: "globe", name: "Globe", how: "Click", does: "Opens the item on news.ycombinator.com in your browser." },
  { icon: "trend", name: "Trend line and “+28”", how: "Hover", does: "At the right end of a story's buttons: a small orange line of its points since it was posted, and how many it gained in the last hour. Hover for the exact change. See [Score trends](/docs/score-trends/)." },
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
          { icon: "trend", name: "Rising", how: "7", does: "“Climbing fastest right now”: the stories that gained the most points in the last hour. See [Rising](/docs/rising/)." },
          { icon: "news", name: "Daily digest", how: "Click", does: "“Top stories you missed”: the last day's top stories you haven't opened. See [Daily digest](/docs/digest/)." },
          { icon: "eye", name: "Watching", how: "8", does: "“Stories you watch”: new comments on the stories you watch. See [Watching](/docs/watching/)." },
          { icon: "calendar", name: "Past", how: "Click", does: "“Front pages of days gone by”. See [Past front pages](/docs/past/)." },
          { icon: "briefcase", name: "Who is hiring", how: "Click", does: "“This month's job postings”. See [Who is hiring](/docs/who-is-hiring/)." },
          { icon: "dice", name: "Surprise me", how: "Click", does: "The dice in the **Discover** header: opens a good story you haven't read, picked at random from the stories loaded so far. See [below](#surprise)." },
          { icon: "funnel", name: "YOUR FEEDS", how: "Click", does: "Feeds you saved, narrowed to your words, under the feeds. Each row says what it narrows, for example **Top Stories · rust, sqlite · 100+ points**. See [Your own feeds](/docs/custom-feeds/)." },
        ],
        tip: "The feed you came from stays highlighted while you read one of its threads. Clicking a feed starts a fresh back history. Drag the rows into your own order, or hide some: see [Arranging the left panel](/docs/appearance/#left-panel).",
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
        body: ["Every story, comment and reply uses the same card, so these work everywhere: feeds, threads, profiles, sites, Saved, Watching, the Inbox and Live activity."],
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
      {
        id: "hide-read",
        title: "Hide read stories",
        body: [
          "**Hide read** in a feed's header takes the stories you've [read](#read) off the page, so only new ones are left. While it's on, the button is outlined and says how many it hides on this page, for example **1 read hidden**, and the arrow keys skip them. It works the same in every feed, Ask HN, Show HN and Jobs included, and stays on until you click it again, even after you close HackerNewt.",
          "The story you selected with the keyboard stays where it is even once it's read, so pressing **o** on it doesn't pull it from under you; it's hidden the next time the page is drawn without it selected.",
        ],
        shot: { file: "feed-hide-read.webp", alt: "The Ask HN board with “1 read hidden” in its header and four questions; the one already read is left out" },
        controls: [
          { icon: "eye", name: "Hide read / … read hidden", how: "Click", does: "Hides read stories, or shows them again." },
        ],
      },
      {
        id: "only-new",
        title: "Only new to this feed",
        body: [
          "The feeds share many stories: a hit on Top is usually on Best too. Turn on **Only new to this feed** in **Settings → Data & sync** and a feed leaves out the stories another feed showed you first, so moving from Top to Best shows only what you haven't seen yet. Stories count as shown once a feed's page has drawn them, until you quit.",
          "When that leaves a page empty, the [card in its place](#all-hidden) counts them, for example **5 seen in another feed**, and **Show them here too** turns the setting off.",
        ],
        shot: { file: "feed-seen.webp", alt: "Best Stories opened after Top Stories with Only new to this feed on: the stories Top already showed are left out" },
        controls: [
          { icon: "eye-off", name: "Only new to this feed", how: "Click", does: "The switch in **Settings → Data & sync → Reading**. Off by default." },
          { icon: "swap", name: "Show them here too", how: "Click", does: "On the card for an empty page: turns **Only new to this feed** off." },
        ],
      },
      {
        id: "mark-read",
        title: "Mark a feed as read",
        body: [
          "Caught up? On a feed, open the [command palette](/docs/command-palette/) (**Ctrl K**), type **mark** and pick **Mark Top Stories as read** (or the feed you're on). Every story loaded in that feed then counts as [read](#read): titles dim, and with [Hide read](#hide-read) on the page empties until new stories arrive. A message at the bottom says how many stories it marked; its **Undo** button puts back what you had read before.",
        ],
        shot: { file: "palette-mark-read.webp", alt: "The command palette over Ask HN with “mark” typed and Mark Ask HN as read at the top" },
        controls: [
          { icon: "check", name: "Mark … as read", how: "Command palette", does: "Marks every loaded story in this feed read. Shown only on a feed." },
        ],
      },
      {
        id: "surprise",
        title: "Surprise me",
        body: [
          "Can't choose? The dice at the top of the left panel opens a story for you: one you haven't opened, picked at random from the sixty with the most points among the stories loaded so far, and at least 50 of them. Muted stories and job posts never come up. Each click picks again. When you've read them all, a message says so; open a feed to load more.",
        ],
        shot: { file: "surprise.webp", alt: "The pointer on the dice in the Discover header, with the tooltip “Surprise me: a good story you haven't read”" },
        controls: [{ icon: "dice", name: "Surprise me", how: "Click", does: "Opens the story's thread; **Back** returns." }],
      },
      {
        id: "min-points",
        title: "Minimum points",
        body: [
          "To see only the stories people are voting for, pick a floor from **Any points** in a feed's header: **10+**, **50+**, **100+**, **250+** or **500+ points**. Stories under it leave the page and the arrow keys skip them; the button turns orange and says how many it hides, for example **500+ points · 16 hidden**. Each feed keeps its own floor, so New can show everything while Top shows only 100+, and HackerNewt remembers them. Pick **Any points** to show every story again.",
        ],
        shot: { file: "feed-min-points.webp", alt: "Top Stories with the Any points menu open: Any points, 10+, 50+, 100+, 250+ and 500+ points" },
        controls: [
          { icon: "trend", name: "Any points / 100+ points · N hidden", how: "Click", does: "Opens the menu of floors; the one in use is ticked." },
        ],
      },
      {
        id: "age",
        title: "Story age",
        body: [
          "Next to it, **Any age** keeps a feed to recent stories: **Past 6 hours**, **Past day**, **Past 3 days** or **Past week**. Older stories leave the page and the arrow keys skip them, and the button turns orange and counts them, for example **Past day · 4 hidden**. Like the points floor, each feed keeps its own, so Best can show the past week while New shows everything. Pick **Any age** to show them all again.",
        ],
        shot: { file: "feed-age.webp", alt: "Top Stories with the Any age menu open: Any age, Past 6 hours, Past day, Past 3 days and Past week" },
        controls: [{ icon: "clock", name: "Any age / Past day · N hidden", how: "Click", does: "Opens the menu of ages; the one in use is ticked." }],
      },
      {
        id: "all-hidden",
        title: "When every story is hidden",
        body: [
          "If [Hide read](#hide-read), a [points floor](#min-points), a [story age](#age), [Only new to this feed](#only-new) or your [mutes](/docs/mute-highlight/) leave nothing on a page, a card says so instead of a blank page, for example **All 5 stories on this page are hidden** over **5 under 500 points**. Its buttons undo whichever of those is hiding them.",
        ],
        shot: { file: "feed-all-hidden.webp", alt: "Ask HN with 500+ points chosen: All 5 stories on this page are hidden, 5 under 500 points, and a Show every story button" },
        controls: [
          { icon: "eye-on", name: "Show read stories", how: "Click", does: "Turns Hide read off." },
          { icon: "trend", name: "Show every story", how: "Click", does: "Sets this feed back to Any points." },
          { icon: "clock", name: "Show any age", how: "Click", does: "Sets this feed back to Any age, when stories were too old (“3 older than a day”)." },
          { icon: "swap", name: "Show them here too", how: "Click", does: "Turns [Only new to this feed](#only-new) off, when another feed showed them first (“5 seen in another feed”)." },
          { icon: "shield", name: "Open filters", how: "Click", does: "Opens Settings → Mute & highlight." },
          { icon: "chevron-right", name: "Next page", how: "Click", does: "When the feed has more pages." },
        ],
      },
      {
        id: "compact",
        title: "Compact feeds",
        body: [
          "To scan many stories at once, click **Compact** in a feed's header. Each story becomes one line, numbered by its rank: its title and site, then its points, comments, author and age, without the card, link preview or comments under it. Stories you've [read](#read) show dimmed. Click a line to open its thread; **j**, **k** and **Enter** work as before. Rest the pointer on a title to preview the story ([below](#preview)).",
          "The button turns orange while it's on; click it again for cards. HackerNewt remembers the choice for every feed. The Ask, Show and Jobs boards keep their own layout.",
        ],
        shot: { file: "feed-compact.webp", alt: "Top Stories in compact mode: numbered one-line stories with their sites, points, comments, authors and ages" },
        controls: [
          { icon: "type", name: "Compact", how: "Click", does: "One line per story, or cards again." },
          { name: "A story's line", how: "Click", does: "Opens its thread. Right-click it for the [item menu](/docs/menus/)." },
          { name: "Title", how: "Hover", does: "Previews the story. See [Story previews](#preview)." },
          { icon: "globe", name: "Site", how: "Click", does: "Opens the [site view](/docs/domains/)." },
          { icon: "flame", name: "Heated", how: "Hover", does: "Beside the site on an argument. See [Story marks](#marks)." },
        ],
      },
      {
        id: "preview",
        title: "Story previews",
        body: [
          "In a compact feed the card's picture and description are gone, so resting the pointer on a title brings them back: a card beside it with the article's picture, site, whole title and description, the way the page itself describes it. For a story with no link, such as an Ask HN, it shows the post and its text instead. Move away and it goes.",
        ],
        shot: { file: "feed-compact-peek.webp", alt: "A compact Top Stories feed with the pointer on the build cache story: a card beside it with the “40x faster builds” picture, fernhollow.dev and the article's description" },
        controls: [
          { name: "Title", how: "Hover", does: "Shows the preview. It's the same card links in comments show." },
        ],
      },
      {
        id: "marks",
        title: "Story marks",
        body: [
          "Next to a story's id, small tags say what to expect before you open it. **N min read** (a clock) is the article's length, at about 230 words a minute, once HackerNewt has looked at the page for its [preview](/docs/links/); it shows for articles of 200 words or more. **Heated** (a red flame) marks a story with at least 40 comments and more comments than points by a quarter or more: comments far outrunning points usually mean an argument.",
        ],
        shot: { file: "thread-heated.webp", alt: "The server-rendered HTML story with a red Heated chip beside its id: 412 comments on 301 points" },
        controls: [
          { icon: "clock", name: "N min read", how: "Look", does: "How long the article takes to read. Shown on cards and story pages." },
          { icon: "flame", name: "Heated", how: "Hover", does: "Says why, for example “Heated: 412 comments on 301 points.” On cards, story pages and compact lines." },
        ],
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
          "If Hacker News sends nothing back for the post, because it was removed or the link is wrong, the thread says **Post #… couldn't be loaded** instead of loading forever.",
        ],
        controls: [
          { icon: "refresh", name: "Try again", how: "Click", does: "Asks Hacker News for the post again." },
          { icon: "external", name: "Open on Hacker News", how: "Click", does: "Opens the post's page in your browser." },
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
        id: "poll",
        title: "Polls",
        body: [
          "A poll lists its options under the question, each with a bar, its share of the votes and its points, for example **Plain text or Markdown files · 39% · 412 points**. The card's header counts them, for example **5 options · 1.1k votes**.",
          "Signed in, the arrow beside an option votes for it, and clicking it again takes the vote back: the arrow lights and the numbers move at once. If Hacker News refuses, both go back and a message says why.",
        ],
        shot: { file: "poll.webp", alt: "A poll, “Where do you keep your notes?”: five options with bars, from Plain text or Markdown files at 39% and 412 points to Paper notebook at 8%, each with a vote arrow" },
        controls: [
          { icon: "upvote", name: "Arrow beside an option", how: "Click", does: "Votes for that option, or takes your vote back. Signed out, it opens Settings → Account." },
        ],
      },
      {
        id: "resume",
        title: "Resume where you stopped",
        body: [
          "A thread remembers how far into its replies you read, and how many replies were showing. Open it again later and an orange pill at the top offers to take you back, for example **Resume where you stopped · 2h ago**. Scroll down yourself and the pill goes away; nothing moves unless you ask.",
          "Only places worth going back to are kept: a little way past the post, not the first screen. The 300 threads you read last are remembered, on this computer only.",
        ],
        shot: { file: "resume.webp", alt: "A thread with an orange “Resume where you stopped · 2h ago” pill at the top, over the Driftwood post" },
        controls: [
          { icon: "resume", name: "Resume where you stopped", how: "Click", does: "Shows the replies that were showing then and scrolls to where you were." },
          { icon: "close", name: "×  on the pill", how: "Click", does: "Dismisses it; the thread stays at the top." },
        ],
      },
      {
        id: "remind",
        title: "Remind me about a thread",
        body: [
          "Not the moment for a long thread? **Remind me** in its header (a bell) brings it back later. Pick a time and a message says so, for example **I'll remind you tomorrow at 09:00**. When the time comes, a notification names the thread (a message in the corner while HackerNewt is in front), and clicking it opens the thread. A reminder that came due while HackerNewt was closed comes when it starts.",
          "While one is set, the button says when, for example **Reminder 15:30** or **Reminder tomorrow 09:00**, and its menu can change or cancel it.",
        ],
        shot: { file: "remind.webp", alt: "The Driftwood thread with the Remind me menu open: In 1 hour, In 3 hours, Tomorrow morning, 09:00 and In a week, 09:00" },
        controls: [
          { icon: "bell", name: "Remind me", how: "Click", does: "A menu of times: **In 1 hour**, **In 3 hours**, **This evening, 19:00** (before 18:00 only), **Tomorrow morning, 09:00** and **In a week, 09:00**, on your computer's clock." },
          { icon: "close", name: "Cancel the reminder", how: "Click", does: "In the menu while one is set. The message says **Reminder cancelled**." },
        ],
        tip: "Reminders are kept on this computer and live through restarts. [Quiet hours](/docs/account/#quiet-hours) hold their notifications like any other.",
      },
      {
        id: "reply-to",
        title: "What a reply answers",
        body: [
          "A comment shown on its own, in Live activity, the Inbox, a profile or search results, says who it answers, for example **Replying to @ferro**. Rest the pointer on it to read the comment or post it answers in a card, without leaving the page; click it to open that one.",
        ],
        shot: { file: "reply-parent.webp", alt: "Live activity with the pointer on “Replying to @ferro” under oskarv's comment, and a card showing ferro's poll “Where do you keep your notes?”" },
        controls: [
          { icon: "comment", name: "Replying to @name", how: "Hover", does: "Shows the comment or post it answers." },
          { icon: "comment", name: "Replying to @name", how: "Click", does: "Opens that comment's thread, or the story." },
        ],
      },
      {
        id: "reply-box",
        title: "Replying",
        body: [
          "What you type is kept: leave the thread and come back, and your unsent reply is still in the box (until HackerNewt closes). **Ctrl Enter** sends it, as **Reply** does; the line under the box says so until there's news.",
        ],
        controls: [
          { icon: "comment", name: "Sign in", how: "Click", does: "Signed out, the box reads “Sign in to Hacker News to reply and vote.”; this opens Settings → Account." },
          { icon: "keyboard", name: "Shift+R", how: "Key", does: "While reading: reply to the selected story or comment. Its thread opens on it (or stays, when it's the post on screen), the box comes into view and the cursor goes in it. Signed out, a message says to sign in first." },
          { icon: "send", name: "Post your reply → Reply", how: "Click", does: "Signed in: type your reply (the box grows up to 12 lines tall) and click **Reply**. The box shows “Posting…”, then “Reply posted. It shows up here within a few seconds.” If posting fails, the reason appears in red under the box." },
        ],
      },
      {
        id: "formatting",
        title: "Formatting help",
        body: [
          "Hacker News formats a few things in comments, and the line under the box says how: **\\*italics\\* · two spaces before a line for code**. As soon as what you type uses either (or holds a link or a blank line between paragraphs), a **Preview: how it will look** box under it shows the reply as it will appear, with links, italics and code.",
        ],
        shot: { file: "reply-preview.webp", alt: "Replying to the Pebble story: the box holds “Does it work with *async* code?” and an indented command, and the preview under it shows async in italics and the command as code" },
        controls: [
          { name: "*text*", how: "Type", does: "Italics. Asterisks that don't pair up stay as they are." },
          { icon: "code", name: "Two spaces before a line", how: "Type", does: "That line is code, in a monospace font, kept as typed." },
          { icon: "link", name: "A web address", how: "Type", does: "Becomes a link." },
        ],
      },
      {
        id: "conversations",
        title: "Conversation cards",
        body: [
          "Under a heading such as **16 replies**, with a **Find in thread** button at its right, each direct reply to the post gets one card. Inside the card, under the reply and a thin line labelled with its own reply count (for example **3 replies**), come up to three of its replies. Each of those continues with its first reply, one per level, down to the **Reply chain depth** setting. Everything sits flat in the one card, at the same left edge as the reply, with no indent or box within the box: a line joins each chain's avatars, and a thin rule separates one chain from the next. Stories in Top, Rising, Saved and the other boards show their replies the same way.",
          "Each card goes into whichever column is shortest, by the card's real height, and the last few (never the first row) are arranged so the columns end at about the same level. A long thread shows 24 replies at first. Scroll to the end and **Loading 24 more replies…** appears while the next 24 load, without moving what you're reading.",
        ],
        shot: { file: "thread-sticky.webp", alt: "Conversation cards: each reply with its replies flat under it, at the same left edge, joined by a line" },
        controls: cardControls.slice(0, 3),
      },
      {
        id: "pictures",
        title: "Pictures in comments",
        body: [
          "A comment that links to an image (a link ending in .png, .jpg, .gif or .webp, or one on i.imgur.com) shows it under its text, and a YouTube link shows the video's thumbnail with a play button. Up to three per comment, labelled with the site or **YouTube**. An image that can't be loaded leaves its link as it was.",
          "Pictures show on full comment cards (threads, reply chains, the Inbox), not on one-line cards such as Live activity. They come from the sites the links point to; turn them off with **Pictures in comments** in [Data & sync](/docs/data/#reading).",
        ],
        shot: { file: "comment-media.webp", alt: "A reply on the notes poll: “Folders of Markdown. My setup, for the curious: screenshot”, with the screenshot shown under it, and a YouTube link shown as a card with a play button" },
        controls: [
          { icon: "play", name: "A picture or video", how: "Click", does: "Opens its link in your browser." },
        ],
      },
      {
        id: "code",
        title: "Copying code",
        body: ["Every block of code in a post or comment has a **Copy** button in its corner, so a command or a config doesn't need selecting by hand. A message says **Copied code**."],
        shot: { file: "code-copy.webp", alt: "A comment in the SQLite thread with three PRAGMA lines in a code block and a Copy button at its top right" },
        controls: [{ icon: "copy", name: "Copy", how: "Click", does: "Puts the whole block on the clipboard (tooltip “Copy this code”)." }],
      },
      {
        id: "collapse",
        title: "Collapsing replies",
        body: [
          "To skim a long thread, click **Collapse replies** beside **Find in thread**, or press **c**. Each direct reply then shows on its own card, without the replies under it, so far more of the thread fits on screen. The button turns orange and reads **Expand replies**; click it or press **c** again for the conversations. HackerNewt remembers the choice for every thread.",
        ],
        shot: { file: "thread-collapse.webp", alt: "A thread with its six direct replies collapsed into short cards, and the orange Expand replies button" },
        controls: [
          { icon: "minus", name: "Collapse replies", how: "Click  C", does: "Shows each direct reply alone. A message at the bottom says **Replies collapsed: direct replies only**." },
          { icon: "plus", name: "Expand replies", how: "Click  C", does: "Shows the replies under each one again." },
        ],
      },
      {
        id: "every",
        title: "Every reply, flat",
        body: [
          "A conversation card shows a reply chain: the reply, the best answer to it, the answer to that. Side answers stay folded behind **N replies**. To see all of them without opening each, click **Show every reply** beside **Collapse replies**. Each card then holds its whole conversation, every reply in thread order, the deeper ones indented with a line back to the one they answer, so nothing waits behind a count.",
          "The button turns orange and reads **Every reply**; click it again for reply chains. A very large conversation lists its first 120 replies; open the thread's [Find](#find) or a reply's own page for the rest. HackerNewt remembers the choice for every thread.",
        ],
        shot: { file: "thread-every.webp", alt: "The Driftwood thread with Every reply on: brannoch's card with both replies under it in thread order, mirelle's and brannoch's, each with a line to the comment it answers" },
        controls: [
          { icon: "thread", name: "Show every reply", how: "Click", does: "Every reply of each conversation, flat; the message says **Showing every reply, flat**." },
          { icon: "thread", name: "Every reply", how: "Click", does: "Back to reply chains; the message says **Showing reply chains**." },
        ],
      },
      {
        id: "order",
        title: "Newest replies first",
        body: [
          "Replies come in Hacker News's order, best first. To follow a lively thread as it grows, click **Newest first** beside **Collapse replies**: the newest replies then come first, in the first row of cards and down from there. The button turns orange; click it again for Hacker News's order. A message says which order you're in, and HackerNewt remembers the choice for every thread.",
        ],
        shot: { file: "thread-newest.webp", alt: "A thread with Newest first on: the replies from 52 seconds, 1 hour and 3 hours ago across the first row" },
        controls: [
          { icon: "clock", name: "Newest first", how: "Click", does: "Newest replies first, or Hacker News's order again." },
        ],
      },
      {
        id: "poster",
        title: "The poster's comments",
        body: [
          "Whoever posted the story wears an **OP** tag on every comment they write in its thread, on the conversation cards and in the feed's comment previews alike. To read only what they said, click **Poster's comments** beside **Collapse replies**. HackerNewt loads the whole thread and lists each of their comments with the one it answers above it, which is the quickest way through an Ask HN or a Show HN where the author replies to questions.",
          "The bar at the top says whose comments they are and which one you're on; **↑** and **↓** step through them, and **×** or **Esc** goes back to the thread.",
        ],
        shot: { file: "thread-poster.webp", alt: "Five comments by the poster of a Show HN, each under the question it answers" },
        controls: [
          { icon: "user", name: "OP", how: "Hover", does: "Says it marks the original poster, who posted the story." },
          { icon: "user", name: "Poster's comments", how: "Click", does: "Lists every comment by the story's poster, with the comment each one answers. Shown on a story's thread." },
          { name: "↑ / ↓", how: "Click", does: "The previous or next of their comments." },
          { name: "×", how: "Click  Esc", does: "Back to the whole thread." },
        ],
      },
      {
        id: "next",
        title: "Next story",
        body: [
          "When you open a thread from a feed, its end has a card for the story after it in that feed, for example **Next in Top Stories**, with its title, author, points, comments and age. It appears once every reply has shown. Click it to read that story next: it takes this thread's place, so **Back** still returns to the feed where you were.",
        ],
        shot: { file: "thread-next.webp", alt: "The end of a thread with a Next in Top Stories card: Our build cache got 40× faster when we stopped hashing timestamps" },
        controls: [
          { icon: "chevron-right", name: "Next in …", how: "Click", does: "Opens the next story's thread. Shown for threads opened from Top, New, Best, Ask, Show or Jobs." },
        ],
      },
      {
        id: "find",
        title: "Find in a thread",
        body: [
          "Press **Ctrl+F** (⌘F on macOS) or click **Find in thread** to search every comment under the post, including the replies a conversation card leaves out. A bar opens above the thread; type a word or phrase. Case doesn't matter, and the words must appear together as typed.",
          "HackerNewt loads the rest of the thread as it searches: while it does, the heading reads, for example, **2 matches so far · loading 40 more comments…**, then **3 matches in 16 comments**. In place of the conversation cards, each matching comment gets a card of its own, with what you typed in bold orange. Above it, one line per reply shows the conversation leading down to it, author and the start of the text, so a reply buried four levels deep reads in context.",
          "The bar counts the matches, for example **1 of 3**, and the current one has an orange outline and scrolls to the top. Clear the box or close the bar to get the conversation cards back.",
        ],
        shot: { file: "find.webp", alt: "A thread with the find bar showing “merge” and “1 of 3”; three matching comments as cards with the word merge in orange, the second with the three replies above it" },
        controls: [
          { icon: "search", name: "Find in thread", how: "Click  Ctrl F", does: "Opens the find bar, or puts the cursor back in it." },
          { name: "Next match", how: "Enter  F3  ↓", does: "Jumps to the next match, back to the first after the last. **↓** is the button in the bar." },
          { name: "Previous match", how: "Shift Enter  Shift F3  ↑", does: "Jumps to the match before." },
          { name: "×  in the box", how: "Click", does: "Clears what you typed; the thread shows its conversation cards again." },
          { name: "Close", how: "Esc  ×", does: "Closes the bar. Esc closes it only while you're typing in it; otherwise it goes back as usual." },
          { name: "A match", how: "Click", does: "Opens that comment's own thread, with its parents above it." },
        ],
      },
      {
        id: "fold-short",
        title: "Folding one-line replies",
        body: [
          "Turn on **Fold one-line replies** in **Settings → Data & sync** and short replies nobody answered, four words or fewer like “+1” or “Thanks!”, fold into one line: **Short reply · brannoch · +1, works for me.** A reply with answers under it always shows in full, so a conversation never loses its start.",
        ],
        shot: { file: "fold-short.webp", alt: "A thread about code reviews with two folded lines, “Short reply · brannoch · +1, works for me.” and “Short reply · pellucid · Needed to hear this.”, each with a Show button" },
        controls: [
          { icon: "check", name: "Fold one-line replies", how: "Click", does: "In **Settings → Data & sync**, under Reading. Off by default." },
          { icon: "eye", name: "Show", how: "Click", does: "Opens that one reply until you quit." },
        ],
      },
      {
        id: "fold-words",
        title: "Folding comments by keyword",
        body: [
          "Some subjects you'd rather skim past without hiding the stories about them. Add a word to **Fold words** in **Settings → Mute & highlight** and comments mentioning it fold into one line, **Folded · mentions “streak” · oskarv**, with **Show** to open one. Unlike a [muted word](/docs/mute-highlight/#comments), the stories stay in your feeds. Words match whole, ignoring case. See [Fold words](/docs/mute-highlight/#fold-words).",
        ],
        shot: { file: "thread-fold-word.webp", alt: "The side-project thread with two comments folded to “Folded · mentions “streak” · oskarv” and “· rhea_m”, each with Show" },
        controls: [
          { icon: "eye", name: "Show", how: "Click", does: "Opens that one comment until you quit." },
        ],
      },
      {
        id: "fold-here",
        title: "Folding a word in one thread",
        body: [
          "A word can get tiresome in just one thread, a product name that every other reply repeats, say. Right-click the story and choose **Follow & mute ▸** → **Fold a word in this thread…**, type the word and click **Fold**. Comments under this story that mention it fold into one line, as [fold words](#fold-words) do, and nowhere else.",
          "Over the replies, **Folded in this thread:** lists the words, each with **×** to stop folding it. The words are kept per story, so they're still there when you come back.",
        ],
        shot: { file: "thread-fold-here.webp", alt: "The paper-tracking Ask HN with “Folded in this thread: search ×” over the replies and jun_ito's comment folded to “Folded · mentions “search””, with Show" },
        controls: [
          { icon: "eye-off", name: "Fold a word in this thread…", how: "Right-click a story with comments → Follow & mute ▸", does: "Asks for the word; folds it in this thread only." },
          { icon: "close", name: "× on a word", how: "Click", does: "Stops folding it here (tooltip “Stop folding “search” here”)." },
        ],
      },
      {
        id: "new",
        title: "New since your last visit",
        body: [
          "Open a story you have read before, and every comment posted since your last visit has an orange **New** tag and an orange edge, in the conversation cards and the replies under them. The line over the replies counts them, for example **10 replies · 4 new since your last visit**. The count comes from your reading history, so it shows at once.",
          "Click **Show new** or press **N** to see only those comments. HackerNewt loads the rest of the thread and lists each new comment as a card, oldest first, with one line per reply above it showing where it was posted. A bar above the thread reads, for example, **New since your last visit, 5h ago** and **1 of 4**. **N** and **P** step through them. Opening the story counts as a visit, so next time only what came after is new.",
        ],
        shot: { file: "thread-new.webp", alt: "A thread with “10 replies · 4 new since your last visit” over the replies, a Show new button, and four conversation cards tagged New with an orange edge" },
        controls: [
          { icon: "sparkles", name: "Show new", how: "Click  N", does: "Lists only the comments posted since your last visit. Shown when there are any." },
          { name: "Next / previous new comment", how: "N  P  ↓  ↑", does: "Jumps to the next or previous one in the list. **↓** and **↑** are the buttons in the bar." },
          { name: "Close", how: "Esc  ×", does: "Closes the list; the thread shows its conversation cards again, with their New tags." },
          { name: "A new comment", how: "Click", does: "Opens that comment's own thread, with its parents above it." },
        ],
      },
      {
        id: "hide-read",
        title: "Hiding comments you've read",
        body: [
          "Back in a thread you read before? **Hide read**, on the line over the replies, folds every comment from before your last visit into one line, for example **Read · brannoch · A doc is cheap insurance…**, so only what's new stands out. Click a folded line to show that comment. The choice is remembered for every thread.",
        ],
        shot: { file: "hide-read.webp", alt: "The design docs thread with Hide read on: comments from before the last visit folded to one line each, the four new ones shown in full" },
        controls: [
          { icon: "check", name: "Hide read", how: "Click", does: "Folds the comments you read on your last visit, or shows them again. Lit while on." },
          { name: "A folded line", how: "Click", does: "Shows that comment." },
        ],
      },
      {
        id: "outline",
        title: "The thread's outline",
        body: [
          "Under the line over the replies, a strip shows the shape of the discussion: one bar per top-level reply, in the thread's order, as wide as the discussion under it and brighter the bigger it is. A long bright bar is where people argued; a row of thin ones is a thread of short answers. It shows when a thread has three or more replies.",
        ],
        shot: { file: "thread-outline.webp", alt: "The outline strip over a thread's replies, the pointer on the first bar with the tooltip “brannoch · 4 replies. Click to jump to it.”" },
        controls: [
          { icon: "outline", name: "A bar", how: "Hover", does: "Says who wrote that reply and how many replies are under it, for example **brannoch · 4 replies**." },
          { icon: "outline", name: "A bar", how: "Click", does: "Jumps to that reply, revealing it if it was past **Show more**, and selects it, so **j** and **k** carry on from there." },
        ],
      },
      {
        id: "latest",
        title: "The latest comments",
        body: [
          "**Show new** needs a last visit. **Latest**, on the line over the replies, lists what was said lately in any thread: choose **In the last hour**, **In the last 6 hours** or **Today** (the last day).",
          "The comments posted in that time are listed the way Show new lists new ones: oldest first, each with the replies leading to it. A bar over the thread says **Posted in the last 6 hours** and **1 of 16**, and the line over the replies counts them, for example **16 comments in the last 6 hours** (**… so far · loading 12 more comments…** while the rest of the thread loads). **N** and **P** step through them, and **Esc** closes the list.",
        ],
        shot: { file: "thread-latest-menu.webp", alt: "The Driftwood thread with the Latest menu open over the replies: In the last hour, In the last 6 hours, Today" },
        controls: [
          { icon: "clock", name: "Latest", how: "Click", does: "Opens the three spans." },
          { name: "In the last hour / In the last 6 hours / Today", how: "Click", does: "Lists the comments posted in that time." },
          { name: "Next / previous comment", how: "N  P  ↓  ↑", does: "Steps through the list." },
          { name: "Close", how: "Esc  ×", does: "Back to the conversation cards." },
        ],
      },
      {
        id: "quiet",
        title: "Quieting a thread",
        body: [
          "A thread you watch, posted in or are mentioned in can notify you often while it's busy. **Quiet for…**, on the line over the replies, hushes it: choose **For a day**, **For 3 days** or **For a week**. Until then no system notification about the thread pops up: not its new comments, the poster's follow-ups, replies to you in it or mentions there. Badges and counts in the app go on as before, so nothing is missed, only not announced.",
          "The button then reads, for example, **Quiet · 3 days left**. Click it to hear the thread again sooner; otherwise it ends by itself.",
        ],
        shot: { file: "thread-quiet.webp", alt: "The Driftwood thread with the Quiet for… menu open over the replies: For a day, For 3 days, For a week" },
        controls: [
          { icon: "bell-off", name: "Quiet for…", how: "Click", does: "Opens **For a day**, **For 3 days** and **For a week** (tooltip “Hush notifications about this thread for a while”). A message says, for example, **This thread is quiet for 3 days**." },
          { icon: "bell-off", name: "Quiet · N days left", how: "Click", does: "Ends the quiet now; the message says **This thread's notifications are back on**." },
        ],
      },
      {
        id: "latest-list",
        title: "Reading the latest",
        body: ["Each comment in the list is a card with the line of replies above it showing where it was posted, so a reply deep in a long thread reads in context. Click one to open its own thread."],
        shot: { file: "thread-latest.webp", alt: "The Driftwood thread listing the comments from the last 6 hours under the bar “Posted in the last 6 hours”, 1 of 16" },
      },
      {
        id: "were-here",
        title: "You were here",
        body: [
          "Back in a thread with comments posted since your last visit, the newest comment from before that visit gets a violet **You were here** chip: what's after it in time is what you haven't seen. **You were here** on the line over the replies goes straight to its conversation and selects it, revealing more replies first if it's further down. It's worked out from the comments loaded, and shows only when there's something new.",
        ],
        shot: { file: "thread-were-here.webp", alt: "The design docs thread after clicking You were here: pellucid's comment selected with the violet You were here chip, among cards tagged New" },
        controls: [
          { icon: "pin", name: "You were here", how: "Click", does: "Scrolls to the comment and selects it (tooltip “The newest comment from before your last visit”)." },
          { icon: "pin", name: "You were here (chip)", how: "Look", does: "On that comment's card." },
        ],
      },
      {
        id: "what-changed",
        title: "What changed",
        body: [
          "Under the buttons over the replies, a line sums up where the new comments went, so you know which conversations to open: for example **Since your last visit: 3 under @brannoch, 2 under your comment, 4 new top-level replies**. A conversation that grew gets its count and the name of who started it (**your comment** when that's you); new replies straight to the story are counted together; the quietest conversations are summed up as **2 elsewhere**. It counts the comments loaded so far and says so (**· 6 more still loading**), and shows only when there's something new.",
          "Each part except **elsewhere** is a link: clicking **3 under @brannoch** shows that conversation's card and selects it, as the [outline](#outline) does, and **4 new top-level replies** goes to the first of them.",
        ],
        shot: { file: "thread-what-changed.webp", alt: "The design docs thread with the line “Since your last visit: 4 new top-level replies” over the conversation cards tagged New" },
        controls: [
          { icon: "sparkles", name: "Since your last visit: …", how: "Look", does: "Where the new comments went, by conversation." },
          { name: "“3 under @brannoch” / “4 new top-level replies”", how: "Click", does: "Shows that conversation (or the first new top-level reply) and selects it." },
        ],
      },
      {
        id: "map",
        title: "The thread's map",
        body: [
          "Beside the replies, a thin strip runs the height of the thread: one segment per top-level reply, in reading order, as tall as the conversation under it, so the long arguments stand out as you scroll. A segment holding comments that are new since your last visit is orange, the rest teal, and the selected reply's segment is outlined. It shows when a thread has four top-level replies or more.",
        ],
        shot: { file: "thread-map.webp", alt: "The design docs thread with the map beside its replies: teal segments for the conversations you've seen, orange ones for those with new comments, and the pointer's tooltip naming who started one and how big it is" },
        controls: [
          { icon: "outline", name: "A segment", how: "Hover", does: "Who started that conversation and how many comments are in it, and how many are new, for example **@mirelle · 3 comments · 1 new**." },
          { icon: "outline", name: "A segment", how: "Click", does: "Scrolls to that reply and selects it, revealing more replies first if it's further down." },
        ],
      },
      {
        id: "map-yours",
        title: "Your part on the map",
        body: [
          "Signed in, the map also shows where you took part: a segment holding a comment of yours has a white dot at its top, and its tooltip adds how many comments are yours and how many replies answer you, for example **@brannoch · 5 comments · 1 yours**. In a long thread you can find your own conversations, and the replies to them, at a glance.",
        ],
        shot: { file: "thread-map-yours.webp", alt: "The Driftwood thread's map with a white dot on the first segment and the tooltip “@brannoch · 5 comments · 1 yours”" },
        controls: [
          { icon: "outline", name: "A segment with a dot", how: "Hover", does: "Adds **N yours** and **N replies to you** to the tooltip." },
        ],
      },
      {
        id: "glance",
        title: "At a glance",
        body: [
          "**At a glance** on the line over the replies (or **Explore ▸ At a glance…** in a story's right-click menu) sums a discussion up in one dialog: how many comments by how many people, and how deep the replies go; the five people who wrote the most, each with a bar; the three comments that drew the most replies under them; a bar for each hour after the story was posted, with the busiest one named, for example **Busiest 2–3 h after it was posted: 4 comments**; and **Words that kept coming up**, the eight words used in the most comments, each with how many used it, leaving out everyday words so what's left is what people talked about. Replies that haven't loaded load while it's open, and the numbers fill in (“loading 12 more…”).",
        ],
        shot: { file: "thread-glance.webp", alt: "At a glance for the Driftwood thread: 16 comments by 7 people, the most active people with bars, the comments that drew the most replies, comments by hour and the links shared" },
        controls: [
          { icon: "chart", name: "At a glance", how: "Click", does: "Opens the dialog." },
          { icon: "thread", name: "A comment under DREW THE MOST REPLIES", how: "Click", does: "Opens that comment as its own thread." },
          { icon: "link", name: "See the links", how: "Click", does: "Opens [Links in this thread](#links)." },
          { icon: "search", name: "A word under WORDS THAT KEPT COMING UP", how: "Click", does: "Closes the dialog and opens [Find in thread](#find) with that word, going to the thread first if you opened the dialog elsewhere." },
        ],
      },
      {
        id: "links",
        title: "Links in a thread",
        body: [
          "**Explore ▸ Links in this thread…**, or **See the links** in At a glance, lists every web link posted in the comments, once each, in the order they were first shared: the site, the address, and who shared it, for example **mirelle and 1 more** when two people posted it.",
        ],
        shot: { file: "thread-links.webp", alt: "Links in the Driftwood thread: three links, each with its site, its address, who shared it and a Comment button" },
        controls: [
          { icon: "link", name: "A link", how: "Click", does: "Opens it like any link in a post." },
          { icon: "comment", name: "Comment", how: "Click", does: "Opens the comment it was first shared in." },
        ],
      },
      {
        id: "back-and-forth",
        title: "The back-and-forth",
        body: [
          "When two people argue it out several replies deep, right-click one of the replies and choose **Explore ▸ The back-and-forth with @name**. A dialog shows only what the two wrote to each other, oldest first, one person on each side like a chat: up through the replies while they kept answering each other, and down through the first answer from the other person each time.",
        ],
        shot: { file: "back-and-forth.webp", alt: "brannoch and mirelle: three comments between them, brannoch's on the left, mirelle's on the right" },
        controls: [
          { icon: "swap", name: "The back-and-forth with @name", how: "Right-click a reply → Explore ▸", does: "Shown for a reply that answers someone else." },
          { icon: "comment", name: "A comment in the dialog", how: "Click", does: "Opens it in the thread." },
        ],
      },
      {
        id: "best",
        title: "Best of the thread",
        body: [
          "**Best of thread**, over the replies, lists the comments that drew the most direct replies (then the most replies in all), up to 12, each as a card with the replies leading down to it, like [Find](#find). HackerNewt loads the rest of the thread as it goes. A bar above it reads **Best of the thread: the comments that drew the most replies**, with **1 of 12**.",
        ],
        shot: { file: "thread-best.webp", alt: "Best of the thread: the bar above the thread and brannoch's comment, the one that drew the most replies, outlined in orange" },
        controls: [
          { icon: "medal", name: "Best of thread", how: "Click", does: "Shows the list; click again to go back to the conversation cards." },
          { name: "Next / previous", how: "N  P  ↓  ↑", does: "Steps through the list. **↓** and **↑** are the buttons in the bar." },
          { name: "Close", how: "Esc  ×", does: "Back to the conversation cards." },
          { name: "A comment", how: "Click", does: "Opens that comment's own thread, with its parents above it." },
        ],
      },
      {
        id: "edited",
        title: "Edited comments",
        body: [
          "Hacker News lets people edit a comment for two hours and doesn't show it. HackerNewt does: when a comment's text changes after it first saw it, the comment gets an **Edited** chip next to its author's name, in threads, cards and feeds alike.",
          "Click the chip to see what changed: the text as it is now, with words taken out struck through in red and words put in marked, and when HackerNewt noticed. The first text it saw is kept through later edits. Edits are remembered on this computer for 30 days (the latest 300).",
        ],
        shot: { file: "edited.webp", alt: "The “brannoch edited this comment” dialog: “sync service” struck through, “different sync services” marked as added" },
        controls: [
          { icon: "pencil", name: "Edited", how: "Click", does: "Opens the dialog; its tooltip says “Edited since HackerNewt first saw it: click to see what changed”." },
          { name: "Close", how: "Esc  ×", does: "Closes the dialog." },
        ],
      },
      {
        id: "retitled",
        title: "Retitled stories",
        body: [
          "Titles on Hacker News change after posting: moderators shorten them or take out the spin, and posters fix typos. When a story's title comes back different from the one HackerNewt saw, the story gets a violet **Retitled** chip; rest the pointer on it to read what it was called, for example **Was: SQLite's WAL mode, explained**.",
          "The first title seen is kept through later changes. Like edits, these are remembered on this computer for 30 days (the latest 300).",
        ],
        shot: { file: "retitled.webp", alt: "The SQLite story “A field guide to SQLite's WAL mode” with a Retitled chip and its tooltip “Was: SQLite's WAL mode, explained”" },
        controls: [
          { name: "Retitled", how: "Hover", does: "Shows the earlier title." },
        ],
      },
      {
        id: "retitled-list",
        title: "Every retitled story",
        body: [
          "**Retitled stories** in **Settings → Data & sync** lists the latest eight, each with its title now, what it was and when the change was noticed, for example **Was: SQLite's WAL mode, explained · noticed 10m ago**, and says how many are kept.",
        ],
        shot: { file: "settings-retitled.webp", alt: "Settings, Data & sync: the Retitled stories card with A field guide to SQLite's WAL mode, Was: SQLite's WAL mode, explained, and Forget all" },
        controls: [
          { icon: "external", name: "Open the story", how: "Click", does: "Opens its thread." },
          { icon: "close", name: "Forget its old title", how: "Click", does: "Takes the chip off that story." },
          { icon: "close", name: "Forget all", how: "Click", does: "Forgets every old title." },
        ],
      },
      {
        id: "reading-time",
        title: "How long it takes",
        body: [
          "A story's page says how long it takes: the article's **N min read** beside its id, and, for a long discussion, **about 1 h 20 min of comments** after the comment count in the bar at the top (at about 45 words a comment; shown from 10 minutes up). Decide before you dive in whether it's a coffee or an evening.",
        ],
        shot: { file: "reading-time.webp", alt: "The build cache story with a “2 min read” tag beside its id" },
        controls: [
          { icon: "clock", name: "N min read", how: "Look", does: "The article's length. See [Story marks](/docs/feeds/#marks)." },
        ],
      },
      {
        id: "typical",
        title: "What a site usually takes",
        body: [
          "Each time an article's length becomes known, in [reading mode](#reader) or from a link preview, HackerNewt notes it under its site (the latest 20 a site). Once a site has three, a story from it whose own article isn't measured yet shows an estimate beside the site, **≈ 7 min**, the middle of those times, and the [site view](/docs/domains/#stats) shows it as **Typical read**.",
        ],
        shot: { file: "typical-tag.webp", alt: "The Lanternfish story with “≈ 7 min” beside its site and the tooltip “Typical for lanternfish.sh: about 7 min, the middle of the 4 articles you've seen measured there”" },
        controls: [
          { icon: "clock", name: "≈ N min", how: "Hover", does: "Names the site and how many of its articles the estimate is from." },
        ],
      },
      {
        id: "reader",
        title: "Reading mode",
        body: [
          "A story with a link shows a bar under the post: **Read the article here, above the comments**. Click **Read here** or press **R**, and HackerNewt fetches the page and keeps only its text: headings, paragraphs, lists, quotes and code. Menus, sidebars, footers, comment sections, “related” lists, hidden text and ads are dropped; figure captions stay. The article appears in a card between the post and the comments, headed by the site's name and a reading time, for example **Fernhollow · 2 min read**.",
          "Your choice is remembered: with reading mode on, every thread with a link opens with its article, until you click **Hide article** or press **R** again. Articles are kept until you quit, so going back to a thread doesn't fetch it twice. A [saved](/docs/saved/) story keeps its article for good, along with its whole thread: it reads offline, and its card says **Kept offline**, for example **Fernhollow · 2 min read · Kept offline**. Take the story out of every collection and its article goes too.",
          "Some pages have no text to read: they're drawn by JavaScript, sit behind a sign-in, or aren't articles. The card then says **Couldn't read this page**; open it in your browser instead. Hide the article and show it again to try once more. Ask HN and other text posts, PDFs, images, and YouTube, Vimeo and X links have no bar.",
        ],
        shot: { file: "reader.webp", alt: "A thread with the article card under the post: “Fernhollow · 2 min read · Kept offline”, Open in browser and Hide article buttons, then the article's title, headings and paragraphs" },
        controls: [
          { icon: "type", name: "Read here", how: "Click  R", does: "Turns reading mode on and shows the article above the comments." },
          { icon: "external", name: "Open in browser", how: "Click", does: "Opens the link in your browser." },
          { name: "Hide article", how: "Click  R", does: "Turns reading mode off; threads show the bar again." },
          { icon: "volume", name: "Listen", how: "Click", does: "Your computer's voice reads the article's title and text aloud (code blocks left out). While it reads, the button is a lit **Stop**." },
        ],
        tip: "To keep long lines short on a wide window, pick a narrower **Reading width** and a **Reading font** in [Settings → Appearance](/docs/appearance/#reading).",
      },
      {
        id: "aloud",
        title: "Read aloud",
        body: [
          "Besides the article's **Listen** button, any post with text has **Read aloud** in its right-click menu, under **Explore ▸**: an Ask HN's title and question, or a comment (“mirelle wrote: …”). One thing reads at a time; starting another, **Stop**, **Stop reading aloud** in the menu, or quitting HackerNewt ends it.",
          "The voice is your system's own: Windows' speech synthesizer, `say` on macOS, and `espeak-ng`, `espeak` or `spd-say` on Linux. If none is installed, a message says so.",
        ],
        controls: [
          { icon: "volume", name: "Read aloud", how: "Right-click a post → Explore ▸", does: "Reads its title and text." },
          { icon: "close", name: "Stop reading aloud", how: "Right-click → Explore ▸", does: "Shown while something reads; stops it." },
        ],
      },
      {
        id: "discussed",
        title: "Discussed before",
        body: [
          "Links come back to Hacker News again and again. Under a story with a link, a card lists the earlier threads about the same page, for example **Discussed 3 times before** · **Same link, earlier threads** (or **once**, or **twice**). Each line has the earlier title, its points, comments and the day it was posted, most points first.",
          "Only the same page counts: the same site and path, with `www.` and a trailing slash ignored. HackerNewt asks Hacker News search once per link each time it starts; with no earlier threads, there is no card.",
        ],
        shot: { file: "discussed.webp", alt: "A “Discussed 3 times before” card under the Driftwood story, listing three earlier Driftwood threads with their points, comments and dates" },
        controls: [
          { icon: "thread", name: "An earlier thread", how: "Click", does: "Opens that thread. **Back** returns here." },
          { icon: "chevron-right", name: "Show all", how: "Click", does: "Three show at first; this lists the rest, for example **Show all 5**." },
          { icon: "swap", name: "Compare", how: "Click", does: "Puts this thread beside the earlier ones, [side by side](#compare)." },
        ],
      },
      {
        id: "compare",
        title: "Comparing the threads",
        body: [
          "**Compare** on the Discussed before card shows this thread beside the three earlier ones with the most points: for each, its day and title, then **Points**, **Comments**, **Comments per 100 points** (how much it got people talking), **Posted by** and the **Top comment** Hacker News ranks first. It shows how the same link landed each time.",
        ],
        shot: { file: "thread-compare.webp", alt: "The same link, side by side: the Driftwood thread beside its three earlier threads, with points, comments, comments per 100 points, who posted it and the top comment" },
        controls: [{ icon: "thread", name: "A column's title", how: "Click", does: "Opens that thread." }],
      },
      {
        id: "related",
        title: "Related discussions",
        body: [
          "Under **Discussed before**, a **Related discussions** card lists up to five other stories on the same subject, most points first, with their points, comments and day. Its header names the words it searched for, for example **Other stories about local-first, notes**: the title's most telling words, without “Show HN:” and words that say nothing. Threads about the same link stay in Discussed before, and stories without comments are left out.",
        ],
        shot: { file: "related.webp", alt: "The Driftwood thread's Related discussions card: two local-first stories with their points, comments and dates" },
        controls: [
          { icon: "thread", name: "A related story", how: "Click", does: "Opens its thread. **Back** returns here." },
        ],
      },
      {
        id: "keys",
        title: "Keyboard",
        body: ["A whole thread reads from the keyboard: **j** and **k** walk down the comments above the post, the post, and then every conversation card in reading order, scrolling each into view with an orange outline. **Enter** opens the one you're on as its own thread."],
        shot: { file: "thread-keys.webp", alt: "A thread with its first conversation card outlined in orange, selected with the j key" },
        controls: [
          { name: "Ctrl+F", how: "Key", does: "[Find in this thread](#find)." },
          { name: "r", how: "Key", does: "[Reading mode](#reader): show the article above the comments, or hide it." },
          { name: "c", how: "Key", does: "[Collapse the replies](#collapse) to direct replies only, or expand them." },
          { name: "n / p", how: "Key", does: "[New since your last visit](#new): list the new comments, then step through them." },
          { name: "Home / End", how: "Key", does: "Jump the selection to the first or last of those stops." },
          { name: "j / ↓, k / ↑", how: "Key", does: "Move the selection: the comments above the post, the post itself, then each conversation card in reading order, or each match while finding. The first press selects the post you opened. A selected card has an orange outline and scrolls into view." },
          { name: "Enter", how: "Key", does: "On a comment above the post, a conversation card or a match, opens that comment's thread. On the post you opened, opens its link." },
          { name: "o", how: "Key", does: "Opens the post's link in your browser (or its Hacker News page, if it has no link) and marks it read." },
          { name: "s", how: "Key", does: "Saves the selected parent or reply, or the post the thread opened on, to [Saved](/docs/saved/#saving); again to take it out." },
          { name: "Shift+R", how: "Key", does: "[Replies](#reply-box) to the selected parent or reply, or the post on screen: the reply box comes into view with the cursor in it." },
          { name: "Esc, Backspace, Alt+←", how: "Key", does: "Goes back to where you were before." },
        ],
      },
    ],
  },
  {
    slug: "split-view",
    kind: "feature",
    title: "Split view and tabs",
    subtitle: "Read threads beside the list, keep several open",
    icon: "split",
    tone: "text-lagoon",
    group: "Reading",
    intro:
      "Split view opens a story's thread beside the list you came from, so you can read one discussion after another without going back. Thread tabs keep the last ten threads you opened one click away.",
    hero: { file: "split-view.webp", alt: "Top Stories as compact lines on the left and the Driftwood thread open beside them on the right" },
    blocks: [
      {
        id: "split",
        title: "Split view",
        body: [
          "Click the split button at the right of a page's header, or press **Ctrl+\\** (⌘\\ on macOS). With it on, opening a story from a list (a feed or board, Rising, Saved, Watching, History, Following, the Inbox, a site's page, Past or Who is hiring) shows its thread on the right and leaves the list where it was. **J**, **K** and **Enter** keep working in the list: **Enter** opens the next story beside it.",
          "Drag the line between the two to make either side wider. Split view stays on until you turn it off, and the choice is remembered. Search results, profiles and Settings aren't lists in this sense: a thread opened from them takes the whole column as usual.",
        ],
        controls: [
          { icon: "split", name: "Split view", how: "Click  Ctrl \\", does: "Turns split view on (“Split view on: threads open beside the list”) or off. Lit while it's on." },
          { name: "The line between", how: "Drag", does: "Moves the split." },
          { icon: "split", name: "Read it full width", how: "Click", does: "In the thread's own header: turns split view off and shows this thread in the whole column." },
          { icon: "close", name: "Close the thread", how: "Click", does: "Closes the thread on the right, like **Back**; the list takes the whole column until you open another." },
        ],
      },
      {
        id: "tabs",
        title: "Thread tabs",
        body: [
          "Open a second thread and a strip of tabs appears under the header, one per thread, with its title. The thread on screen has the lit tab. Up to ten are kept; opening an eleventh closes the oldest. Tabs last until you quit.",
          "A tab remembers how many comments its thread had when you left it. When more come in while you read something else, the tab says how many, for example **+3**, until you go back to it.",
        ],
        shot: { file: "thread-tabs.webp", alt: "Three thread tabs under the header, the first two showing +3 and +4 new comments, the third lit, over the thread “The quiet return of server-rendered HTML”" },
        controls: [
          { icon: "thread", name: "A tab", how: "Click", does: "Shows that thread, where you left it." },
          { icon: "close", name: "×  on a tab", how: "Click  Middle-click", does: "Closes it. Closing the one on screen shows the tab beside it." },
          { name: "Next / previous tab", how: "Ctrl Tab  Ctrl Shift Tab", does: "Goes through the tabs, round from the last to the first. **Ctrl+PageDown** and **Ctrl+PageUp** too." },
          { name: "Close this tab", how: "Ctrl W", does: "Closes the thread on screen (⌘W on macOS)." },
          { name: "+3 on a tab", how: "Hover", does: "New comments since you left it; the tooltip says “3 new comments since you looked”." },
          { icon: "pin", name: "A tab", how: "Right-click", does: "**Pin tab** or **Unpin tab** ([below](#pin)), **Close tab** and **Close other tabs**." },
        ],
        tip: "While two or more are open, the [command palette](/docs/command-palette/) has **Next thread tab**, **Previous thread tab** and **Close this thread tab**.",
      },
      {
        id: "pin",
        title: "Pinned tabs",
        body: [
          "Right-click a tab and choose **Pin tab** to keep that thread at hand: pinned tabs move to the front of the strip, show a pin instead of the ×, and stay when the strip is full and the oldest tab would be closed. **Ctrl+W** and **Close other tabs** leave them open too; **Ctrl+W** on a pinned tab says to unpin it first. Right-click it and choose **Unpin tab** to make it an ordinary tab again. Pins are kept when you quit: the next time HackerNewt starts, the pinned threads are back at the front of the strip.",
        ],
        shot: { file: "tab-pinned.webp", alt: "The tab strip with the Driftwood thread pinned at the front, a pin in place of its close button, before two ordinary tabs" },
        controls: [
          { icon: "pin", name: "Pin tab / Unpin tab", how: "Right-click a tab", does: "Pins it at the front, or makes it ordinary again." },
          { icon: "close", name: "Close other tabs", how: "Right-click a tab", does: "Closes every tab but that one and the pinned ones." },
        ],
      },
      {
        id: "reopen",
        title: "Reopening a closed tab",
        body: [
          "Closed one too soon? **Ctrl+Shift+T** (⌘⇧T on macOS), or the arrow at the right end of the strip, reopens the tab you closed last, at the end of the strip; press it again for the one before. The arrow shows while there's a tab to reopen.",
        ],
        shot: { file: "tab-reopen.webp", alt: "Two tabs left after closing one, and the reopen arrow at the right end of the strip" },
        controls: [{ icon: "resume", name: "Reopen the tab you closed last", how: "Click  Ctrl Shift T", does: "Brings the last closed tab back with its thread." }],
      },
      {
        id: "window",
        title: "A thread in its own window",
        body: [
          "Click the window button over a thread (beside **Remind me**), or choose **Open ▸** → **Open in new window** in any post's [menu](/docs/menus/), and the thread opens in a window of its own, to keep beside the main window or on another screen. It has a slim title bar with the story's title and the thread as the middle column shows it.",
          "The [reading keys](/docs/shortcuts/#reading) work in it: **j** and **k**, **Enter**, **o**, **r**, **c**, **n** and **p**, and **Ctrl+F**. Links to other threads and people open in the main window.",
        ],
        shot: { file: "thread-window.webp", alt: "The Driftwood thread in a window of its own, titled “Show HN: Driftwood – a local-first notes app that syncs over plain files”" },
        controls: [
          { icon: "window", name: "Open in a new window", how: "Click", does: "Over any thread. Each click opens another window." },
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
          { name: "The launch", how: "Right-click", does: "The [item menu](/docs/menus/), including **Open ▸** → **Open article** to visit the project." },
          { icon: "user", name: "Maker's name", how: "Click", does: "Opens their profile." },
          { icon: "globe", name: "Site", how: "Click", does: "Opens the [site view](/docs/domains/): everything else posted from the project's site." },
          { icon: "comment", name: "Comment box", how: "Click", does: "Opens the discussion (tooltip “Open the discussion”). Shows the number of comments." },
          { icon: "upvote", name: "Upvote box", how: "Click", does: "Signed in: upvotes, or takes your vote back (“Upvote” / “Take back your upvote”); it fills in and its number goes up at once. Signed out: opens Settings → Account (“Sign in to vote”)." },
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
      "Click the domain on any story (or right-click → **Open ▸** → **More from this site**) to see every story Hacker News has from that site, like HN's own “from” page, as conversation cards.",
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
          { icon: "bell-off", name: "Mute for a while", how: "Click", does: "Mutes the site until the time you pick; see [Muting a site for a while](#mute)." },
        ],
      },
      {
        id: "mute",
        title: "Muting a site for a while",
        body: [
          "Seen enough of a site this week? **Mute for a while** at the end of the header's buttons opens **For a day**, **For 3 days** and **For a week**, then, while they're still ahead, **Until this evening**, **Until the weekend** and **Until Monday morning**. The site's stories leave every feed until then and come back by themselves; the message says so, for example **Muted fernhollow.dev for 3 days**, with **Undo**.",
          "While it's muted the button reads **Muted · 3 days left** (or just **Muted**, for a mute with no end); clicking it unmutes the site now. Timed mutes are listed in **Settings → Mute & highlight** under [Muted for a while](/docs/mute-highlight/#until).",
        ],
        shot: { file: "domain-mute.webp", alt: "fernhollow.dev's site view with Mute for a while open: For a day, For 3 days, For a week, Until this evening, Until Monday morning" },
        controls: [
          { icon: "clock", name: "For a day / For 3 days / For a week", how: "Click", does: "Mutes the site for that long, with **Undo**." },
          { icon: "clock", name: "Until this evening / Until the weekend / Until Monday morning", how: "Click", does: "Mutes it until that time; each shows only while it's ahead." },
          { icon: "bell-off", name: "Muted · N days left", how: "Click", does: "Unmutes the site (tooltip “Unmute this site”)." },
        ],
      },
      {
        id: "stats",
        title: "Site stats",
        body: [
          "Under the header, a strip sums up the stories loaded so far, in the order you picked: the median points and comments a story, how many reached 100 points, the top story, and who posts the site most (people with two or more of its stories). A line under it says what was counted, for example **From the 30 stories shown. Show more to count more.**",
        ],
        controls: [
          { icon: "medal", name: "Top story", how: "Click", does: "Opens its thread." },
          { icon: "user", name: "A poster", how: "Click", does: "Opens their profile." },
          { icon: "clock", name: "Typical read", how: "Hover", does: "Once three of the site's articles have been measured: the middle of their reading times, and how many it's from. See [What a site usually takes](/docs/threads/#typical)." },
        ],
        shot: { file: "domain-typical.webp", alt: "fernhollow.dev's site view: Median points 249, Comments a story 105, Reached 100 points 75%, the top story, Posts it most, and Typical read 7 min" },
      },
      {
        id: "yours",
        title: "Your reading from the site",
        body: [
          "Under the stats, a line says how much of the site you've read, from your [History](/docs/history/): for example **You've read 3 stories from this site · last read 1d ago · about 12 min of articles · 1 saved**, or **You haven't read anything from this site yet.**",
        ],
        shot: { file: "domain-yours.webp", alt: "The driftwoodnotes.app page with the line “You've read 2 stories from this site · last read 1d ago” and an In History button" },
        controls: [
          { icon: "clock", name: "In History", how: "Click", does: "Opens History searching for the site." },
          { icon: "later", name: "Your reads (3)", how: "Click", does: "Lists the stories you've read from the site ([below](#reads))." },
        ],
      },
      {
        id: "reads",
        title: "The stories you read there",
        body: [
          "**Your reads (3)** at the end of that line lists those stories, latest first: when you last opened each, its title, and how long its article takes, or the site's [typical time](#stats) marked **≈** when it wasn't measured. Under them, **About 12 min of articles in all**. The list stops at twelve and says how many more are in History. It comes from your History, so it stays on this computer.",
        ],
        shot: { file: "domain-reads.webp", alt: "The lowtide.io page with Your reads open: three stories read from the site, each with the day and its minutes" },
        controls: [
          { icon: "later", name: "Your reads (3) / Hide your reads", how: "Click", does: "Opens the list, or closes it." },
          { name: "A story you read", how: "Click", does: "Opens its thread." },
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
    slug: "past",
    kind: "feature",
    title: "Past front pages",
    subtitle: "Any day's front page",
    icon: "calendar",
    tone: "text-amber",
    group: "Reading",
    intro:
      "**Past** in the left panel shows the stories that made the Hacker News front page on any day, most points first: yesterday when you open it, then any day you pick. Each story is a normal card with its top comments.",
    hero: { file: "past.webp", alt: "Past front pages for Wednesday, December 9, 2026: 9 stories, with Previous day, a date box, Next day and View on HN, and Yesterday, A week ago, A month ago, A year ago" },
    blocks: [
      {
        id: "day",
        title: "Choosing a day",
        body: [
          "The header names the day, for example **Wednesday, December 9, 2026**, and how many stories made the front page. A day that hasn't finished yet shows what has made it so far.",
        ],
        shot: { file: "past-calendar.webp", alt: "The Past page with its date box open on a December 2026 calendar" },
        controls: [
          { icon: "calendar", name: "Past (left panel)", how: "Click", does: "Opens the page on yesterday. **Past front pages** in the [command palette](/docs/command-palette/) does too." },
          { icon: "back", name: "Previous day", how: "Click", does: "The day before." },
          { icon: "chevron-right", name: "Next day", how: "Click", does: "The day after. Gone on today." },
          { icon: "calendar", name: "The date box", how: "Click", does: "Opens a calendar; pick any day." },
          { name: "Yesterday / A week ago / A month ago / A year ago", how: "Click", does: "Jumps to that day. The one you're on is lit." },
          { icon: "globe", name: "View on HN", how: "Click", does: "Opens the same day's `front?day=` page on news.ycombinator.com." },
        ],
        tip: "Past needs Hacker News search, so it doesn't work offline. If the search can't be reached, the page says so; pick the day again to retry.",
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
    intro: "The box in the title bar searches all of Hacker News, stories and comments, as you type. **by:pg** narrows it to [one person's posts](#author), and an empty box lists your [recent searches](#recent). It also opens a story or profile straight away from **#8863**, **@pg** or a pasted Hacker News link. **Ctrl+K** (or **/** while reading) puts the cursor there.",
    hero: { file: "search.webp", alt: "Search results under the title bar" },
    blocks: [
      {
        id: "results",
        title: "Results",
        body: [
          "Results appear a quarter of a second after you stop typing, 24 at a time; **Show more results** at the bottom of the list adds the next 24. A line on top says how many matched and how long the search took, for example **1.2k results · 18 ms**. Each result is labelled **Story** or **Comment** and shows the author, how long ago it was posted, its points, and a short excerpt with your words highlighted. Comments also say which story they're on.",
          "Buttons at the top of the list choose what to look in, **All**, **Stories** or **Comments**, in what order, **Top** or **Latest**, and [how far back](#since). They stay as you set them for your next search, until you close HackerNewt.",
        ],
        shot: { file: "search-kind.webp", alt: "Search results for “sync” with Comments picked: three comments, and the All, Stories, Comments and Top, Latest buttons at the top" },
        controls: [
          { name: "By thread", how: "Click", does: "Groups the results by their story; see [By thread](#threads)." },
          { name: "All", how: "Click", does: "Stories and comments together (the default)." },
          { name: "Stories", how: "Click", does: "Only stories, Ask HN and Show HN included." },
          { name: "Comments", how: "Click", does: "Only comments." },
          { name: "Top", how: "Click", does: "Best matches first (the default)." },
          { name: "Latest", how: "Click", does: "Newest first." },
          { icon: "thread", name: "A result", how: "Click", does: "Opens its thread; a comment opens focused on that comment." },
          { name: "Outside the list", how: "Click", does: "Closes the results. Click back in the search box to reopen the last results; clear the text to close them for good." },
        ],
      },
      {
        id: "threads",
        title: "By thread",
        body: [
          "Click **By thread** at the top of the list to see which conversations a search turned up. Results from the same story then sit together, in the order each story first matched: a heading with the thread's title and how many of its posts matched (for example **2 matches**), then the story and its comments. Under a heading, comments leave out their own **on “…”** line. A story that matched on its own has no heading.",
          "Click **By thread** again for the plain order. Like the other buttons it stays on for your next search until HackerNewt closes, and [Show more results](#more) groups the next 24 with the rest.",
        ],
        shot: { file: "search-threads.webp", alt: "Results for “plain” grouped by thread: Show HN: Driftwood with 2 matches, a story on its own, then two Ask HN threads with one comment each" },
        controls: [
          { name: "By thread", how: "Click", does: "Groups results by story, or shows them in plain order again." },
          { icon: "thread", name: "A thread heading", how: "Read", does: "The story's title and how many of its posts matched." },
        ],
      },
      {
        id: "articles",
        title: "In articles you kept",
        body: [
          "Search also looks inside the articles kept on your computer: those of [saved](/docs/saved/) stories, [Read later](/docs/read-later/) and the [morning download](/docs/data/#offline). Under the results, **In articles you kept** lists each article holding every word you typed, with its story's title, the passage that matched with the words marked, and its site. It works offline too.",
        ],
        shot: { file: "search-articles.webp", alt: "Search for “modification time”: under the results, In articles you kept with the build cache article and its passage, the words marked" },
        controls: [
          { icon: "news", name: "An article", how: "Click", does: "Opens its story in [reading mode](/docs/threads/#reader), where the article reads offline." },
        ],
      },
      {
        id: "more",
        title: "More results",
        body: [
          "The list holds 24 results at first. While there are more, its last row is **Show more results**, with how many you're seeing out of the total, for example **24 of 507k**. Each click adds the next 24 under the ones you have, so you keep your place.",
        ],
        shot: { file: "search-more.webp", alt: "The end of the search results for “the”, with a last row “Show more results · 24 of 64”" },
        controls: [
          { icon: "plus", name: "Show more results", how: "Click", does: "Adds the next 24 results. It says **Loading more…** while they come, and **More results once Hacker News answers** while HackerNewt is offline." },
          { name: "Last result", how: "↓", does: "Pressing **↓** on the last result loads the next 24 and moves the highlight onto the first of them." },
        ],
      },
      {
        id: "keys",
        title: "Choosing a result with the keyboard",
        body: [
          "With the cursor in the search box, the arrow keys move a highlight through the results, so you can search and open a thread without the mouse: **Ctrl+K**, type, **↓**, **Enter**. A line under the results lists the keys.",
        ],
        shot: { file: "search-keys.webp", alt: "Search results for “sync”, with the second result highlighted and the key hints ↑ ↓ move, Enter open, Esc close under the list" },
        controls: [
          { name: "Move", how: "↑ ↓", does: "Highlights the next or previous result, wrapping around at the ends; the list scrolls to keep it in view. The first **↓** picks the top result, and **↓** on the last one loads [more results](#more)." },
          { name: "Open", how: "Enter", does: "Opens the highlighted result and closes the list. With nothing highlighted, Enter searches again right away." },
          { name: "Close", how: "Esc", does: "Closes the results. Your words stay in the box." },
        ],
      },
      {
        id: "since",
        title: "Search by date",
        body: [
          "The last button at the top of the list says how far back the search looks, **Any time** at first. Click it for a row of choices under it: **Any time**, **Past day**, **Past week**, **Past month** or **Past year**. Picking one searches again for posts made since then, and the button shows your choice, outlined so you can tell the results are narrowed. A month counts as 30 days and a year as 365.",
          "Like the other buttons, the time stays for your next search until you close HackerNewt.",
        ],
        shot: { file: "search-since.webp", alt: "Search results for “the” with the date button reading “Past day” and the row of choices open under the header" },
        controls: [
          { icon: "calendar", name: "Any time / Past …", how: "Click", does: "Opens the row of times under the header, or closes it." },
          { name: "Any time, Past day, Past week, Past month, Past year", how: "Click", does: "Searches again for posts made since then and closes the row." },
        ],
      },
      {
        id: "author",
        title: "One person's posts",
        body: [
          "Add **by:** and a name to search only that person's stories and comments: **by:pg lisp** finds what pg wrote about Lisp, and **by:pg** alone lists everything they posted, best first (or newest first with **Latest**). The other buttons still apply, so **by:pg** with **Comments** shows only their comments.",
          "While you search one person, a **by pg** chip sits at the top of the list. Its **×** takes the name out of the box and searches everyone again. A [profile](/docs/profiles/) has a **Search their posts** button that starts this search for you.",
        ],
        shot: { file: "search-author.webp", alt: "Search for “by:brannoch”: a “by brannoch” chip at the top of the list and brannoch's stories and comments under it" },
        controls: [
          { name: "by:name", how: "Type", does: "Searches only that person's posts. Names are letters, digits, **-** and **_**; anything else after **by:** is searched as words." },
          { icon: "user", name: "by name ×", how: "Click ×", does: "Takes **by:name** out of the box and searches again." },
        ],
      },
      {
        id: "recent",
        title: "Recent searches",
        body: [
          "Click into the empty search box, or press **Ctrl+K**, and the list under it shows your last searches, newest first, up to eight. A search is kept once you press **Enter** on it or open one of its results, so half-typed words never end up there. Searching the same words again moves them back to the top.",
          "Recent searches are kept on your computer with your other [data](/docs/files/), between runs of HackerNewt, until you forget them here.",
        ],
        shot: { file: "search-recent.webp", alt: "The empty search box with a Recent searches list under it: five earlier searches, the second highlighted, and a Clear button" },
        controls: [
          { icon: "clock", name: "A recent search", how: "Click, or ↑ ↓ and Enter", does: "Puts it back in the box and searches it again." },
          { name: "×", how: "Click", does: "Forgets that one search." },
          { name: "Clear", how: "Click", does: "Forgets them all." },
        ],
      },
      {
        id: "saved",
        title: "Saved searches",
        body: [
          "A search you come back to, such as **local-first** or **by:tamsin_k**, can stay in the left panel. With its results open, click **Save search** at the start of the results' header. It moves into **Saved searches** under the pages, and the tab reads **Saved**; click it again to remove it.",
          "Every ten minutes HackerNewt asks Hacker News's search how many posts matched each saved search since you last ran it, and shows the count beside it in orange. Click the search to run it again, which also resets its count.",
          "When the count grows, a system notification says so, for example **New for “rust”**, then **3 new posts match your saved search. Click to see them.**, and clicking it runs the search. What came in while HackerNewt was closed only shows as the count, so starting up doesn't bring a burst of notifications. Turn them off with **Notify me about new posts for saved searches** in **Settings → Account → Watching**.",
          "To quiet just one search, click the bell on its row (it shows when you point at the row). Its bell then stays showing, struck through, and that search keeps counting but no longer notifies; click the bell again to have it notify once more.",
          "To hear about them once a day instead, turn on **Bundle saved searches into one morning notification** in the same place. What the searches find then adds up quietly, and at 8:00 one notification sums it up, for example **11 new posts for 2 saved searches**, then **“rust” 9, “sqlite wal” 2. Click for “rust”.** Clicking it runs the busiest search. If HackerNewt isn't running at 8:00, it comes within ten minutes of its next start that day, and only when a search found something. Searches whose bell is struck through stay out of it.",
        ],
        shot: { file: "left-search-bells.webp", alt: "The left panel's Saved searches: by:tamsin_k, local-first sync with 3 new, and sqlite wal with 12 new and its bell struck through" },
        controls: [
          { icon: "pin", name: "Save search / Saved", how: "Click", does: "Keeps this search in the left panel, or removes it. A message confirms either." },
          { icon: "search", name: "A saved search (left panel)", how: "Click", does: "Runs it in the search box, and clears its count of new posts." },
          { icon: "bell", name: "A saved search's bell", how: "Hover, click", does: "Stops notifying for that search alone (tooltip “Stop notifying for this search”); its count still shows." },
          { icon: "bell-off", name: "A struck-through bell", how: "Click", does: "Shows on a search that doesn't notify; notifies for it again (tooltip “Notify me for this search again”)." },
          { name: "×", how: "Hover, click", does: "Appears at the end of a saved search's row; removes it." },
          { icon: "bell", name: "Notify me about new posts for saved searches", how: "Click", does: "In **Settings → Account → Watching**. On by default." },
          { icon: "bell", name: "Bundle saved searches into one morning notification", how: "Click", does: "In **Settings → Account → Watching**: one notification at 8:00 in place of one per search. Off by default." },
          { icon: "bell", name: "The morning notification", how: "Click", does: "Runs the search that found the most." },
        ],
      },
      {
        id: "jump",
        title: "Open a story or profile directly",
        body: [
          "Some text names a page outright, so the box offers to open it instead of searching: an item number written with **#**, for example **#8863**; a name written with **@**, for example **@pg**; or a pasted Hacker News link such as **https://news.ycombinator.com/item?id=8863**. The list under the box then holds a single row, and nothing is sent to search, so it also works offline for anything already cached.",
          "A number without **#**, for example **1984**, is still searched as words.",
        ],
        shot: { file: "search-jump.webp", alt: "A Hacker News link pasted into the search box, with one row under it: “Open item #47100184 · Press Enter to open it”" },
        controls: [
          { icon: "thread", name: "Open item #…", how: "Click or press Enter", does: "Opens that story or comment." },
          { icon: "user", name: "Open …'s profile", how: "Click or press Enter", does: "Opens their profile." },
        ],
      },
      {
        id: "offline",
        title: "Searching offline",
        body: [
          "While HackerNewt is [offline](/docs/live-updates/#offline), search looks through the posts already on your computer instead: every story and comment loaded lately, and your [saved](/docs/saved/) threads. The line above the results says so, for example **2 posts on this computer · offline**. **by:name**, Stories or Comments, Top or Latest, and the date button all work the same way, and so does **Show more results**.",
          "When nothing on your computer matches, the list says **Search needs a connection**. Either way your words stay in the box, and once Hacker News answers the search runs again over everything. Item numbers with **#**, names with **@** and Hacker News links still open, and so does anything cached.",
          "If HackerNewt is online but search doesn't respond, the list says **Search didn't answer** with a button to try again.",
        ],
        shot: { file: "search-offline.webp", alt: "Offline, “local-first sync” finds 2 posts on this computer: the Show HN: Driftwood story and a comment on it" },
        controls: [
          { name: "Posts on this computer", how: "Read", does: "The count line while offline. Results open like any others; a thread shows what's cached of it." },
          { icon: "bookmark", name: "Read saved posts", how: "Click", does: "Shown when nothing here matches. Opens [Saved](/docs/saved/), where every saved post reads in full offline." },
          { icon: "refresh", name: "Check now", how: "Click", does: "Shown when nothing here matches. Asks Hacker News right away whether it answers; the search runs over everything as soon as it does." },
          { icon: "refresh", name: "Try again", how: "Click", does: "Shown when search didn't answer while online. Runs the search again." },
        ],
      },
    ],
  },
  {
    slug: "score-trends",
    kind: "feature",
    title: "Score trends",
    subtitle: "How a story's points and comments grew",
    icon: "trend",
    tone: "text-ember",
    group: "Reading",
    intro: "Every story shows a small line of its points since it was posted, and its page shows how its points and comments grew, hour by hour. You can see at a glance whether a story is still climbing or has levelled off.",
    hero: { file: "thread.webp", alt: "A story page with the “How this story grew” card: points and comments as two lines from when it was posted until now" },
    blocks: [
      {
        id: "line",
        title: "The line beside the points",
        body: [
          "At the right end of each story's row of buttons a small orange line shows its points from when it was posted until now. The number next to it, for example **+28**, is how many points it gained in the last hour. A story that gained nothing in the last hour shows the line alone.",
          "The number counts only what HackerNewt saw: it appears once HackerNewt has watched the story for an hour, or straight away for a story posted less than an hour ago (every story starts at 1 point). Until then the line shows alone and the tooltip says HackerNewt hasn't watched it for an hour yet.",
          "It appears wherever a story is shown as a card: the Top, New and Best feeds, a story's page, Saved, Watching, profiles, site views and Following. The Ask HN, Show HN and Jobs boards list stories in their own compact rows, without it.",
        ],
        shot: { file: "feed.webp", alt: "Top Stories, with a small orange trend line and “+28” at the right end of the first story's buttons" },
        controls: [
          { icon: "trend", name: "Trend line", how: "Hover", does: "Shows the change in words, for example “Points since it was posted: +28 in the last hour”." },
          { name: "+28", does: "Points gained in the last hour. The same number ranks stories on the [Rising](/docs/rising/) page." },
        ],
      },
      {
        id: "story-page",
        title: "How this story grew",
        body: [
          "A story's page has a card under the post with two larger charts: **Points** in orange and **Comments** in teal. Each shows today's total in large type, the change in the last hour, and a line from **Posted 6h ago** on the left to **Now** on the right.",
        ],
        controls: [
          { icon: "upvote", name: "Points", does: "The total, the change in the last hour (for example “+28 in the last hour”), and the line." },
          { icon: "comment", name: "Comments", does: "The same for comments, counting every reply in the thread." },
          { name: "Watched for 4h 11m · 23 updates", does: "How long HackerNewt has followed this story, and how many times its numbers changed in that time." },
          { name: "Dashed start", does: "Until HackerNewt first saw the story, the line is a straight guess from 1 point and no comments at the moment it was posted. The note under the charts says how long that stretch is, for example “first saw this story 1h 47m after it was posted”." },
        ],
      },
      {
        id: "front-page",
        title: "Time on the front page",
        body: [
          "Under the charts, a line with a rocket says when the story reached the front page (the first 30 of Top Stories), its best rank, and how long it stayed, for example **Reached the front page 11h ago · best #4 · stayed 7h 30m**, or while it's still there, **On the front page now at #9 · best #4 · there for 2h so far**.",
          "HackerNewt notes the ranks each time it loads Top Stories, so it knows only what it saw while running; a gap of more than an hour and a half starts a new stay. Records are kept for 14 days.",
        ],
        shot: { file: "front-page.webp", alt: "The How this story grew card with the line “Reached the front page 11h ago · best #4 · stayed 7h 30m” under the charts" },
      },
      {
        id: "where",
        title: "Where the numbers come from",
        body: [
          "Hacker News doesn't keep a history of scores, so HackerNewt writes its own. Every time a fresh copy of a story arrives (the live stream, opening a feed, or opening the story) and its points or comments have changed, it notes the time and both numbers. A story seen for the first time starts with one note, and its line fills in as more arrive.",
          "Notes less than a minute apart are merged. Each story keeps up to 96 notes; past that, the two closest together are merged, so older stretches lose detail before recent ones. A story not seen for 14 days is forgotten, and **Clear cache** in Settings → Data & sync removes every story's history. It's kept in `hackernewt.redb` (see [Files and folders](/docs/files/)) and never leaves your computer.",
        ],
        tip: "Leave HackerNewt running with the live stream on and the lines get more detail: every change is noted as it happens.",
      },
      {
        id: "off",
        title: "Turning them off",
        controls: [{ icon: "trend", name: "Score trends", how: "Click", does: "Settings → [Data & sync](/docs/data/): hides the small lines and the story page card. History is still written, so the lines are complete when you turn them back on." }],
      },
    ],
  },
  {
    slug: "rising",
    kind: "feature",
    title: "Rising",
    subtitle: "The stories climbing fastest right now",
    icon: "trend",
    tone: "text-ember",
    group: "Reading",
    intro: "Rising ranks stories by how many points they gained in the last hour, so you can catch a story while it's taking off instead of after it reaches the top. Hacker News has no such list; HackerNewt builds it from the [score history](/docs/score-trends/#where) it keeps.",
    hero: { file: "rising.webp", alt: "The Rising page: “Climbing fastest”, 16 stories climbing, each card topped with its place and points gained, for example “#1 +30 points in the last hour”" },
    blocks: [
      {
        id: "open",
        title: "Opening it",
        controls: [
          { icon: "trend", name: "Rising", how: "Click", does: "The row under Jobs in the left panel. Like a feed, it starts a fresh back history. Its second line counts the stories climbing fast, for example **5 climbing fast**: those that gained at least the points chosen under **Climbing fast means** in the last hour (see [Rising alerts](#alerts)), counted every 2 minutes and at once when you change that choice. With none, it reads “Climbing fastest right now”." },
          { name: "7", how: "Key", does: "Opens Rising while the middle panel has focus, next to 1–6 for the feeds. See [Keyboard shortcuts](/docs/shortcuts/)." },
          { icon: "command", name: "Command palette", how: "Ctrl+P", does: "Type “rising”. See [Command palette](/docs/command-palette/)." },
        ],
      },
      {
        id: "page",
        title: "What it shows",
        body: [
          "Up to 30 stories, the one that gained the most points first, as cards in columns with their top replies under them, like a site page or Saved. Each card is topped with its place and gain, for example **#1 · +30 points in the last hour**, and its own trend line shows the shape of the climb.",
        ],
        controls: [
          { icon: "trend", name: "Climbing fastest", does: "The header: how many stories are climbing (“16 stories climbing”, or “The 30 stories climbing fastest” when there are more than fit), and what they're ranked by." },
          { name: "#1 · +30 points in the last hour", does: "The story's place and the points it gained in the last hour. Click anywhere on the card below it to open the story." },
          { icon: "refresh", name: "Rankings updated · show", how: "Click", does: "The order is checked again every 2 minutes. A new order waits behind this pill in the header, so cards don't move while you read; click it to take it." },
        ],
      },
      {
        id: "keys",
        title: "Reading from the keyboard",
        body: [
          "Click the page once, or open it with **7**, and the reading keys work as in a feed. The selected story gets an orange outline; the page scrolls when its top is out of view, and stays put while it's already on screen.",
        ],
        shot: { file: "rising-keys.webp", alt: "Rising with the second story, “Ask HN: What's a tool you built for yourself”, outlined in orange after pressing j twice" },
        controls: [
          { name: "Next story", how: "J  ↓", does: "Selects the next place: #1, then #2, #3 and on, across the columns." },
          { name: "Previous story", how: "K  ↑", does: "Selects the place before." },
          { name: "Open the story", how: "Enter", does: "Opens the selected story's page." },
          { name: "Open the link", how: "O", does: "Opens the selected story's link in your browser and marks it read." },
        ],
        tip: "The selection follows the story, not the place: take a new order with **Rankings updated · show** and the same story stays selected wherever it moved.",
      },
      {
        id: "alerts",
        title: "Rising alerts",
        body: [
          "HackerNewt can tell you when a story starts climbing fast, so you don't have to keep the page open. Turn on **Notify me when a story climbs fast** in **Settings → Data & sync → Rising** and choose how fast counts: **+25**, **+50**, **+100** or **+200** points in the last hour.",
          "Every 2 minutes HackerNewt measures the stories whose points moved in the last hour, the same way this page ranks them. When one passes your choice and no HackerNewt window is in front, a notification says, for example, **Climbing fast: +120 points in the last hour**, with the story's title under it. Clicking it brings HackerNewt forward and opens the story. When more than three pass at once, one notification says how many are climbing and names the fastest; clicking it opens Rising.",
          "Each story is announced once, and not again for 12 hours. Stories already climbing when HackerNewt starts, or when you turn alerts on, aren't announced: you'd see them on this page anyway. While a HackerNewt window is in front nothing is announced; a story still climbing past your choice when you switch away is announced then.",
        ],
        shot: { file: "settings-rising.webp", alt: "Settings, Data & sync: the Rising card with “Notify me when a story climbs fast” on and +25 chosen under “Climbing fast means”; in the left panel the Rising row reads “5 climbing fast”" },
        controls: [
          { icon: "trend", name: "Notify me when a story climbs fast", how: "Click", does: "Off by default." },
          { name: "Climbing fast means", how: "Click", does: "+25, +50 (default), +100 or +200 points gained in the last hour. The count on the Rising row uses it too, even with alerts off." },
        ],
        tip: "Alerts only know about stories HackerNewt has seen: the ones in feeds you've opened and stories that came in on the live stream. If notifications never appear, check that HackerNewt is allowed in your system's notification settings.",
      },
      {
        id: "counts",
        title: "What counts",
        body: [
          "Only gains HackerNewt saw count. A story posted less than an hour ago counts in full, because every story starts at 1 point. An older story counts once HackerNewt has watched it for at least an hour; the dashed guess before it first saw a story never counts.",
          "Stories and polls are ranked; jobs have no points and never appear. Deleted and dead stories are left out.",
          "So the page fills in as HackerNewt runs. Right after the first launch it may show only new stories, or say that **no story has gained points in the last hour yet**. Open a feed or two and leave HackerNewt running: stories you've seen in the last hour, in any feed, are all candidates.",
        ],
        tip: "Rising works even with Score trends turned off in Settings: the history is always written, only the lines are hidden.",
      },
    ],
  },
  {
    slug: "digest",
    kind: "feature",
    title: "Daily digest",
    subtitle: "The top stories you missed",
    icon: "news",
    tone: "text-ember",
    group: "Reading",
    intro:
      "Away for a day? The Daily digest lists the last day's top stories that you haven't opened, from the front page and Best, most points first, at most 20. It can also come as one notification a day, at an hour you pick.",
    hero: { file: "digest.webp", alt: "The Daily digest page: 10 top stories of the last day you haven't opened, as conversation cards, with a Daily notification button in its header" },
    blocks: [
      {
        id: "page",
        title: "The page",
        body: [
          "Open **Daily digest** in the left panel, under Rising (“Top stories you missed”), or from the [command palette](/docs/command-palette/). Its header says how many stories it found, for example **10 top stories of the last day you haven't opened**. Stories your [mute rules](/docs/mute-highlight/) hide are left out, and so is anything you've read, so the list shrinks as you catch up.",
          "Each story is a conversation card. The [reading keys](/docs/shortcuts/#reading) work: **j** and **k** select, **Enter** opens the thread and **o** the link.",
        ],
        controls: [
          { icon: "news", name: "Daily digest (left panel)", how: "Click", does: "Opens the page." },
          { icon: "clock", name: "Daily notification", how: "Click", does: "Opens **Settings → Account**, where the [notification](#notification) is set." },
        ],
      },
      {
        id: "notification",
        title: "The daily notification",
        body: [
          "Turn on **Daily digest** in **Settings → Account** and once a day HackerNewt sends a notification with how many top stories you missed and the top one, for example **Your daily digest: 12 top stories you missed**. If HackerNewt starts later in the day than the hour you picked, it comes then. It never comes twice in one day, and [quiet hours](/docs/account/#quiet-hours) hold it like any other notification. Clicking it opens the page.",
        ],
        shot: { file: "settings-digest.webp", alt: "Settings, Account: the Daily digest card switched on, At 08:00, and Open Daily digest" },
        controls: [
          { icon: "news", name: "Daily digest", how: "Click", does: "Turns the notification on or off. Off by default." },
          { icon: "clock", name: "At", how: "Click", does: "A menu of the hours of the day, on your computer's clock; 08:00 when first turned on." },
          { icon: "news", name: "Open Daily digest", how: "Click", does: "Opens the page, any time." },
        ],
      },
    ],
  },
  {
    slug: "custom-feeds",
    kind: "feature",
    title: "Your own feeds",
    subtitle: "A feed narrowed to the words you care about",
    icon: "funnel",
    tone: "text-violet",
    group: "Reading",
    intro:
      "Save any feed narrowed to words you type, for example Top Stories about **sqlite, postgres**, and it gets a row of its own in the left panel. Its page lists only the stories whose title or site holds one of your words, in the feed's own order.",
    hero: { file: "custom-feed.webp", alt: "A feed of your own, “Databases & caches”: 2 stories match from Top Stories for cache, sqlite, postgres, redis, database, with Words…, Rename… and Remove" },
    blocks: [
      {
        id: "save",
        title: "Saving a feed",
        body: [
          "In any feed's header, click the **funnel** (“Save as a feed of your own…”). Type the words to narrow it to, separated by commas, for example **rust, sqlite, wasm**, or ***** for every story, and click **Save feed**. The feed's [minimum points](/docs/feeds/#min-points) come along, so **100+ points** stays part of it. Its page opens at once, named after your words; [rename](#page) it any time.",
        ],
        shot: { file: "custom-feed-save.webp", alt: "Top Stories with the dialog “A feed of Top Stories stories matching…” open under the funnel button, the words box empty, with Cancel and Save feed" },
        controls: [
          { icon: "funnel", name: "Funnel", how: "Click", does: "Opens the dialog for the feed you're on." },
          { name: "Words", how: "Type", does: "Commas between them. A story matches when its title or site holds any of them; capitals don't matter." },
          { name: "Save feed", how: "Click  Enter", does: "Saves it and opens its page. **Cancel** or **Esc** closes the dialog." },
        ],
      },
      {
        id: "left",
        title: "In the left panel",
        body: [
          "Your feeds get a **YOUR FEEDS** section under the feeds. Each row has its name and what it narrows, for example **Top Stories · rust, sqlite · 100+ points**.",
        ],
        controls: [
          { icon: "funnel", name: "A feed", how: "Click", does: "Opens its page." },
          { icon: "close", name: "×", how: "Click", does: "Removes the feed (“Remove this feed”). The message says **Removed …**, with **Undo**." },
        ],
      },
      {
        id: "page",
        title: "A feed's page",
        body: [
          "The header names the feed, how many stories match, and what it narrows, for example **2 stories match** · **Top Stories · cache, sqlite, postgres. Updated each time you open it.** Stories keep the order of the feed they come from; your [mute rules](/docs/mute-highlight/) apply too. The [reading keys](/docs/shortcuts/#reading) work as in any feed.",
        ],
        controls: [
          { icon: "pencil", name: "Words…", how: "Click", does: "Change the words; ***** means every story." },
          { icon: "type", name: "Rename…", how: "Click", does: "Give it another name." },
          { icon: "close", name: "Remove", how: "Click", does: "Removes it, with **Undo**." },
        ],
        tip: "Your feeds are kept on this computer, and go along with [folder sync](/docs/data/#sync) to your other computers.",
      },
      {
        id: "rss",
        title: "An RSS file",
        body: [
          "Want a feed of your own in your feed reader? **RSS file…** on its page asks where to save it (`<feed name>.xml`, in Documents to start with), writes the feed there at once and then writes it again every 15 minutes while HackerNewt runs. Any feed reader that reads a local file, or a folder that Dropbox or Syncthing keeps in step, can subscribe to it.",
          "Each story links to its article (or its thread, for a post without a link), with its Hacker News thread as the comments, and says its points, comments and poster. The file holds up to 50 stories, the ones the page shows.",
        ],
        controls: [
          { icon: "news", name: "RSS file…", how: "Click", does: "Pick where to save the file; the message says how many stories went in." },
          { icon: "news", name: "RSS file (lit)", how: "Click", does: "Once a file is set: its tooltip names the file, and its menu has **Write it again now**, **Show the folder** and **Stop updating the file** (the file stays)." },
        ],
      },
    ],
  },
  {
    slug: "command-palette",
    kind: "feature",
    title: "Command palette",
    subtitle: "Go anywhere and do anything from the keyboard",
    icon: "command",
    tone: "text-violet",
    group: "Reading",
    intro: "Press **Ctrl+P** (**⌘P** on macOS) and type a few letters to jump to any page, settings tab, collection, person you follow or story you've loaded, or to run an action such as switching the theme.",
    hero: { file: "palette.webp", alt: "The command palette over Top Stories, listing pages with their shortcut keys" },
    blocks: [
      {
        id: "open",
        title: "Opening it",
        controls: [
          { icon: "command", name: "Command palette", how: "Ctrl P", does: "Opens the palette from anywhere in the app (**⌘P** on macOS). **Ctrl+Shift+P** works too. Pressing it again closes it." },
          { icon: "command", name: "Palette button", how: "Click", does: "The square button with a prompt sign in the title bar, left of the settings gear (tooltip “Command palette (Ctrl+P)”)." },
        ],
      },
      {
        id: "list",
        title: "What's in the list",
        body: [
          "With nothing typed, the list starts with what you ran recently (up to five, for this session) and your pinned threads, then every page and setting. Each row has an icon, a name, a line about it, its keyboard shortcut if it has one, and a tag on the right saying what it is.",
        ],
        shot: { file: "palette-pinned.webp", alt: "The command palette with nothing typed: the pinned Driftwood thread on top, tagged Pinned, with “Pinned thread, at the top of the left panel”, then the pages" },
        controls: [
          { icon: "nav-top", name: "Page", does: "Top, New, Best, Ask HN, Show HN, Jobs, Rising, Daily digest, Past front pages, Who is hiring, Saved, Watching, History, Highlights, Inbox, Following, Live, Profile updates, Submit a story and Settings." },
          { icon: "settings", name: "Setting", does: "Each settings tab, for example **Settings: Data & sync**." },
          { icon: "sun", name: "Action", does: "**Switch to light theme** (or dark), **Larger text**, **Smaller text** and **Default text size**, **Turn split view on** (or off), **Focus mode** (or **Leave focus mode**, see [Focus mode](/docs/appearance/#focus)), **Go back** and **Go forward** when there's somewhere to go, **Next thread tab**, **Previous thread tab** and **Close this thread tab** while two or more [tabs](/docs/split-view/#tabs) are open, **Mark … as read** on a feed (see [Hide read](/docs/feeds/#hide-read)), and the search and open actions described below." },
          { icon: "folder", name: "Collection", does: "Each of your [collections](/docs/saved/), with how many items it holds." },
          { icon: "pin", name: "Pinned", does: "Each [pinned thread](/docs/appearance/#pinned), listed after what you ran recently, and found by its title when you type." },
          { icon: "user-check", name: "Person", does: "Everyone you [follow](/docs/following/)." },
          { icon: "quill", name: "Draft", does: "Each reply you started and didn't send, for example **Reply: We have a few thousand notes too…**; it opens the thread, where the box has your text. Type **draft** or **reply** to find them. See [Unsent replies](/docs/account/#drafts)." },
          { icon: "swap", name: "Switch to @name", does: "An Action for each [other account](/docs/account/#accounts) signed in on this computer." },
          { icon: "tag", name: "Tag", does: "Each tag on your [saved posts](/docs/saved/#tags), for example **#rust** with **Tag · 2 saved posts**: it opens Saved showing only the posts with that tag. Each [highlight tag](/docs/highlights/#tags) too, with **Highlight tag · 3 passages**: it opens Highlights showing only those. See [Tags](#tags)." },
          { icon: "nav-top", name: "Story", does: "Stories already loaded in this session whose title contains the words you type, with their points, comments and author. Up to eight." },
        ],
      },
      {
        id: "typing",
        title: "Typing",
        body: [
          "Each word you type must appear in a row's name, either whole or as letters in order: **stg** finds **Settings**, and **new stor** finds **New stories**. Names that start with your word rank first. The line under a name, and story titles, must contain your words whole.",
          "Some text is read as a place to go and gets a row of its own at the top:",
        ],
        shot: { file: "palette-search.webp", alt: "The command palette with “notes” typed: two loaded stories match, then “Search Hacker News for notes”" },
        controls: [
          { icon: "thread", name: "#8863 or 8863", does: "**Open item #8863**: a story or comment by its number." },
          { icon: "link", name: "A news.ycombinator.com link", does: "**Open this Hacker News link**: the item or profile it points to." },
          { icon: "user", name: "@name", does: "**Open name's profile**." },
          { icon: "globe", name: "A site, like github.com", does: "**Stories from github.com**: the [site view](/docs/domains/)." },
          { icon: "search", name: "Anything", does: "The last row is always **Search Hacker News for “…”**, which puts your words into the [search box](/docs/search/) and shows its results." },
        ],
      },
      {
        id: "tags",
        title: "Tags",
        body: [
          "Type a tag's name, with or without **#**, and its row comes up, tagged **Tag**. Running it opens [Saved](/docs/saved/#tags) with only the posts carrying that tag, or [Highlights](/docs/highlights/#tags) with only those passages, the tag's chip lit as if you'd clicked it there. Clicking the chip again shows everything.",
          "With nothing typed, the tags you used last come first, before the pages: up to five, the latest at the top, each marked **Recent tag**, for example **#rust · Recent tag · 2 saved posts**. A tag counts as used when you open it here, pick it in a tag row on Saved or Highlights, or put it on a post with [T](/docs/saved/#tag-keys). A tag that no post or passage carries any more drops out.",
        ],
        shot: { file: "palette-tags.webp", alt: "The command palette with “rust” typed: the row #rust, Tag · 2 saved posts, tagged Tag, above stories about Rust and Search Hacker News for rust" },
        controls: [
          { icon: "tag", name: "#tag · Tag · N saved posts", how: "Enter  Click", does: "Opens Saved showing only posts with that tag." },
          { icon: "highlight", name: "#tag · Highlight tag · N passages", how: "Enter  Click", does: "Opens Highlights showing only passages with that tag." },
        ],
      },
      {
        id: "recent-tags",
        title: "Recent tags",
        body: [
          "Open the palette with nothing typed and your recent tags head the list, so the tag you keep coming back to is **Ctrl+K**, **Enter** away.",
        ],
        shot: { file: "palette-recent-tags.webp", alt: "The command palette with nothing typed: #rust (Recent tag · 2 saved posts), #sync (Recent tag · 4 passages) and #local-first (Recent tag · 1 saved post) above Top stories, New stories and the other pages" },
        controls: [
          { icon: "tag", name: "#tag · Recent tag · N saved posts", how: "Enter  Click", does: "Opens Saved with that tag." },
          { icon: "highlight", name: "#tag · Recent tag · N passages", how: "Enter  Click", does: "Opens Highlights with that tag." },
        ],
      },
      {
        id: "keys",
        title: "Moving and choosing",
        controls: [
          { name: "Move", how: "↑ ↓", does: "Moves the highlight; the list scrolls to keep it in view. **Tab** and **Shift+Tab** do the same." },
          { name: "Open", how: "Enter", does: "Runs the highlighted row and closes the palette." },
          { name: "A row", how: "Click", does: "Runs it. Moving the pointer over a row highlights it." },
          { name: "Close", how: "Esc", does: "Closes without doing anything, as does clicking outside the palette. The cursor goes back where it was." },
          { name: "×", how: "Click", does: "Clears what you typed." },
        ],
      },
    ],
  },
];
