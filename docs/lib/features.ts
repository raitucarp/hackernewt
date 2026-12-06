import type { IconName } from "@/components/Icon";

export type Feature = { icon: IconName; title: string; body: string; tone: string };

// What HackerNewt does, in the order a new reader meets it.
export const features: Feature[] = [
  { icon: "pulse", tone: "text-live", title: "Live, not refreshed", body: "Rankings, scores and new comments stream in over Server-Sent Events. If you've scrolled down, a re-rank waits behind a “Rankings updated” pill instead of moving the page." },
  { icon: "thread", tone: "text-ember", title: "Context that stays put", body: "Each story's top comments sit right under it as reply chains. Scroll into one and the story header pins to the top, so you always know whose thread you're in." },
  { icon: "sparkles", tone: "text-amber", title: "Remembers what you read", body: "Read stories are dimmed, and a “+12 new” badge shows exactly how much a conversation has grown since your last visit." },
  { icon: "jobs", tone: "text-lagoon", title: "A calm job board", body: "Who's Hiring and YC jobs as clean cards. Filter by Remote, YC or Saved and by role, see location and seniority at a glance, and apply in one click." },
  { icon: "upvote", tone: "text-rose", title: "Vote, reply, hear back", body: "Upvote and reply from the app, and the Inbox badges new replies to your posts, which Hacker News never tells you about. Your password goes straight to news.ycombinator.com; only the session cookie is kept." },
  { icon: "palette", tone: "text-violet", title: "Make it yours", body: "Handmade dark and light themes, your own JSON themes with live reload, any interface or code font, and text size from 12 to 22 px." },
  { icon: "smile", tone: "text-amber", title: "Faces for every name", body: "Every user gets a DiceBear avatar. Pick from all 30 styles and tune background, colors, radius, rotation, offset and style-specific options." },
  { icon: "sync", tone: "text-lagoon", title: "Your network, your rules", body: "Choose live streaming, polling every 10 s to 1 h, or paused. Set comments per story, reply depth, link previews and the live column." },
  { icon: "browser", tone: "text-ember", title: "Links where you want them", body: "Open links in the system browser, a browser it finds for you, or any program, optionally in a private window." },
];
