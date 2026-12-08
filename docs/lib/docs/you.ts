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
          { icon: "download", name: "Export", how: "Click", does: "Saves the collection on show, or every collection under **All**, to a file you choose (tooltip “Export as Markdown”). See [Export](#export)." },
          { icon: "folder", name: "Folder", how: "Click", does: "Shows `collections.json` in your file manager (“Show the collections file”)." },
        ],
        tip: "Bookmarks live in `collections.json` in the app's data folder; clearing the cache never touches them.",
      },
      {
        id: "export",
        title: "Export",
        body: [
          "Click the **download** button at the right of the bar and choose where to save. HackerNewt writes the collection you're looking at, or under **All** every collection, each under its own heading. A message at the bottom of the window says how many bookmarks it wrote, for example “Exported 4 bookmarks to Saved.md”.",
          "The file is **Markdown** unless its name ends in `.json`. In Markdown every bookmark is a link: a story links to its article, with its discussion on Hacker News beside it, and shows its points, comments, author and the day you saved it; a comment links to Hacker News and quotes its text. Paste it into a notes app or keep it as a reading list.",
          "Name the file with `.json` instead to get **JSON**: a list of collections, each with its bookmarks' `id`, `title`, `by`, `url`, `hn` (the discussion), `points`, `comments`, `text` and `saved` date, for scripts and other tools. Facts HackerNewt doesn't have for an item (one never loaded, for example) are left out.",
        ],
      },
    ],
  },
  {
    slug: "watching",
    kind: "feature",
    title: "Watching",
    subtitle: "New comments on the stories you care about",
    icon: "eye-on",
    tone: "text-amber",
    group: "You",
    intro:
      "Watch a story and HackerNewt keeps an eye on its comments for you. The Watching page lists every story you watch with how many comments you haven't read, a count on its row tells you when there are new ones, and a system notification can arrive while you're in another app. Watching happens only inside HackerNewt: nothing is sent to Hacker News.",
    hero: { file: "watching.webp", alt: "The Watching page: three watched stories as cards, topped with “4 new comments”, “2 new comments” and “Nothing new since you read it”" },
    blocks: [
      {
        id: "watch",
        title: "Watch a story",
        body: [
          "Click the **eye** in the row of buttons under any story or poll, in a feed, a thread, a profile, Saved or anywhere else a story's card appears. The eye fills in and turns amber, and a message at the bottom of the window confirms it, for example “Watching “Show HN: Driftwood”. New comments show on the Watching page.” You can also right-click the story and choose **Watch for new comments**.",
          "Comments and jobs have no eye: only stories and polls can be watched.",
        ],
        shot: { file: "watch.webp", alt: "A thread with the eye under the story lit in amber after clicking it, and a message confirming that the story is watched" },
        controls: [
          { icon: "eye", name: "Eye", how: "Click", does: "Starts watching the story (tooltip “Watch for new comments”). The comments it has now count as read." },
          { icon: "eye-on", name: "Lit eye", how: "Click", does: "Stops watching (tooltip “Stop watching”). The story leaves the Watching page." },
          { icon: "eye", name: "Watch for new comments / Stop watching", how: "Right-click a story", does: "The same as the eye, from the [item menu](/docs/menus/)." },
        ],
      },
      {
        id: "page",
        title: "The Watching page",
        body: [
          "Open it from the **Watching** row in the left panel, between **Saved** and **Following**, with the **8** key, or from the [command palette](/docs/command-palette/). Under its name the row says how many stories you watch, for example **3 stories**.",
          "Every story you watch is a card in columns, with its top replies under it, as on [Rising](/docs/rising/). Each card is topped with how many of its comments you haven't read, for example **4 new comments**, or **Nothing new since you read it**. Stories with new comments come first, the most first; the rest follow, newest watch first. While you're on the page cards keep their places, even as counts change. The header counts them, for example **3 stories · 2 with new comments**.",
        ],
        controls: [
          { icon: "eye", name: "Watching (left panel)", how: "Click", does: "Opens the Watching page. The eye fills in while the page is open. When watched stories have new comments, the row shows how many stories, for example **2 stories with new comments**, with a badge." },
          { name: "A card", how: "Click", does: "Opens the story, which marks its comments read." },
          { icon: "eye-on", name: "Lit eye on a card", how: "Click", does: "Stops watching; the card leaves the page." },
        ],
      },
      {
        id: "keys",
        title: "Reading from the keyboard",
        body: ["Click the page once, or open it with **8**, and the reading keys work as on [Rising](/docs/rising/#keys): the selected story gets an orange outline, and the page scrolls when its top is out of view."],
        controls: [
          { name: "Next story", how: "J  ↓", does: "Selects the next card, in page order across the columns." },
          { name: "Previous story", how: "K  ↑", does: "Selects the card before." },
          { name: "Open the story", how: "Enter", does: "Opens the selected story's page." },
          { name: "Open the link", how: "O", does: "Opens the selected story's link in your browser and marks it read. Its comments stay unread until you open the story itself." },
        ],
      },
      {
        id: "new-comments",
        title: "New comments",
        body: [
          "HackerNewt fetches every story you watch again every 2 minutes, and sooner when Hacker News reports one changed. Comments posted since you last opened a story in HackerNewt count as new; the ones it had when you started watching don't. Open the story and they count as read. If comments are deleted, the count goes down with them.",
          "Hacker News closes a story to new comments about two weeks after it was posted, so HackerNewt stops fetching a story 15 days after it was posted. It stays on the page until you stop watching it.",
        ],
      },
      {
        id: "notifications",
        title: "System notifications",
        body: [
          "When a story you watch gets new comments and no HackerNewt window is in front, a notification says, for example, **3 new comments on a story you watch**, with the story's title under it. When more than three stories get new comments at once, a single notification says, for example, **New comments on 5 stories you watch**, and names the busiest.",
          "Clicking a notification brings HackerNewt forward and opens that story, or the Watching page for the summary. Each new comment is announced once, also across restarts. While a HackerNewt window is in front there's no notification: the count on the Watching row shows it instead.",
        ],
        shot: { file: "settings-account.webp", alt: "Settings, Account: the Inbox, Following and Watching cards, with “Notify me about new comments on stories I watch” on" },
        controls: [
          { icon: "eye", name: "Watching N stories · Open Watching", how: "Click", does: "In **Settings → Account → Watching**: how many stories you watch; the button opens the Watching page." },
          { name: "Notify me about new comments on stories I watch", how: "Click", does: "On by default." },
        ],
        tip: "If notifications never appear, check that HackerNewt is allowed in your system's notification settings.",
      },
      {
        id: "empty",
        title: "Before you watch anything",
        body: ["The page says “You aren't watching any stories yet” and how to start: the eye under any story, or **Watch for new comments** in its right-click menu."],
        tip: "The stories you watch are kept in a small file, `watching.json`, in the app's data folder ([where it is](/docs/files/)). Clearing the cache never touches it.",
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
