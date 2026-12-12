import type { DocPage } from "@/lib/types";

export const yours: DocPage[] = [
  {
    slug: "appearance",
    kind: "feature",
    title: "Themes and fonts",
    subtitle: "Nine themes, your own, any font, your left panel",
    icon: "palette",
    tone: "text-violet",
    group: "Make it yours",
    intro: "Settings → **Appearance** picks the theme, the interface, reading and code fonts, the text size, how wide threads grow, and the order of the left panel. Everything applies as you click.",
    hero: { file: "settings-appearance.webp", alt: "Settings, Appearance: the theme gallery" },
    blocks: [
      {
        id: "themes",
        title: "Themes",
        body: [
          "**Dark:** Ember Night (default), Midnight Lagoon, Aurora, Graphite, Crimson Dusk. **Light:** Ember Day (default), Paper, Glacier, Lavender Mist. Each card is a live miniature; the one in use has an ember border and a check.",
          "The sun/moon button in the title bar (**Ctrl+Shift+L**) flips between the dark and light theme you picked last.",
        ],
        shot: { file: "light.webp", alt: "HackerNewt in the Ember Day light theme" },
      },
      {
        id: "accent",
        title: "Accent colour",
        body: [
          "Under the **Light and dark** card, **Accent colour** swaps the colour of buttons, links, highlights and the selected card in every theme, without changing anything else: **Theme's own** (the default), **Ember**, **Ocean**, **Teal**, **Violet**, **Rose** or **Forest**. Each has a shade for dark themes and one for light, chosen so white text on it stays readable, and each swatch is drawn in the shade for the theme on screen. The one in use has a ring and a tick. It stays as you switch themes, by hand or by the clock.",
        ],
        shot: { file: "accent.webp", alt: "Settings, Appearance with the Ocean accent picked: the swatches under Accent colour, and the selected theme card, buttons and highlights in blue" },
        controls: [
          { icon: "palette", name: "Theme's own", how: "Click", does: "Each theme's own accent (the default)." },
          { icon: "palette", name: "Ember / Ocean / Teal / Violet / Rose / Forest", how: "Click", does: "Uses that colour in every theme." },
        ],
      },
      {
        id: "light-and-dark",
        title: "Light by day, dark by night",
        body: [
          "The **Light and dark** card over the themes decides when HackerNewt changes between your last light and dark themes. **By hand** leaves it to you. **Follow the system** matches Windows', macOS' or your desktop's light or dark mode, as it changes. **By the clock** is light from 07:00 and dark from 19:00 to begin with; pick other hours with **Light from** and **Dark from**.",
          "Flipping the theme yourself (the sun/moon button, **Ctrl+Shift+L**) still works and holds until the next change comes due.",
        ],
        shot: { file: "settings-theme-auto.webp", alt: "Settings, Appearance: the Light and dark card on By the clock, with Light from 07:00 and Dark from 19:00" },
        controls: [
          { icon: "sun", name: "By hand / Follow the system / By the clock", how: "Click", does: "When the theme changes. Default **By hand**." },
          { icon: "sun", name: "Light from", how: "Click", does: "The hour your last light theme comes on." },
          { icon: "moon", name: "Dark from", how: "Click", does: "The hour your last dark theme comes on." },
        ],
      },
      {
        id: "custom",
        title: "Your own themes",
        body: [
          "Themes are JSON files in the app's `themes` folder. Each needs a `name` and an `appearance` (`dark` or `light`); any colour you leave out is inherited. Saving a file applies it live: the folder is checked every two seconds. Your themes show a **Custom** chip.",
        ],
        controls: [
          { icon: "folder", name: "Open folder", how: "Click", does: "Opens the themes folder." },
          { icon: "refresh", name: "Reload", how: "Click", does: "Reads the folder again and says how many of your themes it found, for example “Reloaded · 3 custom themes”. Problems with a file are listed in red." },
          { icon: "plus", name: "New from current", how: "Click", does: "Writes a copy of the current theme with “Custom” added to its name (for example “Ember Night Custom”), selects it, and tells you where it is, so you can edit it." },
        ],
      },
      {
        id: "type",
        title: "Fonts and size",
        shot: { file: "font-pairs.webp", alt: "Appearance → Typography with the Pairings row, Bookish lit, the code font Cascadia Mono and the reading font Georgia" },
        controls: [
          { icon: "type", name: "Interface font", how: "Click", does: "Any installed font, searchable, each shown in itself. Default: System UI." },
          { icon: "code", name: "Code font", how: "Click", does: "For code in posts. Default: your system's monospace." },
          { icon: "type", name: "Pairings: Clean, Bookish, Editorial, Terminal", how: "Click", does: "An interface, reading and code font that go together, in one click: **Clean** is the defaults, **Bookish** reads posts in a serif such as Georgia, **Editorial** pairs a magazine serif with a classic sans, **Terminal** reads everything in a monospace. Each takes the first of its fonts installed on your computer, and its tooltip names them; one with none of its fonts isn't shown. The one in use is lit." },
          { name: "Text size − / +", how: "Click", does: "Scales the whole interface, 11 to 20 px (14 by default). From anywhere, **Ctrl+=** and **Ctrl+-** (**⌘=** and **⌘-** on macOS) do the same, and **Ctrl+0** goes back to 14 px." },
          { icon: "refresh", name: "Reset", how: "Click", does: "Back to the default fonts and size." },
        ],
      },
      {
        id: "reading",
        title: "Reading font and width",
        body: [
          "The **Reading** card sets how posts, comments and the [article reader](/docs/threads/#reader) look, apart from the rest of the interface: a serif for long reads, say, while buttons and labels keep the interface font.",
          "On a wide window a thread's lines can run very long. **Reading width** stops threads and the article reader growing past a width, and centres them in the column.",
        ],
        shot: { file: "settings-reading.webp", alt: "Settings, Appearance: the Reading card with Reading font “Same as interface” and Reading width “Full width”" },
        controls: [
          { icon: "type", name: "Reading font", how: "Click", does: "Any installed font, searchable. Default **Same as interface**." },
          { name: "Reading width", how: "Click", does: "**Full width** (default) fills the column, **Wide** stops at 1,040 px, **Comfortable** at 760 px for short lines." },
        ],
      },
      {
        id: "focus",
        title: "Focus mode",
        body: [
          "For a long read, **Focus mode** hides the left and right panels and centres the middle column, at most 1,180 px wide. Turn it on with the focus button in the title bar, **F11**, **z** while reading, or the [command palette](/docs/command-palette/); the same again turns it off. A message says how to leave: **Focus mode · F11 or z to leave**.",
        ],
        shot: { file: "focus-mode.webp", alt: "Focus mode: the Driftwood thread alone in the middle of the window, the side panels hidden" },
        controls: [
          { icon: "focus", name: "Focus mode", how: "Click  F11  z", does: "In the title bar, beside the command palette button (“Focus mode: hide the side panels (F11)”). Lit while on (“Leave focus mode (F11)”)." },
        ],
      },
      {
        id: "left-panel",
        title: "Arranging the left panel",
        body: [
          "The left panel has two groups of rows: the feeds (Top to Jobs, Rising, Past and Who is hiring) and your pages (Saved, Read later, Watching, History, Highlights, Following, Inbox). Put the rows of each group in any order and hide the ones you never use. The order is remembered.",
          "Drag a row onto another in the same group to move it there; while you drag, a small label with the row's name follows the pointer, and the row it would land on is outlined.",
        ],
        shot: { file: "left-drag.webp", alt: "The left panel while New Stories is dragged: a “New Stories” label under the pointer and an orange edge on the row it would land on" },
        controls: [{ name: "A row", how: "Drag", does: "Moves it to where you drop it, within its group. Dropped on a row of the other group, it stays where it was." }],
      },
      {
        id: "left-panel-menu",
        title: "The row menu",
        body: ["Right-click any row in the left panel to move it one step or hide it, without dragging."],
        shot: { file: "left-menu.webp", alt: "The left panel with New Stories' menu open: Move up, Move down, Hide this row" },
        controls: [
          { icon: "arrow-up", name: "Move up", how: "Right-click, then Click", does: "Swaps it with the row above. Not shown on the first row." },
          { icon: "arrow-down", name: "Move down", how: "Right-click, then Click", does: "Swaps it with the row below. Not shown on the last row." },
          { icon: "eye-off", name: "Hide this row", how: "Right-click, then Click", does: "Takes it out of the left panel. Its page still opens from the [command palette](/docs/command-palette/) and its keys." },
        ],
      },
      {
        id: "left-panel-settings",
        title: "Left panel settings",
        body: ["The **Left panel** card under Appearance lists every row you hid, so you can bring it back."],
        shot: { file: "settings-left-panel.webp", alt: "Settings, Appearance: the Left panel card with Rows and Reset order, and New Stories hidden with a Show button" },
        controls: [
          { icon: "refresh", name: "Reset order", how: "Click", does: "Puts both groups back in their first order. Hidden rows stay hidden." },
          { icon: "eye", name: "Show", how: "Click", does: "On a hidden row (“Hidden from the left panel”): puts it back where it was." },
        ],
      },
      {
        id: "pinned",
        title: "Pinned threads",
        body: [
          "Keep the threads you return to at hand: right-click a story and choose **Save ▸** → **Pin to the left panel**. Up to eight show under **PINNED** at the top of the left panel, with **+N** when comments came in since you last opened them. Click one to open it; **×** at its end (or **Unpin from the left panel** in the menu) takes it off.",
        ],
        shot: { file: "left-pinned.webp", alt: "The left panel with a PINNED section at the top: Show HN: Driftwood just pinned" },
        controls: [
          { icon: "pin", name: "Pin to the left panel / Unpin from the left panel", how: "Right-click a story → Save ▸", does: "In the [item menu](/docs/menus/)." },
          { icon: "thread", name: "A pinned thread", how: "Click", does: "Opens it. **+4** says how many comments are new since you read it." },
          { icon: "close", name: "×", how: "Click", does: "Unpins it (tooltip “Unpin this thread”)." },
        ],
      },
    ],
  },
  {
    slug: "avatars",
    kind: "feature",
    title: "Avatars",
    subtitle: "A face for every name",
    icon: "smile",
    tone: "text-amber",
    group: "Make it yours",
    intro: "Every username gets a face drawn by DiceBear, the same for that name everywhere. Settings → **Avatars** chooses among all 30 styles and tunes them, with a live preview.",
    hero: { file: "settings-avatars.webp", alt: "Settings, Avatars: preview faces, styles and options" },
    blocks: [
      {
        id: "style",
        title: "Style and parts",
        controls: [
          { icon: "smile", name: "Show avatars", how: "Click", does: "Off shows initials and downloads nothing." },
          { name: "Style tiles", how: "Click", does: "30 styles from adventurer to thumbs (the default). The preview shows familiar names." },
          { name: "Part chips (Eyes, Hair…)", how: "Click", does: "Pick which variants of that part may appear. **Any** allows them all. Colour, chance (%) and number options appear when the style has them." },
          { icon: "refresh", name: "Reset parts to default", how: "Click", does: "Clears every part choice you made for the selected style, so it draws its default parts again." },
        ],
      },
      {
        id: "options",
        title: "Options for every style",
        controls: [
          { name: "Background", how: "Click", does: "None, Solid or Gradient (default), with a **Gradient angle** in 15° steps." },
          { name: "Colours and presets", how: "Type", does: "Hex colours, one picked per person; or Pastel, Sunset, Ocean, Forest, Mono. Enter applies." },
          { name: "Corner radius, Size, Rotation, Offset X/Y", how: "Click", does: "Square (0) to circle (50); 0–200 %; turn in 15° steps; move by 5 %." },
          { name: "Mirror, Clip", how: "Click", does: "Flip horizontally; keep the figure inside the square (on)." },
          { icon: "code", name: "Advanced query", how: "Type", does: "Raw DiceBear options like `eyes=variant01&mouthProbability=50`, applied last. **Style options** opens that style's DiceBear page." },
          { icon: "refresh", name: "Reset avatar look", how: "Click", does: "Everything back to the defaults." },
        ],
      },
    ],
  },
  {
    slug: "data",
    kind: "feature",
    title: "Data & sync",
    subtitle: "Live, polling or paused; how much is shown",
    icon: "sync",
    tone: "text-lagoon",
    group: "Make it yours",
    intro: "Settings → **Data & sync** decides how fresh data arrives, how many comments and columns you see, syncs your library between computers, and manages the local cache.",
    hero: { file: "settings-data.webp", alt: "Settings, Data & sync" },
    blocks: [
      {
        id: "realtime",
        title: "Real-time",
        controls: [
          { icon: "pulse", name: "Live stream", how: "Click", does: "The default: rankings, scores and comments update within a second." },
          { icon: "sync", name: "Polling + Poll every", how: "Click", does: "Fetches on a timer: 10 s, 15 s, 30 s, 1, 2, 5, 10 or 30 min, or 1 hour (1 min when you first switch). Fewer open connections." },
          { name: "Paused", how: "Click", does: "Nothing is fetched in the background; cached data stays on screen. Inbox checks pause too." },
          { icon: "pulse", name: "Live activity column", how: "Click", does: "Fills the right-hand column with everything new on HN (on)." },
        ],
      },
      {
        id: "reading",
        title: "Reading",
        controls: [
          { icon: "comment", name: "Comments under each story", how: "Click", does: "0 (Off) to 10, 5 by default. Conversation cards elsewhere show at most 3." },
          { icon: "thread", name: "Reply chain depth", how: "Click", does: "How far each chain follows replies, 1 to 6 (3)." },
          { name: "Comment columns", how: "Click", does: "How many columns the comment cards are laid out in: 1 to 4 (3 by default). Narrow windows use fewer, never narrower than 280 px." },
          { icon: "link", name: "Link previews", how: "Click", does: "Images and descriptions from linked pages (on)." },
          { icon: "play", name: "Pictures in comments", how: "Click", does: "Images a comment links to, and thumbnails of YouTube videos, under the comment (on). See [Pictures in comments](/docs/threads/#pictures)." },
          { icon: "check", name: "Fold one-line replies", how: "Click", does: "Folds short replies nobody answered into one line (off). See [Folding one-line replies](/docs/threads/#fold-short)." },
          { icon: "eye-off", name: "Only new to this feed", how: "Click", does: "Leaves out of a feed the stories another feed showed you first (off). See [Only new to this feed](/docs/feeds/#only-new)." },
          { icon: "trend", name: "Score trends", how: "Click", does: "The small line beside each story's points and the “How this story grew” card on its page (on). See [Score trends](/docs/score-trends/)." },
        ],
      },
      {
        id: "offline",
        title: "Offline reading",
        body: [
          "Reading on a train? **Download every morning** fetches the top 30 stories of the front page once a day, at an hour you choose, each with its whole thread and its article, so they all read without a connection. If HackerNewt starts later in the day, the download runs then; **Download now** runs one at any time. A message says when it's done, for example **Downloaded 30 stories with 2,926 comments and 26 articles for offline reading**.",
          "The articles are kept until the next download replaces them; the threads stay in the cache like anything you've read. [Saved](/docs/saved/) posts are kept for good.",
        ],
        shot: { file: "settings-offline.webp", alt: "Settings, Data & sync: the Offline reading card with Download every morning on, At 07:00, and “Last download 2h ago: 30 stories, 2.9k comments and 26 articles” beside Download now" },
        controls: [
          { icon: "download", name: "Download every morning", how: "Click", does: "Off by default." },
          { icon: "clock", name: "At", how: "Click", does: "A menu of the hours of the day, on your computer's clock; 07:00 when first turned on." },
          { icon: "download", name: "Download now", how: "Click", does: "Runs a download. The line beside it says how far it is (“Downloading story 12 of 30…”) or what the last one brought." },
          { icon: "later", name: "Also make a Read later e-book", how: "Click", does: "Off by default. See [The morning e-book](#morning-book)." },
        ],
      },
      {
        id: "morning-book",
        title: "The morning e-book",
        body: [
          "With an [e-reader folder](#ebooks) chosen, turn on **Also make a Read later e-book** under Offline reading. When the morning download finishes, the [Read later](/docs/read-later/) stories you haven't opened yet go into one EPUB in that folder, in the queue's order, each with its whole thread: **Read later, Dec 12.epub**. Calibre, a synced Kindle or Kobo folder or a reader app picks it up from there, so the queue is on your e-reader before you leave. A message says how many stories went in.",
          "Nothing is made on a day with nothing unread in the queue, or while no e-reader folder is set: the switch's line then says to choose one first.",
        ],
        shot: { file: "settings-morning-book.webp", alt: "Settings, Data & sync: the Offline reading card with Download every morning on at 07:00, and Also make a Read later e-book switched on" },
        controls: [
          { icon: "later", name: "Also make a Read later e-book", how: "Click", does: "After each morning download, the unread Read later stories as one e-book in your e-reader folder; the message says, for example, **Put 3 unread stories from Read later in Read later, Dec 12.epub, in your e-book folder**." },
        ],
      },
      {
        id: "rising",
        title: "Rising",
        shot: { file: "settings-rising.webp", alt: "Settings, Data & sync: the Rising card with “Notify me when a story climbs fast” on and +25 chosen under “Climbing fast means”; in the left panel the Rising row reads “5 climbing fast”" },
        controls: [
          { icon: "trend", name: "Notify me when a story climbs fast", how: "Click", does: "A system notification while HackerNewt is in the background (off). See [Rising alerts](/docs/rising/#alerts)." },
          { name: "Climbing fast means", how: "Click", does: "**+25**, **+50** (default), **+100** or **+200** points gained in the last hour. The line under it says the choice in words. The count on the [Rising row](/docs/rising/#open) uses it too, even with alerts off." },
          { icon: "trend", name: "Open Rising", how: "Click", does: "Opens the [Rising](/docs/rising/) page." },
        ],
      },
      {
        id: "sync",
        title: "Sync through a folder",
        body: [
          "Use HackerNewt on more than one computer and keep one library: choose a folder that Dropbox, Syncthing, iCloud Drive, OneDrive or a network share keeps in step between them. Each computer writes its own file there, for example `laptop-3f2a.hackernewt-sync.json`, with your saved posts and collections ([Read later](/docs/read-later/) too), notes, follows, saved searches, [your feeds](/docs/custom-feeds/) and the latest 500 stories you read, and adds what the other computers' files hold. No account, no server.",
          "Syncing only adds: a collection, bookmark, note, follow, search or feed you don't have is added, and a story counts as read if any computer read it. Removing something on one computer doesn't remove it on the others, so a stale file never loses you anything. HackerNewt syncs 20 seconds after it starts, every two minutes, and when you press **Sync now**.",
        ],
        shot: { file: "settings-data.webp", alt: "Settings, Data & sync: the Sync through a folder card for ~/Dropbox/HackerNewt, synced 1m ago with 2 other computers, with Sync now, Change… and Stop" },
        controls: [
          { icon: "folder", name: "Choose folder…", how: "Click", does: "Pick the folder (the picker's button says **Sync here**); the first sync runs at once." },
          { name: "The folder line", how: "Look", does: "The folder's name, then its path and how the last sync went, for example **Synced 1m ago · 2 other computers, 6 things added**, or the error if the folder can't be used." },
          { icon: "sync", name: "Sync now", how: "Click", does: "Writes this computer's file if anything changed and adds what the others wrote." },
          { icon: "folder", name: "Change…", how: "Click", does: "Pick another folder." },
          { icon: "close", name: "Stop", how: "Click", does: "Stops syncing. The files stay in the folder." },
        ],
      },
      {
        id: "ebooks",
        title: "An e-reader folder",
        body: [
          "Every e-book HackerNewt makes, a [collection](/docs/saved/) or a single [thread](/docs/menus/#web-page), asks where to save it. To skip that, click **Choose folder…** under **E-books** and pick the folder your reader watches: Calibre's import folder, a Kindle or Kobo folder that syncs, or the reader itself when it's plugged in. From then on each e-book is written straight there, named after its collection or story, and the message says where, for example **Saved Read later.epub to your e-book folder, To read**.",
        ],
        shot: { file: "settings-data.webp", alt: "Settings, Data & sync: the Sync through a folder card, then E-books with the E-reader folder C:\\Users\\you\\Books\\To read, Change… and Ask each time" },
        controls: [
          { icon: "folder", name: "Choose folder…", how: "Click", does: "Pick the folder (the picker's button says **Send e-books here**)." },
          { icon: "folder", name: "Change…", how: "Click", does: "Pick another folder." },
          { icon: "close", name: "Ask each time", how: "Click", does: "Forgets the folder: each e-book asks where to go again. The files stay." },
        ],
      },
      {
        id: "cache",
        title: "Cache and logs",
        controls: [
          { icon: "database", name: "Clear cache", how: "Click", does: "Deletes cached stories, comments and images, and each story's score history; they reload as you browse. Settings, saved jobs, reading history, saved posts with their threads and articles, and your sign-in are kept. The folder is shown below." },
          { icon: "folder", name: "Show log file", how: "Click", does: "Shows `hackernewt.log` in your file manager; `hackernewt.previous.log` next to it is the session before. Attach them to bug reports." },
        ],
      },
    ],
  },
  {
    slug: "mute-highlight",
    kind: "feature",
    title: "Mute & highlight",
    subtitle: "Hide what you never want to see, mark what you do",
    icon: "shield",
    tone: "text-amber",
    group: "Make it yours",
    intro:
      "Mute a word, a site or a person and their stories leave every feed. Highlight one and its stories get an amber edge and a tag saying why, wherever they appear. Both lists live in Settings → **Mute & highlight** and stay on this computer: nothing is sent to Hacker News.",
    hero: { file: "settings-filters.webp", alt: "Settings, Mute & highlight: muted words “blockchain” and “nft”, the site medium.com and @growthhacker; highlighted word “rust” and site inkwell.press" },
    blocks: [
      {
        id: "rules",
        title: "Words, sites and people",
        body: [
          "Each list has three kinds of rule. A **word** matches whole words or phrases in a story's title, ignoring case: “rust” matches “A tiny Rust profiler” but not “trust”. A **site** matches the story's link and its subdomains: “example.com” also matches “blog.example.com”. A **person** matches the stories they post.",
          "Rules match stories, jobs and polls by their title, site and author. Comments can be muted too: see [Muted comments](#comments). They are never highlighted.",
        ],
      },
      {
        id: "settings",
        title: "Add and remove rules",
        body: [
          "Open **Settings → Mute & highlight** from the gear, the [command palette](/docs/command-palette/), or a link in the message after muting something. Type into the box for a kind and press **Enter**, or click **Add**. A link pasted as a site is trimmed to its host, so “https://www.example.com/post/1” becomes example.com; an @ before a name is dropped.",
        ],
        controls: [
          { name: "Words in titles / Sites / People", how: "Type, then Enter", does: "Adds a rule to that list. A message confirms it, for example “Muted medium.com”, or says it's already there." },
          { icon: "plus", name: "Add", how: "Click", does: "The same as Enter." },
          { icon: "win-close", name: "× on a rule", how: "Click", does: "Removes the rule (tooltip “Remove …”). Its stories come back, or lose their edge, at once." },
          { name: "Notify me about new highlighted stories", how: "Click", does: "Off by default. See [Notifications](#notifications)." },
        ],
      },
      {
        id: "menu",
        title: "From a story's menu",
        body: ["Right-click a story anywhere and point at **Follow & mute ▸** to mute or highlight it without opening Settings."],
        shot: { file: "menu-filters.webp", alt: "The right-click menu of a Show HN story, with Follow & mute open: Follow author, Mute tidepool.dev, Highlight tidepool.dev and Mute @rhea_m" },
        controls: [
          { icon: "shield", name: "Mute <site>", how: "Click", does: "Mutes the story's site. Stories without a link have no site entries." },
          { icon: "sparkles", name: "Highlight <site>", how: "Click", does: "Highlights the story's site." },
          { icon: "shield", name: "Mute @<name>", how: "Click", does: "Mutes the story's author." },
        ],
      },
      {
        id: "mute",
        title: "What muting hides",
        body: [
          "Muted stories are left out of the six feeds and their boards, [Rising](/docs/rising/) (its count and alerts too) and [Live activity](/docs/profile-updates/). They still show where you went looking for them: a thread you open from a link, a profile, a site's page, search, Saved, Watching and Following.",
          "With the keyboard, **J** and **K** skip muted stories.",
          "Before you add a word, site or person under **Mute**, a line under the boxes says what it would have hidden from the past week, counting the stories and comments loaded on this computer, for example **“sqlite” would hide 1 story from the past week**, or that it wouldn't hide anything. A word that catches too much shows it before it's added.",
        ],
        shot: { file: "mute-preview.webp", alt: "Mute & highlight with sqlite typed in the words box and the line “sqlite” would hide 1 story from the past week under the Mute card" },
      },
      {
        id: "comments",
        title: "Muted comments",
        body: [
          "Turn on **Also hide comments** and comments by a muted person, or holding a muted word, fold into one line in threads, for example **Hidden comment · muted @growthhacker**. Their replies still show under the line, so the conversation reads in order. Muted sites don't hide comments.",
        ],
        shot: { file: "muted-comment.webp", alt: "A thread where one comment is folded into “Hidden comment · muted @growthhacker” with a Show button" },
        controls: [
          { name: "Also hide comments", how: "Click", does: "In **Settings → Mute & highlight**, under Mute. On by default." },
          { icon: "eye", name: "Show", how: "Click", does: "Opens that one comment (tooltip “Show hidden comment”) until you quit." },
        ],
      },
      {
        id: "conversations",
        title: "Muting a conversation",
        body: [
          "When one argument under a story isn't worth your time, mute it rather than the people in it: right-click any comment in it and choose **Follow & mute ▸** → **Mute this conversation**. Its first comment folds into one line, for example **Muted conversation · pellucid · Tried it this morning…**, and every reply under it is hidden, in this thread and wherever it shows again. The rest of the thread reads as usual.",
          "Right-click the line, or any comment in the conversation, and choose **Follow & mute ▸** → **Unmute this conversation** to bring it all back.",
        ],
        shot: { file: "thread-muted.webp", alt: "The Driftwood thread with pellucid's conversation folded into “Muted conversation · pellucid · Tried it this morning…”" },
        controls: [
          { icon: "shield", name: "Mute / Unmute this conversation", how: "Right-click a comment → Follow & mute ▸", does: "Mutes the whole conversation it belongs to, from its first comment down." },
          { icon: "eye", name: "Show", how: "Click", does: "Opens the first comment until you quit." },
        ],
      },
      {
        id: "for-a-while",
        title: "Muting for a while",
        body: [
          "Tired of a site or a person this week, but not for good? Right-click a story and choose **Follow & mute ▸** → **Mute for a week ▸**, then the site or **@name**. It's muted like any other, and in **Settings → Mute & highlight** its chip says how long is left, for example **driftwoodnotes.app · 7 days left**. When the week is up it comes off the list by itself (HackerNewt checks at start and every ten minutes). Removing the chip ends it early.",
        ],
        shot: { file: "menu-mute-week.webp", alt: "A story's menu with Follow & mute open and Mute for a week beside it, offering driftwoodnotes.app and @mirelle" },
        controls: [
          { icon: "clock", name: "Mute for a week ▸", how: "Right-click a story → Follow & mute ▸", does: "Its site or its poster, muted for seven days; a message confirms it, for example **Muted driftwoodnotes.app for a week**." },
          { icon: "close", name: "× on the chip", how: "Click", does: "Unmutes it now." },
        ],
      },
      {
        id: "snooze",
        title: "Snoozing a story",
        body: [
          "Not today? Right-click a story and choose **Follow & mute ▸** → **Snooze ▸** → **For a day**, **For 3 days** or **For a week**, or, under those, until a time: **Until this evening** (19:00, offered before 17:00), **Until the weekend** (Saturday 09:00, offered Monday to Friday) or **Until Monday morning** (08:00). It leaves the feeds, boards and Rising like a muted story, says **Snoozed until tomorrow** (or **for 3 days**) with **Undo**, and comes back by itself when its time is up. A snoozed story you open from elsewhere has **Wake this story** in the same place, to bring it back now.",
          "From the keyboard, select a story with j / k and press **Shift+Z**: it's snoozed until tomorrow, with the same message and **Undo**. On a comment it snoozes the comment's story; in a thread with nothing selected, the thread's own story.",
          "**Settings → Mute & highlight** lists them under [Muted for a while](#until), each with **Wake**.",
        ],
        shot: { file: "menu-snooze.webp", alt: "A story's menu with Follow & mute open and Snooze beside it: For a day, For 3 days and For a week, then Until the weekend and Until Monday morning" },
        controls: [
          { icon: "later", name: "Snooze ▸ For a day / For 3 days / For a week", how: "Right-click a story → Follow & mute ▸", does: "Hides it until then, with **Undo**." },
          { icon: "clock", name: "Until this evening / Until the weekend / Until Monday morning", how: "Right-click a story → Follow & mute ▸ Snooze ▸", does: "Hides it until that time; the message names it, for example **Snoozed until Saturday morning**." },
          { icon: "later", name: "Snooze the selected story", how: "Shift+Z", does: "Until tomorrow, with **Undo**." },
          { icon: "bell", name: "Wake this story", how: "Right-click a snoozed story → Follow & mute ▸", does: "Brings it back now." },
          { icon: "bell", name: "Wake", how: "Click", does: "In **Settings → Mute & highlight → Muted for a while**: brings that story back." },
        ],
      },
      {
        id: "snooze-person",
        title: "Snoozing a person",
        body: [
          "Someone posting a lot today? Right-click one of their stories and choose **Follow & mute ▸** → **Snooze @name ▸**, with the same times as a story: **For a day**, **For 3 days**, **For a week**, then **Until this evening**, **Until the weekend** or **Until Monday morning**. Their stories (and comments, while [Also hide comments](#comments) is on) leave every feed, the message says **Muted @mirelle for a day** with **Undo**, and they come back by themselves when the time is up. It's a mute with an end, so it's listed under **People** in Settings with the time left. The submenu isn't offered for someone already muted.",
        ],
        shot: { file: "menu-snooze-person.webp", alt: "A story's menu with Follow & mute open and Snooze @mirelle beside it: For a day, For 3 days, For a week, Until the weekend, Until Monday morning" },
        controls: [
          { icon: "bell", name: "Snooze @name ▸", how: "Right-click a story → Follow & mute ▸", does: "Hides the poster's posts until the time you choose, with **Undo**." },
        ],
      },
      {
        id: "until",
        title: "What's muted for a while",
        body: [
          "Mutes with an end show how long is left on their chip. Under the lists, **Muted for a while** gathers everything that comes back by itself, the soonest first: sites and words muted for a week or [from a site's page](/docs/domains/#mute), [snoozed people](#snooze-person) and [snoozed stories](#snooze). Each row says what it is (**site**, **word**, **person** or **snoozed story**) and when it comes back, for example **back in 7 h** or **back in 3 days**. **Wake** brings one back now; **Wake all**, with two or more, brings them all. The card shows only while something is away.",
        ],
        shot: { file: "filters-for-a-while.webp", alt: "Settings, Mute & highlight: the Muted for a while card under the mute lists, with two snoozed stories, @growthhacker and medium.com, each with when it comes back and Wake, and Wake all" },
        controls: [
          { icon: "bell", name: "Wake", how: "Click", does: "Ends that mute or snooze now." },
          { icon: "bell", name: "Wake all", how: "Click", does: "Ends every one of them." },
          { name: "back in …", how: "Look", does: "When it comes back by itself." },
        ],
      },
      {
        id: "scrolled-past",
        title: "Sites you keep scrolling past",
        body: [
          "Some sites post often and you never open them, yet they fill every feed. HackerNewt notes each story a feed shows you under its site, and once a site has had 12 or more shown with not one opened, **Settings → Mute & highlight** offers it in a card, **Sites you keep scrolling past**: the site, for example **seo-weekly.com · 30 stories shown, none opened**, the busiest first, three at a time.",
          "**Mute for a week** mutes it with an end, like a site page's [Mute for a while](/docs/domains/#mute): it moves to [Muted for a while](#until) and the message has **Undo**. **Not now** stops offering that site. Sites you already mute are never offered, and the card shows only while there's one to offer. What was shown stays on this computer.",
        ],
        shot: { file: "settings-site-offers.webp", alt: "Settings, Mute & highlight: under Muted for a while, the card Sites you keep scrolling past with seo-weekly.com (30 stories shown, none opened), growthloop.io (21) and listicle.news (14), each with Mute for a week and Not now" },
        controls: [
          { icon: "bell-off", name: "Mute for a week", how: "Click", does: "Mutes the site for a week, with **Undo** in the message." },
          { icon: "close", name: "Not now", how: "Click", does: "Takes the site off the card for good." },
          { name: "N stories shown, none opened", how: "Look", does: "How many of its stories went by in your feeds (the latest 60 count)." },
        ],
      },
      {
        id: "highlight",
        title: "What highlighting shows",
        body: [
          "A highlighted story gets a thin amber edge on its left and, beside its id, an amber tag with what matched: the word, the site, or @name. Hover the tag to read “Highlighted: matches …”. On the boards of Ask HN, Show HN and the other feeds the row gets the edge.",
          "In comments and post text, every highlighted word is lit in amber where it appears, as a whole word with any capitals, so a long thread shows at a glance where your topics come up. Code and links are left as they are.",
        ],
        controls: [
          { icon: "highlight", name: "A lit word", how: "Look", does: "A highlighted word in a comment or post. Add words under **Highlight** in **Settings → Mute & highlight**." },
        ],
        shot: { file: "highlight.webp", alt: "The Show HN board with the Pebble row marked by an amber edge on its left, because its title has the highlighted word “rust”" },
      },
      {
        id: "lit-words",
        title: "Words lit in comments",
        body: [
          "Highlighted words also light up inside comments, so you can skim a thread for them: here **markdown** and **local-first** stand out in amber wherever they're written.",
        ],
        shot: { file: "comments-lit.webp", alt: "The Driftwood thread with “Markdown” and “local-first” lit in amber inside several comments" },
      },
      {
        id: "notifications",
        title: "Notifications",
        body: [
          "Turn on **Notify me about new highlighted stories** and, while no HackerNewt window is in front, each new story that matches a highlight rule arrives as a system notification, for example **New story matching rust**, with its title under it. When more than three arrive at once, one notification counts them, for example **5 new highlighted stories**, and says what they matched. Clicking it opens the story, or New stories for the count. Muted stories are never announced.",
        ],
        tip: "Both lists are kept in a small file, `filters.json`, in the app's data folder ([where it is](/docs/files/)). Clearing the cache never touches it.",
      },
      {
        id: "fold-words",
        title: "Fold words",
        body: [
          "**Fold words**, above Word alerts, folds comments mentioning a word into one line in threads, without touching your feeds. Type a word and press **Enter** (or **Add**); the message says **Comments with “streak” now fold**. See [Folding comments by keyword](/docs/threads/#fold-words).",
        ],
        shot: { file: "settings-fold-words.webp", alt: "Settings, Mute & highlight: Fold words with the chip streak, the box “A word you'd rather skim past, then Enter” and Add, above Word alerts" },
        controls: [
          { icon: "plus", name: "Add", how: "Click  Enter", does: "Adds the word typed." },
          { icon: "close", name: "A word's ×", how: "Click", does: "Stops folding that word." },
        ],
      },
      {
        id: "fold-suggestions",
        title: "Fold-word suggestions",
        body: [
          "Under the box, **Folded in single threads:** offers the words you folded in one thread with [Fold here](/docs/threads/#fold-here) and don't fold everywhere yet, the one folded in most threads first. Click one to fold it in every thread; it moves up among your fold words. The line shows only while there's something to suggest.",
          "Each suggestion says how much it would catch before you add it, for example **+ search · folds 14**: how many comments from the past week loaded on this computer hold the word. A word that would fold half of every thread shows it here first. Its tooltip also says how many threads you folded it in.",
        ],
        shot: { file: "settings-fold-suggestions.webp", alt: "Settings, Mute & highlight: Fold words with the chip streak, and under the box Folded in single threads: search · folds 2, benchmark · folds 0, llm · folds 0" },
        controls: [
          { icon: "plus", name: "A suggestion (“+ search · folds 14”)", how: "Click", does: "Folds that word in every thread. The number is the comments of the past week loaded here that hold it." },
          { icon: "plus", name: "A suggestion", how: "Hover", does: "For example **Fold “search” in every thread: folded in 2 threads so far, and 14 comments from the past week loaded here hold it**." },
        ],
      },
      {
        id: "word-alerts",
        title: "Word alerts",
        body: [
          "Want to know when someone mentions your product, your project or your name? Add the words under **Word alerts** and HackerNewt checks new comments anywhere on Hacker News for them every five minutes. A mention brings a notification, for example **tamsin_k mentioned “markdown”**, with the story and the start of the comment (a message in the corner while HackerNewt is in front; more than three at once come as one, **4 new mentions**). Clicking it opens the comment in its thread.",
          "Words match whole words, ignoring case; a phrase matches as typed. **Latest mentions** keeps the newest 30.",
        ],
        shot: { file: "word-alerts.webp", alt: "Settings, Mute & highlight: the Word alerts card watching markdown, syncthing and local-first, with three latest mentions by tamsin_k, oskarv and quietlamp" },
        controls: [
          { name: "Word or phrase + Add", how: "Type  Enter", does: "Starts watching it; the message says **Watching new comments for “word”**." },
          { icon: "close", name: "× on a word", how: "Click", does: "Stops watching it." },
          { icon: "comment", name: "A mention", how: "Click", does: "Opens the comment in its thread." },
          { icon: "close", name: "Clear", how: "Click", does: "Empties Latest mentions." },
        ],
      },
    ],
  },
  {
    slug: "links",
    kind: "feature",
    title: "Browser",
    subtitle: "Where links open, and how stories copy",
    icon: "browser",
    tone: "text-ember",
    group: "Make it yours",
    intro: "Settings → **Browser** chooses the program that opens links, and whether it uses a private window, and keeps your own copy formats.",
    hero: { file: "settings-browser.webp", alt: "Settings, Browser: open links with, private window, and the start of Copy formats" },
    blocks: [
      {
        id: "program",
        title: "Open links with",
        controls: [
          { icon: "browser", name: "System default", how: "Click", does: "Whatever your system opens links with (the default)." },
          { icon: "browser", name: "A detected browser", how: "Click", does: "Chrome, Edge, Firefox, Brave, Vivaldi or Chromium when installed in their usual place; its path is shown." },
          { name: "Another program → Use", how: "Type", does: "Paste the path to any browser and press Enter or **Use**. If it fails to start, the system browser is used." },
          { name: "Private window", how: "Click", does: "Incognito, InPrivate or a private window, for a browser chosen above." },
          { icon: "globe", name: "Test: open Hacker News", how: "Click", does: "Opens news.ycombinator.com the way links will open." },
        ],
      },
      {
        id: "copy-formats",
        title: "Copy formats",
        body: [
          "Under the browser choices, **Copy formats** adds your own lines to a story's **Copy ▸** menu. Give a format a name and a line with placeholders, press **Enter** or **Add**, and the menu offers **Copy as <name>**. The placeholders are `{title}`, `{url}` (the article, or the thread for an Ask HN), `{hn}` (the Hacker News link), `{site}`, `{author}`, `{points}`, `{comments}` and `{id}`; a line needs at least one.",
          "Each format shows how it fills in for an example story, for example **Copy as Slack** with `*Show HN: Driftwood* https://driftwoodnotes.app/ (742 points, 16 comments)`. Adding one under a name you already used replaces it.",
          "The first nine have keys: select a story with **j** and **k** and press **Ctrl+Shift+1** for the first format, up to **Ctrl+Shift+9** (**⌘⇧1** to **⌘⇧9** on macOS). Each format's name shows its key, for example **Slack · Ctrl+Shift+1**. See [Copy the selected story](/docs/shortcuts/#copy-keys).",
        ],
        shot: { file: "copy-formats.webp", alt: "Settings, Browser: Copy formats with Copy as Slack and Copy as Reading list, each filled in for the Driftwood story with a Remove button, and boxes for a name and a line with an Add button" },
        controls: [
          { name: "Name, Line → Add", how: "Type", does: "Adds the format, or replaces the one with that name." },
          { icon: "close", name: "Remove", how: "Click", does: "Takes the format out of the menu." },
          { icon: "quill", name: "Copy as <name>", how: "Right-click a story → Copy ▸", does: "Copies the line filled in for that story." },
        ],
      },
      {
        id: "copy-menu",
        title: "In the Copy menu",
        body: [
          "Each of the first nine formats shows its key on the right, **Ctrl+Shift+1** for the first and so on, so you can learn them as you go. See [Copy keys](/docs/shortcuts/#copy-keys).",
        ],
        shot: { file: "copy-menu.webp", alt: "A story's menu with Copy open, listing Copy as Slack with Ctrl+Shift+1 and Copy as Reading list with Ctrl+Shift+2 after Copy as Markdown link" },
      },
    ],
  },
  {
    slug: "tray-and-hotkey",
    kind: "feature",
    title: "Tray icon and hotkey",
    subtitle: "Keep it running, bring it back from anywhere",
    icon: "keyboard",
    tone: "text-ember",
    group: "Make it yours",
    intro:
      "HackerNewt can sit in the tray (the menu bar on macOS) with your unread replies and new posts from people you follow, keep running with its window closed, and come forward from any app with one key.",
    hero: { file: "settings-tray.webp", alt: "Settings, Account: the Tray and window card with Tray icon on and Keep running when the window closes off" },
    blocks: [
      {
        id: "tray",
        title: "The tray icon",
        body: [
          "HackerNewt's icon sits in the tray while it runs. Hover it for a summary, for example **HackerNewt: 3 unread replies, 2 new posts from people you follow**, or **HackerNewt: nothing new**. With a [daily goal](/docs/history/#goal) set, a second line says how it's going, for example **Daily goal: 3 of 5 today**, and the menu shows the same line, greyed out. On macOS the count also shows beside the icon in the menu bar.",
          "On Linux the icon is a StatusNotifierItem, which KDE Plasma, Xfce, Cinnamon and most other desktops show; on GNOME it needs the AppIndicator extension. Where no tray takes the icon, closing the window quits, even with [Keep running](#window) on, so HackerNewt never runs where you can't reach it.",
        ],
        controls: [
          { name: "The icon", how: "Click", does: "Brings the window forward, opening it again if you closed it. On macOS a click opens the menu, as menu bar items do." },
          { name: "Open HackerNewt", how: "Right-click, then Click", does: "The same as clicking the icon." },
          { icon: "inbox", name: "Inbox: …", how: "Right-click, then Click", does: "Says how many replies are unread, for example **Inbox: 3 unread replies** or **Inbox: no unread replies**, and opens the [Inbox](/docs/inbox/)." },
          { icon: "user-check", name: "Following: …", how: "Right-click, then Click", does: "Says how many new posts people you follow have made, for example **Following: 2 new posts**, and opens [Following](/docs/following/)." },
          { icon: "later", name: "Read later: …", how: "Right-click, then Click", does: "Says how many queued stories you haven't opened, for example **Read later: 3 unread** or **Read later: nothing unread**, and opens the [queue](/docs/read-later/)." },
          { icon: "later", name: "Next up: …", how: "Right-click, then Click", does: "The unread story queued longest ago, for example **Next up: Show HN: Driftwood – a local-first notes…**, cut to fit. Opens its thread straight away; once it's read, the entry moves on to the next. Greyed out at **Next up: nothing unread**." },
          { icon: "play", name: "Catch up: …", how: "Right-click, then Click", does: "Says how many watched threads have new comments, for example **Catch up: 3 threads with new comments**, and starts [Catch up](/docs/watching/#catch-up) on them. Greyed out at **Catch up: nothing new**." },
          { icon: "win-close", name: "Quit HackerNewt", how: "Right-click, then Click", does: "Quits, even while it keeps running with the window closed." },
        ],
      },
      {
        id: "window",
        title: "Keep running with the window closed",
        body: [
          "Normally closing the window quits HackerNewt. Turn on **Keep running when the window closes** and it stays in the tray instead: replies, people you follow, watched stories and Rising keep being checked, and their system notifications keep arriving. Open the window again from the icon or the [global hotkey](#hotkey); **Quit HackerNewt** in the icon's menu quits.",
        ],
        controls: [
          { name: "Tray icon", how: "Click", does: "In **Settings → Account → Tray and window** (**Menu bar icon** on macOS). On by default; off removes the icon. On a system with no tray, the row says “Not on this system”." },
          { name: "Keep running when the window closes", how: "Click", does: "Off by default. Needs the tray icon, so it only shows while the icon is on." },
        ],
      },
      {
        id: "hotkey",
        title: "Global hotkey",
        body: [
          "Press **Ctrl+Alt+N** (⌃⌥N on macOS) in any app and HackerNewt comes to the front with the cursor in the search box, ready to type: from the tray, from behind other windows, or with its window closed. It works on Windows, macOS and Linux desktops running X11.",
        ],
        shot: { file: "settings-hotkey.webp", alt: "Settings, Shortcuts: the Global hotkey card, “Bring HackerNewt forward” set to Ctrl+Alt+N" },
        controls: [
          { icon: "keyboard", name: "Bring HackerNewt forward", how: "Click", does: "In **Settings → Shortcuts → Global hotkey**: pick **Ctrl+Alt+N** (default), **Ctrl+Alt+Space**, **Ctrl+Shift+Space** or **Ctrl+Alt+H**, or **Off**." },
        ],
        tip: "If another app already holds the keys you picked, the card says “Another app already uses this hotkey: pick another.” On a desktop without global hotkeys, such as Wayland, it says they aren't available.",
      },
      {
        id: "jump-list",
        title: "Jump list and Dock menu",
        body: [
          "Right-click HackerNewt in the Windows taskbar, or its icon in the Dock on macOS, for **Inbox**, **Following** and **Daily digest**: each brings the window forward on that page, starting HackerNewt first if it isn't running.",
          "HackerNewt runs once per data folder: starting it again (from the jump list, the Start menu or a shortcut) brings the running copy forward instead of opening a second one.",
        ],
        controls: [
          { icon: "inbox", name: "Inbox", how: "Click", does: "Opens the [Inbox](/docs/inbox/)." },
          { icon: "user-check", name: "Following", how: "Click", does: "Opens [Following](/docs/following/)." },
          { icon: "news", name: "Daily digest", how: "Click", does: "Opens the [Daily digest](/docs/digest/)." },
        ],
      },
    ],
  },
];
