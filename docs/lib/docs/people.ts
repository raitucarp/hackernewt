import type { DocPage } from "@/lib/types";

export const people: DocPage[] = [
  {
    slug: "profiles",
    title: "Profiles",
    subtitle: "Karma, age, about and recent activity",
    icon: "user",
    tone: "text-violet",
    group: "People",
    intro: "Click any name or avatar to open that person's profile: who they are, and their 30 latest posts as conversation cards with the replies they got.",
    hero: { file: "profile.webp", alt: "A profile with the user's recent posts and their replies" },
    blocks: [
      {
        id: "header",
        title: "The header",
        body: [
          "A banner, a large avatar, the name and **@name**, the about text (links preview on hover), **Joined {month year}**, karma and number of submissions.",
          "Every person gets their own banner: two soft colours and a quiet pattern (stripes, dots, rings, waves, peaks or crosses), both picked from the username. The same name always gets the same banner, here and in profile cards.",
        ],
        controls: [
          { icon: "globe", name: "View on HN", how: "Click", does: "Opens the profile on news.ycombinator.com." },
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
          "Their newest 30 stories and comments, each as a conversation card: the post, then up to three of the replies it got, each followed one reply per level. Cards fill the columns by height, so nothing leaves a hole.",
        ],
      },
      {
        id: "hover-card",
        title: "Profile cards on hover",
        body: ["Rest the pointer on any avatar (in a post, the Profile updates strip or your account row) and a card opens with their banner, karma, submissions, join date and the start of their about. Click the name block in it to open the profile."],
        shot: { file: "hovercard.webp", alt: "A profile card shown while hovering an avatar" },
      },
    ],
  },
  {
    slug: "live",
    title: "Live activity",
    subtitle: "Who's active and what's new, right now",
    icon: "pulse",
    tone: "text-live",
    group: "People",
    intro:
      "The right panel follows Hacker News as it happens: faces of people whose profiles just changed, and every new story and comment. Both headers open a full page in the middle. Updates arrive every second, so nothing moves while you read: new ones wait behind a pill.",
    hero: { file: "live.webp", alt: "The Live activity page: new stories and comments as conversation cards, with a “6 new updates · show” pill" },
    blocks: [
      {
        id: "profile-updates",
        title: "Profile updates",
        body: ["Up to 24 faces of people who just posted or changed their profile, newest first, with **{n} now** in the header."],
        controls: [
          { icon: "users", name: "Profile Updates header", how: "Click", does: "Opens the **Profile Updates** page in the middle (tooltip “Open as a page”)." },
          { icon: "user", name: "A face", how: "Hover", does: "Shows their profile card." },
          { icon: "user", name: "A face", how: "Click", does: "Opens their profile." },
        ],
      },
      {
        id: "profiles-page",
        title: "The Profile Updates page",
        body: [
          "Every recently changed profile as a card in a masonry: banner, avatar, name and **@name**, karma, submissions, join date and the start of their about. A line on top says **Live · {n} profiles changed lately**, and a bar under it [filters and sorts](#profiles-filters) them.",
          "Profiles that change after you opened the page wait behind **{n} new profiles · show**.",
        ],
        shot: { file: "profiles.webp", alt: "The Profile Updates page: profile cards with patterned banners in three columns" },
        controls: [
          { name: "{n} new profiles · show", how: "Click", does: "Adds the waiting profiles and goes back to the top." },
          { name: "A name", how: "Click", does: "Opens that profile." },
          { icon: "user", name: "An avatar", how: "Hover", does: "Shows their profile card." },
        ],
      },
      {
        id: "profiles-filters",
        title: "Filter and sort profiles",
        body: [
          "A bar above the cards picks who to show and in what order. Each filter shows how many of the profiles on the page it matches, and the line on top becomes **Live · {n} of {total} profiles changed lately** while one is on.",
          "**People you know** are you, people who replied to you (from the [Inbox](/docs/inbox/)), and authors of posts you [saved](/docs/saved/). Profiles still loading wait at the end of a sorted list.",
          "Your choice is remembered, and applies to the waiting profiles too when you show them.",
        ],
        shot: { file: "profiles-filtered.webp", alt: "The Profile Updates page filtered to People you know and sorted by karma: three profile cards" },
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
      {
        id: "live-activity",
        title: "Live activity",
        body: [
          "The latest 80 new stories and comments, newest at the top, with **{n} updates** in the header. A reply to a comment shows the comment above it, joined by a thread line.",
          "The first batch shows at once. After that, new items wait behind **{n} new updates · show** floating over the list, so what you're reading never moves.",
          "Every card works like everywhere else. Turn the column off in [Data & sync](/docs/data/) (“Live activity column”); it then says “Live activity is off”.",
        ],
        controls: [
          { icon: "pulse", name: "Live activity header", how: "Click", does: "Opens the **Live activity** page in the middle (tooltip “Open as a page”)." },
          { icon: "upvote", name: "{n} new updates · show", how: "Click", does: "Shows the waiting items and scrolls to the top." },
        ],
      },
      {
        id: "live-page",
        title: "The Live activity page",
        body: [
          "The same stream, full width: every new story and comment as a conversation card in a masonry, without the post a comment answers, under **Live · {n} new stories and comments**. Replies that come in later show up under their card.",
          "It has its own **{n} new updates · show** pill, independent of the side panel's.",
        ],
        controls: [{ icon: "upvote", name: "{n} new updates · show", how: "Click", does: "Shows the waiting items and goes back to the top." }],
      },
    ],
  },
];
