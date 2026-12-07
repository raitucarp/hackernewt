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
        body: ["A large avatar, the name and **@name**, the about text (links preview on hover), **Joined {month year}**, karma and number of submissions."],
        controls: [
          { icon: "globe", name: "View on HN", how: "Click", does: "Opens the profile on news.ycombinator.com." },
          { name: "The header", how: "Right-click", does: "**Copy username**, **Copy profile link**, **Open on Hacker News**, and **View as JSON** once loaded." },
        ],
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
        body: ["Rest the pointer on any avatar (in a post, the Profile updates strip or your account row) and a card opens with karma, submissions, join date and the start of their about. Click the name block in it to open the profile."],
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
    intro: "The right panel follows Hacker News as it happens: faces of people whose profiles just changed, and every new story and comment.",
    hero: { file: "feed.webp", alt: "The right panel with Profile updates and Live activity" },
    blocks: [
      {
        id: "profile-updates",
        title: "Profile updates",
        body: ["Up to 24 faces of people who just posted or changed their profile, newest first, with **{n} now** in the header."],
        controls: [
          { icon: "user", name: "A face", how: "Hover", does: "Shows their profile card." },
          { icon: "user", name: "A face", how: "Click", does: "Opens their profile." },
        ],
      },
      {
        id: "live-activity",
        title: "Live activity",
        body: [
          "The latest 80 new stories and comments, newest at the top, with **{n} updates** in the header. A reply to a comment shows the comment above it, joined by a thread line. If you've scrolled down, new items don't move what you're reading.",
          "Every card works like everywhere else. Turn the column off in [Data & sync](/docs/data/) (“Live activity column”); it then says “Live activity is off”.",
        ],
      },
    ],
  },
];
