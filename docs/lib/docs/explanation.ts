import type { DocPage } from "@/lib/types";

// Explanations: how things work and why they were built that way.
export const explanation: DocPage[] = [
  {
    slug: "live-updates",
    kind: "explanation",
    title: "How live updates work",
    subtitle: "Streams, polling, and why lists hold still",
    icon: "pulse",
    tone: "text-live",
    group: "Explanation",
    intro: "HackerNewt shows Hacker News as it changes, without ever moving what you're reading. Two ideas make that work: a live connection to the official API, and lists that hold their place until you ask for more.",
    blocks: [
      {
        id: "stream",
        title: "A stream, not a refresh",
        body: [
          "The official Hacker News API lives on Firebase, which can push changes over a long-lived connection (Server-Sent Events). In **Live stream** mode, HackerNewt opens one for each list it shows: the feed rankings, the job list, and two update feeds Hacker News publishes, `updates/items` (stories and comments that just changed) and `updates/profiles` (people who just posted or edited their profile). Changes arrive within about a second.",
          "**Polling** asks for the same lists on a timer instead, with fewer open connections. **Paused** asks for nothing and shows what's cached. Every list switches mode at once when you change it in [Data & sync](/docs/data/); the dot next to each list's status tells you which state it's in.",
        ],
      },
      {
        id: "offline",
        title: "When the network goes",
        body: [
          "Every request HackerNewt makes tells it whether Hacker News answered. When requests can't connect, or get no reply in time, the title bar shows **Offline · showing saved and cached** and each list's dot says **Offline**. Nothing on screen goes away: cached feeds, threads and profiles stay, and the posts you [saved](/docs/saved/) read in full, with their replies and articles.",
          "While offline, live lists stop reconnecting. Instead one quiet check asks Hacker News again, five seconds after the drop and then less often, up to once a minute. As soon as it answers, the badge goes and every list reconnects at once. Clicking the badge checks right away. A paused app stays paused: it never asks.",
        ],
        shot: { file: "offline.webp", alt: "The Saved page while offline: the title bar shows “Offline · showing saved and cached” beside the command palette button" },
      },
      {
        id: "offline-empty",
        title: "Pages with nothing cached",
        body: [
          "A feed, thread or profile you've never opened has nothing to show offline, for example on the very first launch without a network. Instead of loading placeholders that never fill, it says so: **Nothing cached for Top Stories yet**, or **this thread**, or **this profile**. The page fills in by itself once Hacker News answers. Panels say it in one line: **Offline. Jobs show up here once Hacker News answers.**, and the same for live activity and profile updates. Search looks through the posts already on your computer, and runs over everything again once Hacker News answers; see [Search](/docs/search/#offline).",
        ],
        controls: [
          { icon: "bookmark", name: "Read saved posts", how: "Click", does: "Opens [Saved](/docs/saved/), where every saved post reads in full offline." },
          { icon: "refresh", name: "Check now", how: "Click", does: "Asks Hacker News right away instead of waiting for the next check. The same as clicking the offline badge." },
        ],
        shot: { file: "offline-empty.webp", alt: "A thread that was never opened, while offline: “Nothing cached for this thread yet”, with Read saved posts and Check now buttons" },
      },
      {
        id: "held",
        title: "Lists that hold still",
        body: [
          "On a busy day the update feeds change every second. If every change were drawn at once, the card you're reading would slide away. So the live lists show the first batch as soon as it arrives, After that they only count what's new. Each item that isn't on screen and hasn't been shown before adds one to a pill at the top, for example **6 new updates · show** in Live activity or **6 new profiles · show** in Profile updates. Nothing moves until you click the pill.",
          "Feeds do the same with rankings: at the top of a feed a new order applies at once, but once you've scrolled, it waits behind **Rankings updated · show**. Scores, comment counts and replies on the cards you can see still update in place, because they don't move anything.",
        ],
      },
      {
        id: "cache",
        title: "Cached first, fresh after",
        body: [
          "Every list and item is written to a local database as it arrives. On the next launch, or when you go back to a page, the cached version is drawn immediately and the live data replaces it a moment later. That's why HackerNewt opens on your last view even offline. Stories and comments not fetched for 14 days are dropped, except the threads of the posts you [saved](/docs/saved/), which stay for as long as they're saved.",
        ],
      },
    ],
  },
  {
    slug: "about-badges",
    kind: "explanation",
    title: "Why badges look like this",
    subtitle: "HackerNewt's own, from public facts",
    icon: "medal",
    tone: "text-amber",
    group: "Explanation",
    intro: "Hacker News deliberately has no badges or ranks beyond karma. HackerNewt adds its own, in four families (how long the account has existed, karma, number of posts, and recent activity), only as a reading aid on your screen: nobody else sees them, and they don't change anything on Hacker News.",
    blocks: [
      {
        id: "facts",
        title: "Four public facts",
        body: [
          "Every badge comes from what any Hacker News profile already shows: when the account was made, its karma, how many stories and comments it has posted, and when its newest post was made. HackerNewt asks for that newest post separately when it loads a profile, which is why the activity badge can appear a moment after the others.",
          "The badges are worked out on your computer each time a profile is drawn, from the current time, so “Active today” turns into nothing as the day passes without needing a refresh. The exact steps are in the [Badges reference](/docs/badge-ladders/).",
        ],
      },
      {
        id: "design",
        title: "Quiet on purpose",
        body: [
          "A badge is a small chip with a glyph and a word, in a faint tint: bronze, silver, gold, then a soft violet for the top step. They're meant to answer “who is this?” at a glance (an old hand, a newcomer, someone posting right now) without turning a thread into a leaderboard. Hover one for the exact rule behind it.",
          "There's at most one badge per family, and the steps are far apart, so most people show two or three.",
        ],
      },
    ],
  },
  {
    slug: "reading-titles",
    kind: "explanation",
    title: "How the boards read titles",
    subtitle: "Questions, launches and job posts",
    icon: "type",
    tone: "text-violet",
    group: "Explanation",
    intro: "Ask HN, Show HN and job posts are just titles on Hacker News. The boards get their layout by reading those titles, with the rules below. When a title doesn't fit a rule, it is shown exactly as written.",
    blocks: [
      {
        id: "ask",
        title: "Questions",
        body: ["The [Ask HN board](/docs/ask-hn/) drops the leading “Ask HN” and the colon or dash after it. Everything else is shown as written. Its counts are Hacker News's own: points, direct replies (answers) and all comments (replies)."],
      },
      {
        id: "show",
        title: "Launches",
        body: [
          "The [Show HN board](/docs/show-hn/) drops a leading “Show HN” or “Launch HN”, then looks for the first separator in this order: ` – `, ` — `, ` - `, `: `, `, `. What comes before is the product's name and what follows is the tagline, as long as the name is six words or fewer and both parts have text. Otherwise the whole title is the name and there's no tagline. The tagline's first letter is capitalized.",
          "So “Show HN: Kelp – a visual diff for spreadsheets” reads as **Kelp** and “A visual diff for spreadsheets”, while “Show HN: I made a thing that does many different useful things” stays whole.",
        ],
      },
      {
        id: "jobs",
        title: "Job posts",
        body: [
          "The [Jobs board](/docs/jobs/) and the [Job board](/docs/job-board/) share one title parser. It finds a YC batch such as `(YC W25)` and takes the company from before it. After a hiring verb (“is hiring”, “is looking for”, “seeks”…) it reads the roles, split on “and”, “or”, “/” and commas, then a location (“in NYC”, or in brackets) and a tagline after a dash or “to”, “who”, “building” and similar words.",
          "From the roles it guesses a seniority (Intern, Junior, Founding, Head, Principal, Staff, Lead, Senior…) and an area (Engineering, Data, Product, Design, Research, Sales, Marketing, Operations, Support) by keywords, and a work mode (Remote, Hybrid, On-site) from words anywhere in the title. When nothing matches, that tag is simply left out; the whole title is shown as the role when no role can be found.",
        ],
      },
    ],
  },
  {
    slug: "privacy",
    kind: "explanation",
    title: "Privacy and the network",
    subtitle: "What HackerNewt talks to, and what it keeps",
    icon: "globe",
    tone: "text-lagoon",
    group: "Explanation",
    intro: "HackerNewt has no account of its own, no server and no analytics. Everything it knows is on your computer, and it only talks to the services below.",
    blocks: [
      {
        id: "network",
        title: "Who it talks to",
        controls: [
          { icon: "pulse", name: "hacker-news.firebaseio.com", does: "The official Hacker News API: lists, stories, comments, profiles and the update feeds." },
          { icon: "search", name: "hn.algolia.com", does: "Hacker News search, for the search box and the [site view](/docs/domains/)." },
          { icon: "upvote", name: "news.ycombinator.com", does: "Only when you sign in, vote or reply. Your password is sent there and nowhere else." },
          { icon: "smile", name: "api.dicebear.com", does: "Avatars, drawn from the username alone. Off when **Show avatars** is off." },
          { icon: "link", name: "Linked pages", does: "When **Link previews** is on, the page a story links to (for its title, description and image) and its site icon." },
          { icon: "download", name: "api.github.com", does: "Once a day, the newest release, while **Check for updates** is on." },
        ],
      },
      {
        id: "kept",
        title: "What stays on your computer",
        body: [
          "The cache, your settings, your Hacker News session cookie (never your password), reading history, saved jobs, bookmarks, themes and logs, all in [two folders](/docs/files/). Nothing is uploaded anywhere.",
        ],
      },
    ],
  },
];
