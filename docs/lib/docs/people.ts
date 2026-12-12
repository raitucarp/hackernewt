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
    intro: "Click any name or avatar to open that person's profile: who they are, the badges they've earned, and their latest posts as conversation cards with the replies they got.",
    hero: { file: "profile.webp", alt: "A profile with the user's badges and recent posts and their replies" },
    blocks: [
      {
        id: "header",
        title: "The header",
        body: [
          "At the top: a banner, a large avatar, the name and **@name**, and a row of [badges](/docs/badges/). Under them: the person's about text (rest the pointer on a link in it to preview the page), when they joined (for example **Joined December 2017**), their karma and how many stories and comments they have posted.",
          "Every person gets their own banner: two soft colours and a quiet pattern (stripes, dots, rings, waves, peaks or crosses), both picked from the username. The same name always gets the same banner, here and in hover cards.",
        ],
        controls: [
          { icon: "search", name: "Search their posts", how: "Click", does: "Puts **by:name** in the [search box](/docs/search/#author) and lists their stories and comments, best first. Type words after it to search only what they wrote about something." },
          { icon: "globe", name: "View on HN", how: "Click", does: "Opens the profile on news.ycombinator.com." },
          { icon: "user-plus", name: "Follow", how: "Click", does: "Follows this person: their newest posts start showing on the [Following](/docs/following/) page, and a toast confirms it. The button then reads **Following**." },
          { icon: "user-check", name: "Following", how: "Click", does: "Stops following this person (tooltip “Stop following mirelle”). The button goes back to **Follow**." },
          { icon: "medal", name: "A badge", how: "Hover", does: "A tooltip says what earned it, for example “10,000 karma or more”." },
          { name: "The header", how: "Right-click", does: "Opens a menu: **Follow** (or **Stop following**), **Copy username**, **Copy profile link**, **Open on Hacker News**, and, once the profile has loaded, **View as JSON**." },
        ],
      },
      {
        id: "sparkline",
        title: "The last 30 days",
        body: [
          "Under the join date, a row of thin teal bars shows how much they posted on each of the last 30 days, today last, the taller the busier, with the total beside it: **55 posts in the last 30 days**, or **No posts in the last 30 days**. It counts stories and comments together, from Hacker News search, asked at most once an hour a person and only while their profile or card is showing. The same row is on their [hover card](#hover-card).",
          "When their posts bunch around one time of day, the line ends with it, on your computer's clock: **78 posts in the last 30 days · usually posts around 12:00**. It needs a handful of posts, most of them within an hour either side of that time, and says nothing otherwise.",
        ],
        shot: { file: "profile.webp", alt: "mirelle's profile header with a row of 30 thin bars under the join date, “78 posts in the last 30 days · usually posts around 12:00”, and the Karma line" },
        controls: [
          { icon: "chart", name: "A bar", how: "Hover", does: "The day and how many posts, for example **Yesterday: 4 posts**." },
        ],
      },
      {
        id: "karma",
        title: "Karma history",
        body: [
          "On the profile of the person your [Inbox](/docs/inbox/) watches, usually your own, a **Karma** line in the header draws how their karma grew, with the change since the first day recorded, for example **+1.1K since October 11**. HackerNewt records the karma once a day whenever it reads the profile, which it does every few minutes while it runs, and keeps a year. The line starts the day you start watching, so it fills in over time; with a single day recorded there's nothing to draw yet.",
        ],
        shot: { file: "profile.webp", alt: "mirelle's profile header with a Karma line climbing from 7.3K to 8.4K, “+1.1K since October 11”" },
      },
      {
        id: "pinned",
        title: "Pinned while you scroll",
        body: [
          "Scroll down until the name in the header has moved out of view, and a slim bar sticks to the top of the page. It shows a small avatar over the banner's colours, the name, and one line such as “8.4k karma · 14 submissions · Joined December 2017”, so you always know whose posts you're reading. Scroll back up and the bar goes away.",
        ],
        shot: { file: "profile-sticky.webp", alt: "A profile scrolled down, with the pinned bar showing the name, karma and join date" },
        controls: [
          { icon: "search", name: "Search their posts", how: "Click", does: "Same as in the header." },
          { icon: "globe", name: "View on HN", how: "Click", does: "Same as in the header: opens the profile on news.ycombinator.com." },
          { icon: "user-plus", name: "Follow / Following", how: "Click", does: "Same as in the header: follows this person, or stops following them." },
        ],
      },
      {
        id: "activity",
        title: "Recent activity",
        body: [
          "Under the header are their 30 newest stories and comments, each as a conversation card: the post, then up to three of the replies it got, each followed by its first reply, one per level. Each card goes into whichever column is shortest, so the columns stay even. Every card works the same as in a [feed](/docs/feeds/#story). **Show more** under the cards adds the 30 before them.",
          "Instead of cards, the page can say **No activity yet** for someone who has never posted, **Nothing to show** when their recent posts were all deleted or flagged, or **No user named …** when Hacker News has no account by that name.",
        ],
        shot: { file: "profile-missing.webp", alt: "The profile of a name Hacker News doesn't know: No user named nobody_here, and a Try again button" },
        controls: [
          { icon: "plus", name: "Show more", how: "Click", does: "Shows 30 more of their posts, older ones. Only while there are more." },
          { icon: "clock", name: "Look further back", how: "Click", does: "Under **Nothing to show**: looks at 30 older posts." },
          { icon: "refresh", name: "Try again", how: "Click", does: "Under **No user named …**: asks Hacker News again." },
        ],
      },
      {
        id: "hover-card",
        title: "Profile cards on hover",
        body: [
          "Rest the pointer on any avatar or name for under half a second: a post's author and their @name, **Replying to @name**, the poster on a job or launch board, a compact feed line, a search result, a find-in-thread match, the pinned bar over a thread, the row of faces under **Profile Updates**, or your account row. Names underline under the pointer, and clicking one opens the profile, wherever it is. A card opens with their banner, badges, karma, number of submissions, join date and the start of their about text. Move the pointer away and it closes.",
          "Under the join date, the card has the same [last 30 days](#sparkline) as the profile: a bar a day and how many posts in all.",
        ],
        shot: { file: "hovercard.webp", alt: "A profile card shown while hovering an avatar, with the last 30 days as thin bars under the join date" },
        controls: [
          { name: "Name and @name", how: "Click", does: "Opens the profile." },
          { icon: "user-plus", name: "Follow / Following", how: "Click", does: "Follows this person, or stops following them, without leaving the page. See [Following](/docs/following/)." },
          { icon: "medal", name: "A badge", how: "Hover", does: "Says what earned it." },
        ],
      },
      {
        id: "names",
        title: "Names work like faces",
        body: [
          "A name is as good as an avatar. Rest the pointer on any name and the same card opens, hanging from the name's left edge so it stays over what you're reading; click the name for the profile. That holds everywhere a name is shown, not just on posts.",
        ],
        shot: { file: "hovercard-name.webp", alt: "A profile card hanging from a post author's name in a thread" },
        controls: [
          { icon: "user", name: "A name or @name", how: "Hover", does: "Opens the profile card after a moment; it closes when the pointer leaves both." },
          { icon: "user", name: "A name or @name", how: "Click", does: "Opens the profile." },
        ],
      },
      {
        id: "notes",
        title: "Your notes on people",
        body: [
          "Keep a short note on anyone, to remember who they are: “Postgres person”, “wrote the Pebble profiler”. Only you see it. It shows as a small tag beside their name on their posts, wherever a bare name is shown, cut to 20 characters (hover the tag for all of it), and in full on their profile card and profile header.",
          "A note is up to 80 characters on one line, kept on this computer only. Nothing is sent to Hacker News.",
        ],
        shot: { file: "person-note.webp", alt: "Comments in a thread with a “Postgres person” tag beside oskarv's name, and oskarv's profile card showing the same note with Edit note and Remove" },
        controls: [
          { icon: "tag", name: "Add a note / Edit note", how: "Click", does: "On a profile card or a profile's header: asks for the note (“Add a note on @oskarv”) and saves it with **Save note**. Saving an empty box removes it." },
          { name: "Remove", how: "Click", does: "Takes your note off." },
          { icon: "tag", name: "Your note on them…", how: "Click", does: "In the [item menu](/docs/menus/#item-menu) of any post: adds or edits your note on its author." },
          { icon: "tag", name: "The note tag", how: "Hover", does: "Shows the whole note, for example “Your note: Postgres person”." },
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
      "Badges are small labels under a person's name that sum up their account at a glance: how long they've had it, their karma, how much they post, and whether they've posted recently. Hacker News has no badges; these are HackerNewt's own, worked out from what anyone can see on a profile.",
    hero: { file: "profiles.webp", alt: "Profile tiles with badge rows such as Old guard, Notable and Active today" },
    blocks: [
      {
        id: "where",
        title: "Where they show",
        body: [
          "Badges appear in the [profile header](/docs/profiles/#header), in [hover cards](/docs/profiles/#hover-card), and on every tile of the [Profile Updates page](/docs/profile-updates/). There are four kinds (families, below). A person gets at most one badge from each family, shown in this order: tenure, karma, posts, activity. Someone with a young account and little karma may have none at all.",
        ],
      },
      {
        id: "families",
        title: "The four families",
        controls: [
          { icon: "shield", name: "Tenure", does: "How long ago the account was made. From 2 years up: **Regular**, **Veteran**, **Old guard**, then **Pioneer**. Accounts under a year old get **Newcomer** (with a sprout icon) instead. Accounts between one and two years old get no tenure badge." },
          { icon: "medal", name: "Karma", does: "From lowest to highest: **Rising** (500 karma), **Respected**, **Notable**, **Luminary**." },
          { icon: "quill", name: "Posts", does: "How many stories and comments they have posted in total. From lowest to highest: **Contributor** (50 posts), **Prolific**, **Tireless**, **Archivist**." },
          { icon: "flame", name: "Activity", does: "When they last posted: **Active now** (in the last hour), **Active today**, **Active this week**, or **Dormant** (with a moon icon) when they haven't posted for over a year. Between a week and a year, there's no activity badge. It appears a moment after the rest, once their newest post has loaded." },
          { icon: "medal", name: "A badge", how: "Hover", does: "A tooltip says exactly what earned it, for example “Member for 10 years or more”." },
        ],
        tip: "The exact thresholds are in [Badges reference](/docs/badge-ladders/), and [Why badges look like this](/docs/about-badges/) explains how they're worked out.",
      },
      {
        id: "tiers",
        title: "Tiers and colours",
        body: [
          "Tenure, karma and posts each have four levels. From lowest to highest they are tinted bronze, silver, gold and platinum (a soft violet). The tints are kept faint so a row of badges doesn't distract from the page. **Newcomer** is soft green, the activity badges are mint green, and **Dormant** is grey.",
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
      "Every second, Hacker News reports which profiles just changed (usually because the person posted something). The top of the right panel shows them as a row of faces. Click its header to open a full page of profile tiles you can filter and sort.",
    hero: { file: "profiles.webp", alt: "The Profile Updates page: profile tiles with badges in three columns" },
    blocks: [
      {
        id: "strip",
        title: "In the right panel",
        body: ["A row of up to 24 faces of people who just posted or changed their profile, most recent first. The header says how many are in the row, for example **17 now**, next to a dot that is green while the connection is live."],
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
          "Every recently changed profile as a tile, laid out in columns. Each tile shows the face beside the name and **@name**, then the person's [badges](/docs/badges/), karma, number of submissions, join date and the start of their about text. A line at the top says how many profiles are on the page, for example **Live · 11 profiles changed lately**.",
          "Profiles that change after you opened the page aren't added straight away, so the tiles don't move while you read. Instead, a pill at the top counts them, for example **6 new profiles · show**.",
        ],
        controls: [
          { name: "A tile", how: "Click", does: "Opens that profile. You can click anywhere on the tile; its border lights up when the pointer is over it." },
          { icon: "user-plus", name: "Follow / Following on a tile", how: "Click", does: "Follows this person, or stops following them, without opening the profile. See [Following](/docs/following/)." },
          { icon: "medal", name: "A badge", how: "Hover", does: "A tooltip says what earned it." },
          { icon: "upvote", name: "New-profiles pill (“6 new profiles · show”)", how: "Click", does: "Adds the waiting profiles to the page and scrolls back to the top." },
        ],
      },
      {
        id: "filters",
        title: "Filter and sort",
        body: [
          "A bar above the tiles chooses who to show (the filters on the left) and in what order (**Sort** on the right). Each filter shows how many profiles on the page it matches. While a filter other than **Everyone** is on, the line at the top says how many of the profiles are shown, for example **Live · 3 of 11 profiles changed lately**. When nothing matches, the page explains why instead of showing an empty space.",
          "**People you follow** shows only the people you [follow](/docs/following/). **People you know** means: you, people who replied to you (from the [Inbox](/docs/inbox/)), and the authors of posts you [saved](/docs/saved/). When sorting, profiles that haven't finished loading go at the end of the list. HackerNewt remembers your filter and sort, also after a restart, and applies them to waiting profiles when you show them.",
        ],
        shot: { file: "profiles-filtered.webp", alt: "The Profile Updates page filtered to People you know and sorted by karma" },
        controls: [
          { name: "Everyone", how: "Click", does: "Shows every profile that changed lately." },
          { name: "People you follow", how: "Click", does: "Shows only people you follow. If none of them changed their profile lately, the page says so and tells you how to follow someone." },
          { name: "People you know", how: "Click", does: "Shows only you, people who replied to you and authors of posts you saved." },
          { name: "Wrote an about", how: "Click", does: "Shows only profiles with an about text." },
          { name: "New accounts", how: "Click", does: "Shows only accounts made in the last year." },
          { name: "A filter", how: "Hover", does: "A tooltip says what it matches." },
          { name: "Latest", how: "Click", does: "Sorts as Hacker News reports them, most recently changed first." },
          { name: "Karma", how: "Click", does: "Sorts by karma, highest first." },
          { name: "Newest accounts", how: "Click", does: "Sorts by join date, youngest accounts first." },
          { name: "Oldest accounts", how: "Click", does: "Sorts by join date, oldest accounts first." },
        ],
      },
    ],
  },
  {
    slug: "following",
    kind: "feature",
    title: "Following",
    subtitle: "The newest posts from people you choose",
    icon: "user-check",
    tone: "text-ember",
    group: "People",
    intro:
      "Follow someone and their newest stories and comments collect on one page, so you never have to visit their profiles one by one. HackerNewt counts their new posts for you and can send a system notification when they post. Following happens only inside HackerNewt: Hacker News has no follow feature, so the people you follow aren't told and nothing is sent to Hacker News.",
    hero: { file: "following.webp", alt: "The Following page: a row of chips for the people you follow, and their newest posts in columns" },
    blocks: [
      {
        id: "follow",
        title: "Follow someone",
        body: [
          "There's a **Follow** button in four places: next to **View on HN** on a [profile](/docs/profiles/), on the bar that stays at the top while you scroll a profile, on each tile of the [Profile Updates](/docs/profile-updates/) page, and on the profile card that opens when you rest the pointer on an avatar. You can also right-click any story or comment and choose **Follow author**.",
          "Once you follow someone, every one of those buttons reads **Following** instead, and the right-click menu's **Follow & mute ▸** says **Stop following author**. A small message at the bottom of the window confirms each change, for example “Following mirelle. Their posts are on the Following page.”",
        ],
        controls: [
          { icon: "user-plus", name: "Follow", how: "Click", does: "Follows this person: their newest posts start showing on the [Following](/docs/following/) page, and a toast confirms it. The button then reads **Following**." },
          { icon: "user-check", name: "Following", how: "Click", does: "Stops following this person (tooltip “Stop following mirelle”). The button goes back to **Follow**." },
          { icon: "user-plus", name: "Follow author / Stop following author", how: "Right-click a post → Follow & mute ▸", does: "The same as the button, from any story or comment card. On a profile's header the entry is called **Follow** or **Stop following**." },
        ],
      },
      {
        id: "page",
        title: "The Following page",
        body: [
          "Open it from the **Following** row in the left panel, between **History** and **Inbox**. Under its name the row says how many people you follow, for example **3 people**.",
          "The page shows the 12 newest stories and comments of each person you follow, all mixed together with the newest first (up to 120 cards). The cards are the same as in a [feed](/docs/feeds/#story), laid out in columns. A line at the top counts them, for example **3 people · 36 recent posts**. While HackerNewt fetches their posts the page says “Loading their newest posts…”. Each time you open the page it asks Hacker News again, so it's always current.",
          "Over each post that has replies, a line says how many and when the latest came in, for example **3 replies · latest 11s ago**, in orange while the latest is under an hour old, so you can see at a glance which conversations are going on. For a story you've read, it adds how many came since, for example **· 4 new since you read it**.",
        ],
        shot: { file: "following-replies.webp", alt: "The Following page with reply lines such as “1 reply · latest 13s ago” in orange over the cards" },
        controls: [
          { icon: "users", name: "Following (left panel)", how: "Click", does: "Opens the Following page. The icon turns into a ticked person while the page is open. When people you follow have posted, the row shows how many posts are new (see [New posts](#new-posts))." },
          { name: "Everyone", how: "Click", does: "Shows the posts of everyone you follow. This is where the page starts." },
          { icon: "user", name: "A person's chip (face and name)", how: "Click", does: "Shows only that person's posts. Click **Everyone** to see all of them again." },
          { name: "A card", how: "Click", does: "Opens the thread, as everywhere else." },
          { icon: "clock", name: "Order by posting hour", how: "Click", does: "Orders the chips by when each person usually posts; see [By posting hour](#by-hour)." },
        ],
      },
      {
        id: "by-hour",
        title: "By posting hour",
        body: [
          "Over the chips, **Order by posting hour** puts the people you follow in the order they usually post, from their last 30 days on Hacker News: whoever is due soonest from now comes first, and each chip shows the hour, for example **tamsin_k · 08:00**. Someone who posts in the evening sits near the front in the late afternoon and moves to the back once evening has passed. It's a way to see whose new post is likely next, and when to look.",
          "Turning it on asks Hacker News for each person's recent posts, so the hours fill in over a few seconds; anyone whose hour isn't known yet comes last. The button turns orange and reads **By posting hour**; click it again for the usual order. The choice is remembered.",
        ],
        shot: { file: "following.webp", alt: "The Following page with By posting hour on: the chips ordered by hour, each with its time, tamsin_k · 08:00, oskarv · 12:00 and jun_ito · 12:00, over the newest posts" },
        controls: [
          { icon: "clock", name: "Order by posting hour / By posting hour", how: "Click", does: "The chips by usual posting hour, soonest first, or the usual order again." },
          { icon: "user", name: "A chip with an hour (“tamsin_k · 08:00”)", how: "Click", does: "Shows only that person's posts; the hour is when they usually post." },
        ],
      },
      {
        id: "new-posts",
        title: "New posts",
        body: [
          "When someone you follow posts, the **Following** row in the left panel says so: its second line changes to, for example, **6 new posts**, and a badge shows the number. You don't have to keep HackerNewt in front: it notices within seconds while Hacker News reports their profile as changed, and checks everyone you follow every five minutes as well.",
          "Open the Following page and the count goes back to zero. The posts that were new are still marked on the page until you leave it: each has a **New** tag next to its number and an orange edge, each person's chip shows how many of their posts are new (for example **+2**), and the line at the top adds the total, for example **3 people · 30 recent posts · 6 new**.",
          "When you start following someone, the posts they had already written don't count as new. Only posts written after that do.",
        ],
        shot: { file: "following-new.webp", alt: "The left panel with the Following row showing 6 new posts and a badge" },
        controls: [
          { icon: "users", name: "Following row with a count (“6 new posts”)", how: "Click", does: "Opens the Following page and clears the count." },
          { name: "New tag on a card", does: "A post you hadn't seen when you opened the page. It isn't clickable; click the card to open the post." },
          { icon: "user", name: "+2 on a person's chip", how: "Click", does: "Shows only that person's posts, with the new ones marked." },
        ],
      },
      {
        id: "notifications",
        title: "System notifications",
        body: [
          "When someone you follow posts and no HackerNewt window is in front, you get a notification. For a story its title says, for example, **oskarv posted a story** and its text is the story's title. For a comment it says **oskarv commented**, followed by the start of the comment. When more than three posts arrive at once, you get a single notification instead, for example **5 new posts from people you follow**, which names who posted.",
          "Clicking a notification brings HackerNewt forward and opens that post, or the Following page for the summary. Each post is announced only once, also across restarts. While a HackerNewt window is in front, there's no notification: the count on the Following row shows it instead.",
        ],
        controls: [{ name: "Notify me when people I follow post", how: "Click", does: "In **Settings → Account → Following**. On by default." }],
        tip: "If notifications never appear, check that HackerNewt is allowed in your system's notification settings.",
      },
      {
        id: "stand-out",
        title: "People you follow stand out",
        body: [
          "Everywhere a post appears (in feeds, threads, profiles, Saved and live activity), the name of someone you follow is orange and followed by a small ticked-person icon, and their avatar has an orange ring. The ring also shows on their face in the Profile Updates row and in hover cards. This makes their comments easy to find in a long thread.",
        ],
        controls: [{ icon: "user-check", name: "Ticked-person icon after a name", how: "Hover", does: "A tooltip says “You follow oskarv”." }],
      },
      {
        id: "empty",
        title: "Before you follow anyone",
        body: ["The page says “You don't follow anyone yet” and explains the two ways to follow someone."],
        controls: [{ icon: "users", name: "Browse Profile Updates", how: "Click", does: "Opens the [Profile Updates](/docs/profile-updates/) page, where every tile has a Follow button." }],
        tip: "The list of people you follow is a small file, `follows.json`, in the app's data folder ([where it is](/docs/files/)). Clearing the cache never touches it.",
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
      "The lower part of the right panel lists the stories and comments Hacker News reports as just posted or changed. Click its header to open the same list as a full page. New items arrive every second; so that the list doesn't move while you read, they wait behind a pill until you choose to show them.",
    hero: { file: "live.webp", alt: "The Live activity page: new stories and comments as conversation cards, with a “6 new updates · show” pill" },
    blocks: [
      {
        id: "column",
        title: "In the right panel",
        body: [
          "The panel keeps the latest 80 of those stories and comments, newest at the top. Its header says how many it holds, for example **34 updates**. When an item is a reply, the comment it answers is shown above it, joined by a line.",
          "The first batch shows as soon as it arrives. After that, new items wait behind a pill floating over the top of the list, for example **6 new updates · show**, so what you're reading never moves. [How live updates work](/docs/live-updates/) explains why.",
          "Every card works the same as in a [feed](/docs/feeds/#story). To turn this list off, switch off **Live activity column** in [Data & sync](/docs/data/); the panel then says live activity is off, with a **Turn on live activity** button.",
        ],
        controls: [
          { icon: "pulse", name: "Live activity header", how: "Click", does: "Opens the **Live activity** page in the middle (tooltip “Open as a page”)." },
          { icon: "upvote", name: "New-updates pill (“6 new updates · show”)", how: "Click", does: "Adds the waiting items to the list and scrolls to the top." },
        ],
      },
      {
        id: "this-thread",
        title: "The thread you're reading",
        body: [
          "While a thread is open, a strip over the list says how busy it is right now: how many of its comments came in the last hour, or else the last 6 hours, or else the last day, for example **This thread: 7 comments in the last 6 hours**. It hides when the thread has been quiet all day.",
        ],
        shot: { file: "live-thread.webp", alt: "The right panel over the design docs thread: the strip This thread: 7 comments in the last 6 hours with Show, above Live activity" },
        controls: [
          { icon: "clock", name: "Show", how: "Click", does: "Lists those comments in the thread, as its [Latest](/docs/threads/#latest) button does." },
        ],
      },
      {
        id: "page",
        title: "The page",
        body: [
          "The same items across the whole middle panel, each as a conversation card, laid out in columns. Here a comment's card doesn't repeat the post it answers. A line at the top says how many items the page holds, for example **Live · 40 new stories and comments**. Replies that arrive later show up under their card.",
          "The page has its own new-updates pill (for example **6 new updates · show**), separate from the one in the right panel: showing items in one doesn't show them in the other.",
        ],
        controls: [{ icon: "upvote", name: "New-updates pill (“6 new updates · show”)", how: "Click", does: "Adds the waiting items to the page and scrolls back to the top." }],
      },
    ],
  },
];
