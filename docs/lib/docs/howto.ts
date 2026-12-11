import type { DocPage } from "@/lib/types";

// How-to guides: one goal each, the shortest way to reach it.
export const howto: DocPage[] = [
  {
    slug: "sign-in-and-vote",
    kind: "howto",
    title: "Sign in and vote",
    subtitle: "Upvote and reply from the app",
    icon: "upvote",
    tone: "text-rose",
    group: "How-to guides",
    intro: "Reading needs no account. To upvote and reply, sign in once with your Hacker News login.",
    blocks: [
      {
        id: "steps",
        title: "Steps",
        body: [
          "1. Press **Ctrl+,** and open **Account** (or click **Sign in** under any thread, or the points of any post while signed out).",
          "2. Type your Hacker News **Username** and **Password**, then press **Enter** or click **Sign in**. It says “Signed in as @you” when it worked.",
          "3. Click the **points** on any card, or the upvote box on the [Show HN board](/docs/show-hn/), to upvote. Click again to take it back.",
          "4. To reply, type in the box under a thread's main post and click **Reply**.",
        ],
        tip: "Your password goes straight to news.ycombinator.com and is never saved; only the session cookie is kept. See [Account](/docs/account/).",
      },
    ],
  },
  {
    slug: "save-to-collections",
    kind: "howto",
    title: "Save posts into collections",
    subtitle: "Bookmark now, read later, sorted",
    icon: "bookmark",
    tone: "text-rose",
    group: "How-to guides",
    intro: "Keep stories and comments in named collections and find them again with their replies.",
    blocks: [
      {
        id: "steps",
        title: "Steps",
        body: [
          "1. To make a collection, open **Saved** in the left panel and click **New collection**, or right-click any card → **Save ▸** → **Save to ▸** → **New collection…**.",
          "2. To file a post, right-click it → **Save ▸** → **Save to ▸** and tick the collection. The bookmark on a card puts it in **Saved** in one click.",
          "3. Open **Saved** and click a collection's chip to read just that one. Right-click a chip you made to **Rename…** or **Delete collection**.",
        ],
        tip: "Collections are a plain JSON file, `collections.json`; the folder button on the Saved page shows it. See [Saved](/docs/saved/).",
      },
    ],
  },
  {
    slug: "filter-profile-updates",
    kind: "howto",
    title: "See only people you know",
    subtitle: "Filter and sort Profile Updates",
    icon: "users",
    tone: "text-live",
    group: "How-to guides",
    intro: "Narrow the Profile Updates page to the people you've talked with, and sort them.",
    hero: { file: "profiles-filtered.webp", alt: "Profile Updates filtered to People you know, sorted by karma" },
    blocks: [
      {
        id: "steps",
        title: "Steps",
        body: [
          "1. Click the **Profile Updates** header in the right panel.",
          "2. Click **People you know**. It matches you, people who replied to you (from the Inbox) and authors of posts you saved, so saving posts and watching your replies makes it more useful.",
          "3. Click **Karma**, **Newest accounts** or **Oldest accounts** to sort. **Latest** goes back to Hacker News's order.",
        ],
        tip: "The choice is remembered. Click **Everyone** to see all profiles again. See [Profile Updates](/docs/profile-updates/#filters).",
      },
    ],
  },
  {
    slug: "follow-people",
    kind: "howto",
    title: "Follow people",
    subtitle: "Keep up with the writers you like",
    icon: "user-plus",
    tone: "text-ember",
    group: "How-to guides",
    intro: "Collect the newest posts of the people you like reading on one page.",
    hero: { file: "following.webp", alt: "The Following page with posts from three people" },
    blocks: [
      {
        id: "steps",
        title: "Steps",
        body: [
          "1. Find someone whose posts you like. Right-click one of their stories or comments and choose **Follow & mute ▸** → **Follow author**, or open their profile and click **Follow**.",
          "2. Click **Following** in the left panel. Their 12 newest stories and comments are there, newest first, mixed with those of everyone else you follow.",
          "3. To read only one person, click their chip at the top of the page. Click **Everyone** to go back.",
          "4. When the **Following** row in the left panel shows a number, such as **3 new posts**, click it to read them. They're tagged **New** on the page.",
          "5. To be told even while HackerNewt is in the background, leave **Notify me when people I follow post** on in **Settings → Account → Following** (it's on by default).",
          "6. To stop following someone, click **Following** on their profile (the button changes back to **Follow**), or right-click one of their posts and choose **Follow & mute ▸** → **Stop following author**.",
        ],
        tip: "On the [Profile Updates](/docs/profile-updates/#filters) page, the **People you follow** filter shows only the people you follow who just posted or changed their profile.",
      },
    ],
  },
  {
    slug: "change-theme",
    kind: "howto",
    title: "Change the theme and avatars",
    subtitle: "Colours, fonts and faces",
    icon: "palette",
    tone: "text-violet",
    group: "How-to guides",
    intro: "Pick a theme, make your own, and choose how faces are drawn.",
    hero: { file: "light.webp", alt: "HackerNewt in the Ember Day light theme" },
    blocks: [
      {
        id: "theme",
        title: "Pick a theme",
        body: [
          "Press **Ctrl+,** → **Appearance** and click a theme card. **Ctrl+Shift+L** flips between the last dark and light themes you used.",
          "To make your own, click **New from current**: it writes a copy you can edit in the themes folder, and saving the file applies it live. See [Themes and fonts](/docs/appearance/).",
        ],
      },
      {
        id: "avatars",
        title: "Change the faces",
        body: [
          "In Settings → **Avatars**, click a style tile; the preview shows familiar names. Part chips, colours and the background tune it further, and **Reset avatar look** undoes everything. Turn **Show avatars** off for initials and no downloads. See [Avatars](/docs/avatars/).",
        ],
      },
    ],
  },
  {
    slug: "turn-off-live",
    kind: "howto",
    title: "Quiet the live updates",
    subtitle: "Polling, pausing, or no live column",
    icon: "sync",
    tone: "text-lagoon",
    group: "How-to guides",
    intro: "Use fewer connections, stop background fetching, or hide the live column.",
    blocks: [
      {
        id: "steps",
        title: "Steps",
        body: [
          "1. Press **Ctrl+,** → **Data & sync**.",
          "2. Under **Real-time**, pick **Polling** and a **Poll every** interval (10 s to 1 hour), or **Paused** to fetch nothing in the background. Cached data stays on screen.",
          "3. Switch off **Live activity column** to empty the lower right panel; it then says live activity is off, with a **Turn on live activity** button to bring it back.",
        ],
        tip: "Inbox checks pause too while sync is paused. See [Data & sync](/docs/data/) and [How live updates work](/docs/live-updates/).",
      },
    ],
  },
  {
    slug: "verify-download",
    kind: "howto",
    title: "Verify a download",
    subtitle: "Checksums and build provenance",
    icon: "check",
    tone: "text-lagoon",
    group: "How-to guides",
    intro: "Check that the file you downloaded is exactly the one the release built.",
    blocks: [
      {
        id: "checksum",
        title: "With SHA256SUMS.txt",
        body: [
          "Download `SHA256SUMS.txt` from the same release, then hash your file and compare it with the line for that file name:",
          "Windows (PowerShell): `Get-FileHash .\\HackerNewt-windows-x64-setup.exe -Algorithm SHA256`",
          "macOS: `shasum -a 256 HackerNewt-macos-universal.dmg`",
          "Linux: `sha256sum -c SHA256SUMS.txt --ignore-missing` checks every file you have at once.",
        ],
      },
      {
        id: "attestation",
        title: "With the build attestation",
        body: [
          "Every file also carries a signed build-provenance attestation. With the GitHub CLI: `gh attestation verify <file> --repo raitucarp/hackernewt`, with the downloaded file's name in place of `<file>`, for example `gh attestation verify HackerNewt-windows-x64.zip --repo raitucarp/hackernewt`. It confirms the file was built by the project's release workflow.",
        ],
        tip: "All downloads are on the [Download page](/download/).",
      },
    ],
  },
  {
    slug: "demo-screenshots",
    kind: "howto",
    title: "Take screenshots with demo mode",
    subtitle: "Made-up data, nothing private",
    icon: "dice",
    tone: "text-amber",
    group: "How-to guides",
    intro: "Demo mode runs HackerNewt on a made-up Hacker News from a file, so screenshots are reproducible and never show real people or your account.",
    blocks: [
      {
        id: "run",
        title: "Run a view",
        body: [
          "From a clone of the repository: `cargo run -p hackernewt -- --demo docs/demo/fixture.json --open item:47100001`. Add `--theme \"Ember Day\"` for the light theme or `--size 1584x984` for a fixed window. Every flag is in [Command-line flags](/docs/flags/).",
          "Demo mode starts on a fresh data folder of its own, wiped each run. Only avatars still come from DiceBear. Signing in, voting and replying are turned off.",
        ],
      },
      {
        id: "capture",
        title: "Capture the website's shots",
        body: [
          "On Windows, with Pillow installed: `cargo build -p hackernewt`, then `python docs/scripts/capture-shots.py` for every shot, or add the names of only the shots you want: `python docs/scripts/capture-shots.py ask show`. Each lands in `docs/public/shots/` as `.webp`. Your mouse is never moved.",
        ],
      },
    ],
  },
  {
    slug: "back-up-and-reset",
    kind: "howto",
    title: "Back up or reset your data",
    subtitle: "Bookmarks, settings and the cache",
    icon: "database",
    tone: "text-lagoon",
    group: "How-to guides",
    intro: "Keep a copy of what matters, or start over.",
    blocks: [
      {
        id: "backup",
        title: "Back up",
        body: [
          "Quit HackerNewt, then copy the data folder ([where it is](/docs/files/)). `collections.json` holds your bookmarks, `follows.json` the people you follow, `watching.json` the stories you watch, `filters.json` what you mute and highlight, `themes/` your themes, and the database `hackernewt.redb` your settings, sign-in, reading history, saved jobs, the threads and articles of saved posts, and the cache. To keep only bookmarks, copy `collections.json`.",
        ],
      },
      {
        id: "cache",
        title: "Free space",
        body: ["Settings → **Data & sync** → **Clear cache** deletes cached stories, comments and images. Settings, saved jobs, reading history and your sign-in are kept, and so are your bookmarks with their threads and articles, so saved posts still read offline."],
      },
      {
        id: "reset",
        title: "Start over",
        body: ["Quit HackerNewt and delete the data folder (and the cache folder next to it). The next launch is like the first one: no settings, no bookmarks, signed out."],
      },
    ],
  },
];
