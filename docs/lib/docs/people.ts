import type { DocPage } from "@/lib/types";

export const people: DocPage[] = [
  {
    slug: "profiles",
    kind: "feature",
    title: "Profiles",
    subtitle: "Karma, age, badges and recent activity",
    icon: "user",
    tone: "text-violet",
    group: "People",
    intro: "Click any name or avatar to open that person's profile: who they are, the badges they've earned, and their 30 latest posts as conversation cards with the replies they got.",
    hero: { file: "profile.webp", alt: "A profile with the user's badges and recent posts and their replies" },
    blocks: [
      {
        id: "header",
        title: "The header",
        body: [
          "A banner, a large avatar, the name and **@name**, a row of [badges](/docs/badges/), the about text (links preview on hover), **Joined {month year}**, karma and number of submissions.",
          "Every person gets their own banner: two soft colours and a quiet pattern (stripes, dots, rings, waves, peaks or crosses), both picked from the username. The same name always gets the same banner, here and in hover cards.",
        ],
        controls: [
          { icon: "globe", name: "View on HN", how: "Click", does: "Opens the profile on news.ycombinator.com." },
          { icon: "medal", name: "A badge", how: "Hover", does: "Says what earned it, e.g. “10,000 karma or more”." },
          { name: "The header", how: "Right-click", does: "**Copy username**, **Copy profile link**, **Open on Hacker News**, and **View as JSON** once loaded." },
        ],
      },
      {
        id: "pinned",
        title: "Pinned while you scroll",
        body: [
          "Once the header scrolls away, a slim bar stays at the top: the banner's colours behind a small avatar, the name, and karma, submissions and join date in one line, so you always know whose posts you're reading.",
        ],
        shot: { file: "profile-sticky.webp", alt: "A profile scrolled down, with the pinned bar showing the name, karma and join date" },
        controls: [{ icon: "globe", name: "View on HN", how: "Click", does: "Same as in the header: opens the profile on news.ycombinator.com." }],
      },
      {
        id: "activity",
        title: "Recent activity",
        body: [
          "Their newest 30 stories and comments, each as a conversation card: the post, then up to three of the replies it got, each followed one reply per level. Cards fill the columns by height, so nothing leaves a hole. Every card works like it does in a [feed](/docs/feeds/#story).",
        ],
      },
      {
        id: "hover-card",
        title: "Profile cards on hover",
        body: [
          "Rest the pointer on any avatar (in a post, the Profile updates strip or your account row) and a card opens with their banner, badges, karma, submissions, join date and the start of their about.",
        ],
        shot: { file: "hovercard.webp", alt: "A profile card shown while hovering an avatar" },
        controls: [
          { name: "Name and @name", how: "Click", does: "Opens the profile." },
          { icon: "medal", name: "A badge", how: "Hover", does: "Says what earned it." },
        ],
      },
    ],
  },
  {
    slug: "badges",
    kind: "feature",
    title: "Badges",
    subtitle: "Tenure, karma, posts and activity",
    icon: "medal",
    tone: "text-amber",
    group: "People",
    intro:
      "Small chips under a person's name sum up their account at a glance: how long they've been around, their karma, how much they post, and whether they're active. Hacker News has no badges; these are HackerNewt's own, worked out from public profile facts.",
    hero: { file: "profiles.webp", alt: "Profile tiles with badge rows such as Old guard, Notable and Active today" },
    blocks: [
      {
        id: "where",
        title: "Where they show",
        body: [
          "In the [profile header](/docs/profiles/#header), in [hover cards](/docs/profiles/#hover-card), and on every tile of the [Profile Updates page](/docs/profile-updates/). A person earns at most one badge per family, in this order: tenure, karma, posts, activity. Someone new with little karma may have none.",
        ],
      },
      {
        id: "families",
        title: "The four families",
        controls: [
          { icon: "shield", name: "Tenure", does: "How long ago the account was made: **Regular**, **Veteran**, **Old guard**, **Pioneer**. Accounts under a year old get **Newcomer** (a sprout) instead." },
          { icon: "medal", name: "Karma", does: "**Rising**, **Respected**, **Notable**, **Luminary**." },
          { icon: "quill", name: "Posts", does: "Stories and comments together: **Contributor**, **Prolific**, **Tireless**, **Archivist**." },
          { icon: "flame", name: "Activity", does: "When they last posted: **Active now**, **Active today**, **Active this week**, or **Dormant** (a moon) after a year of silence. It appears once their newest post has loaded." },
          { icon: "medal", name: "A badge", how: "Hover", does: "Says exactly what earned it." },
        ],
        tip: "The exact thresholds are in [Badges reference](/docs/badge-ladders/), and [Why badges look like this](/docs/about-badges/) explains how they're worked out.",
      },
      {
        id: "tiers",
        title: "Tiers and colours",
        body: [
          "The four steps of each ladder are tinted bronze, silver, gold and platinum (a soft violet), kept faint so a row of badges never shouts. Newcomer is a soft green, activity a mint green, and Dormant grey.",
        ],
      },
    ],
  },
  {
    slug: "profile-updates",
    kind: "feature",
    title: "Profile Updates",
    subtitle: "Who just posted or changed their profile",
    icon: "users",
    tone: "text-live",
    group: "People",
    intro:
      "Hacker News reports which profiles change, every second. The top of the right panel shows them as faces, and its header opens a full page of profile tiles you can filter and sort.",
    hero: { file: "profiles.webp", alt: "The Profile Updates page: profile tiles with badges in three columns" },
    blocks: [
      {
        id: "strip",
        title: "In the right panel",
        body: ["Up to 24 faces of people who just posted or changed their profile, newest first, with **{n} now** and a live dot in the header."],
        controls: [
          { icon: "users", name: "Profile Updates header", how: "Click", does: "Opens the **Profile Updates** page in the middle (tooltip “Open as a page”)." },
          { icon: "user", name: "A face", how: "Hover", does: "Shows their profile card." },
          { icon: "user", name: "A face", how: "Click", does: "Opens their profile." },
        ],
      },
      {
        id: "page",
        title: "The page",
        body: [
          "Every recently changed profile as a tile in a masonry. A tile has no banner: the face sits beside the name and **@name**, then the [badges](/docs/badges/), karma, submissions, join date and the start of their about. A line on top says **Live · {n} profiles changed lately**.",
          "Profiles that change after you opened the page wait behind **{n} new profiles · show**, so the tiles never move while you read.",
        ],
        controls: [
          { name: "A tile", how: "Click", does: "Opens that profile. The whole tile is clickable; its border lights up on hover." },
          { icon: "medal", name: "A badge", how: "Hover", does: "Says what earned it." },
          { icon: "upvote", name: "{n} new profiles · show", how: "Click", does: "Adds the waiting profiles and goes back to the top." },
        ],
      },
      {
        id: "filters",
        title: "Filter and sort",
        body: [
          "A bar above the tiles picks who to show and in what order. Each filter shows how many of the profiles on the page it matches, and the line on top becomes **Live · {n} of {total} profiles changed lately** while one is on. When nothing matches, the page says why.",
          "**People you know** are you, people who replied to you (from the [Inbox](/docs/inbox/)), and authors of posts you [saved](/docs/saved/). Profiles still loading wait at the end of a sorted list. Your choice is remembered, and applies to the waiting profiles too when you show them.",
        ],
        shot: { file: "profiles-filtered.webp", alt: "The Profile Updates page filtered to People you know and sorted by karma" },
        controls: [
          { name: "Everyone", how: "Click", does: "Shows every profile that changed lately." },
          { name: "People you know", how: "Click", does: "Shows only you, people who replied to you and authors of posts you saved." },
          { name: "Wrote an about", how: "Click", does: "Shows only profiles with an about text." },
          { name: "New accounts", how: "Click", does: "Shows only accounts made in the last year." },
          { name: "A filter", how: "Hover", does: "Says what it matches." },
          { name: "Latest", how: "Click", does: "Sorts as Hacker News reports them, most recently changed first." },
          { name: "Karma", how: "Click", does: "Sorts by karma, highest first." },
          { name: "Newest accounts", how: "Click", does: "Sorts by join date, youngest accounts first." },
          { name: "Oldest accounts", how: "Click", does: "Sorts by join date, oldest accounts first." },
        ],
      },
    ],
  },
  {
    slug: "live",
    kind: "feature",
    title: "Live activity",
    subtitle: "Every new story and comment, right now",
    icon: "pulse",
    tone: "text-live",
    group: "People",
    intro:
      "The lower right panel follows the stories and comments Hacker News reports as just posted or changed. Its header opens the same stream as a full page. Updates arrive every second, so nothing moves while you read: new ones wait behind a pill.",
    hero: { file: "live.webp", alt: "The Live activity page: new stories and comments as conversation cards, with a “6 new updates · show” pill" },
    blocks: [
      {
        id: "column",
        title: "In the right panel",
        body: [
          "The latest 80 of those stories and comments, newest at the top, with **{n} updates** in the header. A reply to a comment shows the comment above it, joined by a thread line.",
          "The first batch shows at once. After that, new items wait behind **{n} new updates · show** floating over the list, so what you're reading never moves. [How live updates work](/docs/live-updates/) explains why.",
          "Every card works like it does in a [feed](/docs/feeds/#story). Turn the column off in [Data & sync](/docs/data/) (“Live activity column”); it then says “Live activity is off”.",
        ],
        controls: [
          { icon: "pulse", name: "Live activity header", how: "Click", does: "Opens the **Live activity** page in the middle (tooltip “Open as a page”)." },
          { icon: "upvote", name: "{n} new updates · show", how: "Click", does: "Shows the waiting items and scrolls to the top." },
        ],
      },
      {
        id: "page",
        title: "The page",
        body: [
          "The same stream, full width: every new story and comment as a conversation card in a masonry, without the post a comment answers, under **Live · {n} new stories and comments**. Replies that come in later show up under their card.",
          "It has its own **{n} new updates · show** pill, independent of the side panel's.",
        ],
        controls: [{ icon: "upvote", name: "{n} new updates · show", how: "Click", does: "Shows the waiting items and goes back to the top." }],
      },
    ],
  },
];
