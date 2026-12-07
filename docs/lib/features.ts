import type { AppIconName } from "@/components/ui/AppIcon";

export type Feature = { icon: AppIconName; tone: string; title: string; body: string; doc: string; shot?: string };

// What HackerNewt does, in the order a new reader meets it. `doc` is the
// docs page that explains it; `shot` a capture in public/shots.
export const features: Feature[] = [
  {
    icon: "pulse",
    tone: "text-live",
    title: "Live, not refreshed",
    body: "Rankings, scores and new comments stream in. If you've scrolled down, a re-rank waits behind a “Rankings updated” pill instead of moving the page.",
    doc: "feeds",
    shot: "feed.webp",
  },
  {
    icon: "thread",
    tone: "text-ember",
    title: "Conversations, not walls of text",
    body: "Every story and comment brings its replies along: up to three under it, one per level below, drawn flat like X. Cards flow into a masonry that stays level as the window resizes, and the story stays pinned on top while you read the replies.",
    doc: "threads",
    shot: "thread.webp",
  },
  {
    icon: "globe",
    tone: "text-lagoon",
    title: "Follow a site",
    body: "Click any domain to see every story Hacker News has from it, newest or most popular first.",
    doc: "domains",
    shot: "domain.webp",
  },
  {
    icon: "inbox",
    tone: "text-amber",
    title: "Hear back",
    body: "The Inbox collects new replies to your posts, which Hacker News never tells you about, and a system notification arrives while you're elsewhere.",
    doc: "inbox",
    shot: "inbox.webp",
  },
  {
    icon: "user",
    tone: "text-violet",
    title: "People at a glance",
    body: "Profiles show karma, age and recent activity as conversation cards under a banner of their own, and stay pinned on top as you scroll.",
    doc: "profiles",
    shot: "profile.webp",
  },
  {
    icon: "users",
    tone: "text-live",
    title: "Who's active, right now",
    body: "The right panel shows faces whose profiles just changed and everything new on HN. Open either as a full page: profile cards you can filter to people you know or sort by karma, or every new post as a conversation. New arrivals wait behind a pill, so nothing jumps.",
    doc: "live",
    shot: "profiles.webp",
  },
  {
    icon: "bookmark",
    tone: "text-rose",
    title: "Save and sort",
    body: "Bookmark anything into collections you name, and find it again with its replies, even offline.",
    doc: "saved",
    shot: "saved.webp",
  },
  {
    icon: "nav-jobs",
    tone: "text-lagoon",
    title: "A calm job board",
    body: "Who's Hiring and YC jobs as clean cards, with a quiet season mark for each YC batch. Filter by Remote, YC or Saved and by role, and apply in one click.",
    doc: "jobs",
  },
  {
    icon: "search",
    tone: "text-ember",
    title: "Search everything",
    body: "Ctrl+K searches every story and comment ever posted, by relevance or date, as you type.",
    doc: "search",
    shot: "search.webp",
  },
  {
    icon: "upvote",
    tone: "text-rose",
    title: "Vote and reply",
    body: "Sign in to upvote and reply from the app. Your password goes straight to news.ycombinator.com; only the session cookie is kept.",
    doc: "account",
  },
  {
    icon: "palette",
    tone: "text-violet",
    title: "Make it yours",
    body: "Nine themes plus your own JSON themes with live reload, any interface or code font, text from 11 to 20 px, and a face for every name.",
    doc: "appearance",
    shot: "light.webp",
  },
  {
    icon: "sync",
    tone: "text-lagoon",
    title: "Your network, your rules",
    body: "Live streaming, polling every 10 s to 1 h, or paused. Set comments per story, reply depth, columns and link previews.",
    doc: "data",
  },
  {
    icon: "keyboard",
    tone: "text-amber",
    title: "Keyboard-first",
    body: "j/k, Enter, o, n/p and number keys read the whole front page without touching the mouse.",
    doc: "shortcuts",
  },
];
