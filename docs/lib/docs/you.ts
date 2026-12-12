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
    intro: "Reading needs no account. Sign in with your Hacker News username to upvote, reply and [submit stories](/docs/submit/) from the app.",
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
          { icon: "user", name: "Sign out", how: "Click", does: "Forgets the session cookie and this session's votes. If you keep [another account](#accounts) here, it's signed in instead." },
        ],
      },
      {
        id: "accounts",
        title: "More than one account",
        body: [
          "Signed in, click **Add account** and sign in with another username: the first account stays, listed under the one in use, and you can switch between them. As with one account, only session cookies are kept, never passwords.",
          "Switching changes who votes, replies and submits, and the [Inbox](/docs/inbox/) checks for the new name's replies. **Sign out** forgets only the account in use and signs in the next one, saying so, for example **Signed out of @jun_ito; now @newt_at_work**.",
        ],
        shot: { file: "settings-accounts.webp", alt: "Settings, Account: signed in as @jun_ito, with @newt_at_work kept below it with Switch and Forget buttons" },
        controls: [
          { icon: "user-plus", name: "Add account", how: "Click", does: "Shows the sign-in form, with **Cancel** to go back." },
          { icon: "swap", name: "Switch", how: "Click", does: "Signs in as that account; the message says **Switched to @name**. The [command palette](/docs/command-palette/) has **Switch to @name** too." },
          { icon: "close", name: "Forget", how: "Click", does: "Forgets that account's cookie on this computer." },
        ],
      },
      {
        id: "voting",
        title: "Voting and replying",
        body: [
          "The **points** button on any card upvotes; click again to take it back. The arrow lights and the number goes up at once. If Hacker News refuses, both turn back and a message says why. Reply in the box under a thread's main post (see [Threads](/docs/threads/)); what you type is kept if you leave, and **Ctrl Enter** sends it. If your session expires, you're signed out, and the message has a **Sign in** button that opens this tab.",
        ],
      },
      {
        id: "drafts",
        title: "Unsent replies",
        body: [
          "A reply you start and don't send is saved a few seconds after you stop typing, so the box finds it again when you come back to the thread, even after quitting. Sending the reply clears it. The newest 50 drafts are kept, for 30 days.",
          "To find them, open the [command palette](/docs/command-palette/) and type **draft** or **reply**: each shows as **Reply: …** with when you typed it, tagged **Draft**, and opens the thread it answers.",
        ],
        shot: { file: "palette-draft.webp", alt: "The command palette with “draft” typed: “Reply: We have a few thousand notes too and…”, typed 30m ago, tagged Draft" },
      },
      {
        id: "quiet-hours",
        title: "Quiet hours",
        body: [
          "System notifications are welcome in the afternoon and less so at night. Turn on **Quiet hours** at the bottom of **Settings → Account**, and between **From** and **Until** (22:00 to 07:00 to begin with, on your computer's clock) HackerNewt holds every system notification: [replies](/docs/inbox/), [people you follow](/docs/following/), [watched stories](/docs/watching/#notifications), [Rising](/docs/rising/) and [highlights](/docs/mute-highlight/). The counts and badges in the app keep going as usual.",
          "When the quiet ends, the held notifications arrive. If there are more than three, one notification says how many came in, for example **7 notifications while it was quiet**, and what they were about; clicking it brings HackerNewt forward.",
        ],
        shot: { file: "settings-quiet.webp", alt: "Settings, Account: Quiet hours on, from 22:00 until 07:00" },
        controls: [
          { name: "Quiet hours", how: "Click", does: "Turns quiet hours on or off. Off by default." },
          { icon: "clock", name: "From", how: "Click", does: "A menu of the hours of the day; when the quiet starts." },
          { icon: "clock", name: "Until", how: "Click", does: "When notifications come back. A span past midnight, like 22:00 to 07:00, works." },
        ],
      },
    ],
  },
  {
    slug: "submit",
    kind: "feature",
    title: "Submit a story",
    subtitle: "Post a link, an Ask HN or a Show HN",
    icon: "send",
    tone: "text-ember",
    group: "You",
    intro:
      "Post to Hacker News from HackerNewt, signed in with your account, the way the site's own submit form does. The form checks what Hacker News would turn down before anything is sent. A submission is public as soon as it's sent.",
    hero: { file: "submit.webp", alt: "The Submit a story page with Show HN chosen: the title “Kelp – a visual diff for spreadsheets”, sent as “Show HN: Kelp – a visual diff for spreadsheets”, a link and a few words of text" },
    blocks: [
      {
        id: "open",
        title: "Open the form",
        body: [
          "Click the **+** at the top of the left panel, next to the settings gear (tooltip “Submit a story”), or choose **Submit a story** in the [command palette](/docs/command-palette/). Signed out, the page says “Sign in to Hacker News to submit stories.” with a **Sign in** button that opens [Settings → Account](/docs/account/).",
        ],
        controls: [
          { icon: "plus", name: "+ (left panel)", how: "Click", does: "Opens the Submit a story page." },
          { icon: "users", name: "Sign in", how: "Click", does: "Signed out only: opens Settings → Account." },
        ],
      },
      {
        id: "kinds",
        title: "Link, Ask HN or Show HN",
        body: [
          "Pick what you're posting with the three buttons at the top. **Link** is an article or page: the link is required, and any text becomes the story's first comment. **Ask HN** is a question for the community: there's no link field, and the text appears above the comments. **Show HN** is something you made that people can try, with a link, a few words, or both.",
          "Ask HN and Show HN titles get their prefix: type “Kelp – a visual diff for spreadsheets” with Show HN chosen, and a line under the title reads **Sent as “Show HN: Kelp – a visual diff for spreadsheets”**. A title that already starts with the prefix is left as it is.",
        ],
        controls: [
          { icon: "link", name: "Link", how: "Click", does: "The default. Title and link required; text optional." },
          { icon: "nav-ask", name: "Ask HN", how: "Click", does: "Hides the link field. Title required; text optional." },
          { icon: "nav-show", name: "Show HN", how: "Click", does: "Title required; link and text optional." },
        ],
      },
      {
        id: "form",
        title: "Title, link and text",
        controls: [
          { name: "Title", how: "Type", does: "Counts its characters on the right, for example **46 / 80**, counting the prefix; past 80 the count turns red, as Hacker News allows no more." },
          { name: "Link", how: "Type", does: "Must start with https:// or http://. Under it: “Required.” for a link, “Optional: where people can try it.” for Show HN." },
          { name: "Text", how: "Type", does: "Grows as you type, up to 14 lines." },
          { icon: "external", name: "Guidelines", how: "Click", does: "Opens Hacker News's guidelines in your browser. The box above it sums up the rules for the kind you chose." },
          { icon: "external", name: "Show HN rules", how: "Click", does: "Show HN only: opens the Show HN rules in your browser." },
        ],
      },
      {
        id: "send",
        title: "Submitting",
        body: [
          "Click **Submit as @you**. The form checks first and says what to fix in red beside the button, for example “Give it a title.”, “Add the link, or choose Ask HN for a question.”, “The link should start with https:// or http://.” or “The title is 84 characters; Hacker News allows 80.”",
          "While it's sent the button reads **Submitting…**. When Hacker News takes it, a message says “Submitted. Your story is on New stories.”, the form clears and **New stories** opens. If the link was submitted lately, Hacker News points to that story instead: HackerNewt says “Hacker News already has that link; here is its thread.” and opens it. Refusals show in red, for example “You're submitting too fast. Wait a while, then try again.”",
        ],
        controls: [{ icon: "send", name: "Submit as @you", how: "Click", does: "Checks the form, then posts it to Hacker News with your account." }],
        tip: "Hacker News limits how often new accounts can post and sometimes asks for a captcha on the website. If submitting keeps failing, submit once on news.ycombinator.com.",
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
        body: [
          "While reading, press **s** to save the story you selected with **j** and **k**, the same as its bookmark button: it goes into **Saved**, or comes out of every collection if it was in one. A message says which, **Saved** or **Removed from your collections**. It works in feeds, Rising and Watching; in a thread it saves the parent or reply you selected, or the post the thread opened on.",
        ],
        shot: { file: "save-key.webp", alt: "Top Stories with the third story selected and the message “Saved” in the corner after pressing s" },
        controls: [
          { icon: "bookmark", name: "Bookmark on a card", how: "Click", does: "Adds it to **Saved**, or removes it from every collection when lit. A message offers **Undo** for a few seconds: it puts the post back in the same collections and places, with its note." },
          { icon: "bookmark", name: "s", how: "Key", does: "Saves the selected story, or takes it out of your collections. With nothing selected, a message says to pick one with **j** or **k** first." },
          { icon: "bookmark", name: "Save to ▸", how: "Right-click → Save ▸", does: "In the [item menu](/docs/menus/): tick or untick any collection, or **New collection…** to make one and add the post to it." },
        ],
      },
      {
        id: "page",
        title: "The Saved page",
        body: [
          "Open **Saved** in the left panel (its line says how many bookmarks you have). Newest bookmarks come first, as conversation cards. Posts that haven't loaded or were deleted show their saved title; click to open them.",
          "Everything you save reads offline. Saving a post loads its whole thread, every reply down to the last one (up to 2,000), and a story with a link also keeps its article, the text [reading mode](/docs/threads/#reader) shows; its card in the thread says **Kept offline**. Old stories and comments are normally dropped from the cache after 14 days, and **Clear cache** empties it, but a saved post keeps its thread: the story above it and every reply below. When the post leaves your last collection, its thread is treated like any other again and its article is dropped.",
        ],
        controls: [
          { name: "All / a collection", how: "Click", does: "Shows every bookmark, or one collection's, with counts." },
          { icon: "plus", name: "New collection", how: "Click", does: "Asks for a name (**Create**) and shows the new, empty collection." },
          { name: "A collection you made", how: "Right-click", does: "**Rename…**, or **Delete collection**. Posts that no other collection holds move to **Saved**, so nothing is lost, and the message says how many; **Undo** brings the collection back as it was." },
          { icon: "upload", name: "Import", how: "Click", does: "Adds bookmarks from a file you pick (tooltip “Import bookmarks from a Markdown, JSON or CSV file”). See [Import](#import)." },
          { icon: "download", name: "Export", how: "Click", does: "Saves the collection on show, or every collection under **All**, to a file you choose (tooltip “Export as Markdown (name the file .json for JSON, .csv for a spreadsheet)”). See [Export](#export)." },
          { icon: "folder", name: "Folder", how: "Click", does: "Shows `collections.json` in your file manager (“Show the collections file”)." },
        ],
        tip: "Bookmarks live in `collections.json` in the app's data folder, and saved threads and articles in its database; clearing the cache never touches them. [Read later](/docs/read-later/) is one of the collections, with a row of its own.",
      },
      {
        id: "filter",
        title: "Finding a saved post",
        body: [
          "Type in **Filter saved posts…** in the bar to keep only the bookmarks that hold every word you type, in their title, author, text, link or [note](#notes), for example **html** or **mirelle markdown**. It looks within what's on show, so pick a collection first to search just that one. Capital letters don't matter. Clear the box (its **×**) to see them all again.",
          "It reads the posts on your computer, so it works offline. A post whose text hasn't loaded yet is matched by the title and author kept when you saved it.",
        ],
        shot: { file: "saved-find.webp", alt: "Saved with “html” in the filter box and one bookmark left, The quiet return of server-rendered HTML" },
        controls: [
          { icon: "search", name: "Filter saved posts…", how: "Type", does: "Keeps the bookmarks with every word. With none left, the page says **No saved posts match “…”**." },
        ],
      },
      {
        id: "notes",
        title: "Notes on saved posts",
        body: [
          "Jot down why you saved something. Right-click a saved post anywhere, choose **Save ▸** → **Add note…**, type a line and press **Save note** (or Enter). On the Saved page the note sits above the post's card, and clicking it opens it again to change. A post in several collections has one note.",
          "To take a note away, right-click the post and choose **Save ▸** → **Remove note**. Unsaving a post from its last collection removes its note too. Notes go into [exports](#export), the [filter](#filter) searches them, and they're kept in `collections.json` beside your bookmarks.",
        ],
        shot: { file: "saved-note.webp", alt: "The Note dialog over the Saved page, editing “Try this for the team wiki”, with Cancel and Save note" },
        controls: [
          { icon: "quill", name: "Add note… / Edit note…", how: "Right-click a saved post → Save ▸", does: "Opens the **Note** dialog. Shown only for saved posts." },
          { icon: "quill", name: "A note above a card", how: "Click", does: "Opens the note to edit." },
          { name: "Save note", how: "Click  Enter", does: "Keeps the note; a message says **Note saved**. An empty box changes nothing." },
          { name: "Remove note", how: "Right-click a saved post → Save ▸", does: "Takes the note away; a message says **Note removed**, with **Undo**." },
        ],
      },
      {
        id: "tags",
        title: "Tags",
        body: [
          "Collections hold a post in one place; tags cut across them. Right-click a saved post and choose **Save ▸** → **Tags…**, type a few separated by commas, for example **rust, to-try**, and click **Save tags**. A leading # is fine, capitals don't matter, and an empty box takes them all away.",
          "On the Saved page a row of your tags sits under the bar, each with how many posts carry it, for example **#rust 2**. Click one to show only those posts, in whatever collection is on show; click it again for all of them. Each card shows its own tags under it, and they filter the same way. Tags go into [exports](#export) and come back with [imports](#import), and the [filter](#filter) finds them too.",
        ],
        shot: { file: "saved-tags.webp", alt: "Saved filtered to #rust: the tag row with #rust lit and the two posts tagged rust, each with its tags under the card" },
        controls: [
          { icon: "tag", name: "Tags…", how: "Right-click a saved post → Save ▸", does: "Opens the **Tags** dialog with the post's tags; **Save tags** keeps them." },
          { icon: "tag", name: "A tag in the row", how: "Click", does: "Shows only the posts with that tag, or every post again. Its tooltip says which." },
          { icon: "tag", name: "A tag under a card", how: "Click", does: "The same filter." },
          { icon: "pencil", name: "Pencil beside a card's tags", how: "Click", does: "Edits that post's tags (tooltip “Edit tags”)." },
          { icon: "tag", name: "Tag the selected card", how: "T", does: "Opens the tag picker; see [Tagging from the keyboard](#tag-keys)." },
        ],
      },
      {
        id: "tag-keys",
        title: "Tagging from the keyboard",
        body: [
          "Select a card with **j** and **k**, then press **T**. A small **Tags** dialog opens with your tags as chips, the post's own lit: type a few letters and only matching tags show, the closest first. **Enter** puts the first match on the post, or takes it off if it's there already; a name you've never used becomes a new tag (**Press Enter to add “zig”**). Click any chip to do the same. The dialog stays open, so several tags take a few keystrokes; **Done** or **Esc** closes it.",
          "Tags you put on this way count as recent, so they come first next time, here and in the [command palette](/docs/command-palette/#tags).",
        ],
        shot: { file: "saved-tag-picker.webp", alt: "Saved with the first card selected and the Tags dialog open over it: ru typed in the box and the chip rust below it, with Done" },
        controls: [
          { icon: "tag", name: "Tag the selected card", how: "T", does: "Opens the **Tags** dialog for the card **j** / **k** selected." },
          { icon: "search", name: "Type to find a tag", how: "Type", does: "Narrows the chips to tags with those letters." },
          { icon: "tag", name: "First match", how: "Enter", does: "Puts it on, or takes it off; a new name becomes a tag." },
          { icon: "tag", name: "A chip", how: "Click", does: "Puts that tag on, or takes it off (lit when on)." },
          { icon: "check", name: "Done", how: "Click  Esc", does: "Closes the dialog." },
        ],
      },
      {
        id: "select",
        title: "Working on many at once",
        body: [
          "Click **Select** in the bar to pick posts instead of opening them: each click on a card picks it, with an orange edge, or unpicks it. A strip under the bar counts them, for example **2 posts picked**, and acts on them all together. Click **Done** to go back to reading.",
        ],
        shot: { file: "saved-select.webp", alt: "Saved in select mode: two cards picked with an orange edge, and the strip “2 posts picked” with Select all, Move to, Tag… and Remove" },
        controls: [
          { icon: "check", name: "Select / Done", how: "Click", does: "Starts or ends picking. Leaving clears the picks." },
          { name: "A card", how: "Click", does: "Picks it, or unpicks it (tooltip “Pick this post”)." },
          { icon: "check", name: "Select all / Select none", how: "Click", does: "Every post on show, which follows the collection, the [filter](#filter) and the [tag](#tags) you chose." },
          { icon: "folder", name: "Move to ▸", how: "Click", does: "Moves the picked posts into another collection, out of the one on show; under **All** it adds them. The message says how many, with **Undo**." },
          { icon: "tag", name: "Tag…", how: "Click", does: "Adds the tags you type to every picked post, keeping the ones they had." },
          { icon: "close", name: "Remove", how: "Click", does: "Takes the picked posts out of every collection; **Undo** puts them back with their notes and tags." },
        ],
      },
      {
        id: "import",
        title: "Import",
        body: [
          "Click the **upload** button in the Saved bar and pick a file to add the bookmarks in it. HackerNewt reads its own [exports](#export), Markdown, JSON or CSV, with their collections and notes (and, from CSV, tags); a `collections.json` from another computer or a backup; and any other text file, taking every Hacker News link in it (`news.ycombinator.com/item?id=…`), for example a reading list from a notes app.",
          "Each collection in the file goes into the one with the same name, made if you don't have it; links outside a `## heading` go to **Saved**. Posts you've already saved stay as they are, and a note or tags in the file are added only where a post has none. A message says how many bookmarks were new, for example **Imported 12 bookmarks from reading.md**. The posts load like any saved post, and read offline once they have.",
        ],
        controls: [
          { icon: "upload", name: "Import", how: "Click", does: "Opens a file picker; nothing changes until you pick a file." },
        ],
      },
      {
        id: "export",
        title: "Export",
        body: [
          "Click the **download** button at the right of the bar and choose where to save. HackerNewt writes the collection you're looking at, or under **All** every collection, each under its own heading. A message at the bottom of the window says how many bookmarks it wrote, for example “Exported 4 bookmarks to Saved.md”.",
          "The file is **Markdown** unless its name ends in `.json`. In Markdown every bookmark is a link: a story links to its article, with its discussion on Hacker News beside it, and shows its points, comments, author and the day you saved it; a comment links to Hacker News and quotes its text. Your [note](#notes) follows as **Note:**. Paste it into a notes app or keep it as a reading list.",
          "Name the file with `.json` instead to get **JSON**: a list of collections, each with its bookmarks' `id`, `title`, `by`, `url`, `hn` (the discussion), `points`, `comments`, `text`, your `note` and `saved` date, for scripts and other tools. Facts HackerNewt doesn't have for an item (one never loaded, for example) are left out.",
          "Name it with `.csv` to get a **spreadsheet**, one row a bookmark: `collection`, `id`, `title`, `by`, `url`, `hn`, `saved`, `tags` (separated by semicolons) and `note`. Excel, Numbers, LibreOffice and Google Sheets open it, so you can look over, sort or trim your bookmarks there, and [Import](#import) on another computer reads it back with its collections, tags and notes, the way History moves with [Export CSV…](/docs/history/#export).",
        ],
      },
      {
        id: "book",
        title: "Save a collection as a book",
        body: [
          "The **book** button beside Export saves the collection you're looking at (or, under **All**, everything you saved) as one PDF: a list of contents, then every story with its text and the comments HackerNewt has, each starting a new page. Choose where to save it; a message says when it's written. Comments still loading are fetched as it saves, and the message says to save again in a moment for all of them.",
          "Where no browser can print a PDF, it's saved as a web page instead, which any browser opens and prints.",
        ],
        shot: { file: "saved-book.webp", alt: "The Saved bar with the pointer on the book button and its tooltip “Save as a book: every story and its comments in one PDF”" },
        controls: [
          { icon: "news", name: "Save as a book", how: "Click", does: "Asks where, then writes the collection as one PDF." },
        ],
      },
      {
        id: "epub",
        title: "Save a collection as an e-book",
        body: [
          "The **quill** button beside it saves the same thing as an **EPUB** e-book, for a reader app or an e-reader: a contents page listing each story with its comment count, then a chapter per story with its text and the comments HackerNewt has, replies indented under what they answer. It's named after the collection, for example “Read later.epub”. Choose where to save it (or, with an [e-reader folder](/docs/data/#ebooks) chosen, it goes straight there); a message says when it's written, and, when comments were still loading, to save again in a moment for all of them.",
        ],
        shot: { file: "saved-epub.webp", alt: "The Saved bar with the pointer on the quill button and its tooltip “Save as an e-book (EPUB) for a reader app or device”" },
        controls: [
          { icon: "quill", name: "Save as an e-book", how: "Click", does: "Asks where, then writes the collection as an EPUB file." },
        ],
      },
    ],
  },
  {
    slug: "read-later",
    kind: "feature",
    title: "Read later",
    subtitle: "A queue of stories that reads offline",
    icon: "later",
    tone: "text-rose",
    group: "You",
    intro:
      "Found a long read you don't have time for now? Queue it in Read later. Like saving, it keeps the story's whole thread and its article, so the queue reads on a train or a plane.",
    hero: { file: "read-later.webp", alt: "The Read later page: the Read later tab lit among All and Saved, with three queued stories as conversation cards" },
    blocks: [
      {
        id: "queue",
        title: "Queueing a story",
        body: [
          "Right-click any story and choose **Save ▸** → **Read later**. HackerNewt fetches its whole thread and, for a link, the article text that [reading mode](/docs/threads/#reader) shows, and keeps them. **Remove from Read later** in the same menu takes it off.",
        ],
        controls: [
          { icon: "later", name: "Read later", how: "Right-click a story → Save ▸", does: "Queues it; a message confirms it." },
          { icon: "later", name: "Remove from Read later", how: "Right-click → Save ▸", does: "Takes it off the queue." },
        ],
      },
      {
        id: "clipboard",
        title: "From the clipboard",
        body: [
          "Someone sent you a Hacker News link? Copy it, then press **Ctrl+V** (**⌘V** on macOS) anywhere you read in HackerNewt, or choose **Read later from the clipboard** in the [command palette](/docs/command-palette/). HackerNewt fetches the story and queues it; the message says **Queued to read later:** and its title. A comment's link queues the story it's under, and a story already in the queue stays where it is (**Already in Read later**).",
          "The link can be a whole address such as **https://news.ycombinator.com/item?id=8863**, the same without **https://**, or just the number. Anything else says **No Hacker News link on the clipboard**. Ctrl+V in a text field still pastes into it.",
        ],
        shot: { file: "palette-later-paste.webp", alt: "The command palette with “clipboard” typed: Read later from the clipboard, Queue the Hacker News link you copied, Ctrl V" },
        controls: [
          { icon: "later", name: "Read later from the clipboard", how: "Ctrl+V  or the palette", does: "Queues the story the copied link points to." },
        ],
      },
      {
        id: "page",
        title: "The queue",
        body: [
          "The **Read later** row in the left panel, under Saved, says how many queued stories you haven't opened, for example **2 to read**, or **All read**, and opens the queue. Like the other rows it can be [moved or hidden](/docs/appearance/#left-panel).",
          "The queue is a collection of its own, so it's also a tab on the [Saved](/docs/saved/) page and works like any collection there: the filter box, notes, export and import.",
        ],
        controls: [
          { icon: "later", name: "Read later (left panel)", how: "Click", does: "Opens the queue." },
          { name: "A story", how: "Click", does: "Opens its thread, from the cache when offline." },
        ],
      },
      {
        id: "order",
        title: "Putting it in order",
        body: [
          "The queue reads in the order you choose. On the Saved page with one collection on show, Read later or any other, and nothing filtered, each card has a strip above it with its place, for example **2 of 4**, and four arrows. Move what you want to read next to the top; [listening](#listen) follows the same order. Typing in the filter, picking a tag or selecting hides the strip, since the cards then aren't the whole collection.",
        ],
        shot: { file: "saved-order.webp", alt: "Read later with a strip over each card, “1 of 4” and its arrows, the pointer on Move down" },
        controls: [
          { icon: "arrow-up", name: "Move to the top / Move up", how: "Click", does: "First in the collection, or one place earlier." },
          { icon: "arrow-down", name: "Move down / Move to the bottom", how: "Click", does: "One place later, or last." },
        ],
      },
      {
        id: "keys",
        title: "From the keyboard",
        body: [
          "Click the Saved page once and the [reading keys](/docs/shortcuts/#reading) work there too: **j** and **k** select a card (it gets an orange outline), **Enter** opens it and **o** its link. With a card selected, **Alt+↑** and **Alt+↓** move it up or down the queue and **Alt+Home** and **Alt+End** to the top or bottom, like the arrows above it; that works with one collection on show and nothing filtered, as the arrows do. **D** steps its [read-by date](#read-by): **Today**, **Tomorrow**, **This Friday** (Monday to Thursday), **In a week**, then no date; the message says which, for example **Read by: Tomorrow**.",
        ],
        shot: { file: "read-later-keys.webp", alt: "Read later with the second card outlined in orange after J J, its chip Read by tomorrow after D D, and the message Read by: Tomorrow" },
        controls: [
          { name: "Select a card", how: "J  K", does: "The next or previous card, in page order." },
          { icon: "arrow-up", name: "Move up / down", how: "Alt+↑  Alt+↓", does: "One place earlier or later in the collection." },
          { icon: "arrow-up", name: "Move to the top / bottom", how: "Alt+Home  Alt+End", does: "First or last." },
          { icon: "bell", name: "Read by", how: "D", does: "The next read-by date for the selected card, then none." },
        ],
      },
      {
        id: "time",
        title: "How long the queue takes",
        body: [
          "Once two stories or more are queued, a line under the listening strip says how long they take to read, for example **About 1 h 25 min of reading, comments included**. Each story counts its article (measured once read, or estimated from the words its link preview counted), or its own text for an Ask HN, and its comments at about 45 words each. A link whose article hasn't been measured yet counts only its comments, and the line names them: **2 articles not timed yet**.",
          "**Shortest first** on the same line puts the queue in order of reading time, the quickest on top, so a spare ten minutes finds something that fits. It's a one-off sort: the queue keeps that order until you move things, [listening](#listen) follows it, and **Undo** puts it back as it was.",
        ],
        controls: [
          { icon: "arrow-up", name: "Shortest first", how: "Click", does: "Sorts the queue by reading time, quickest first, with **Undo**." },
        ],
      },
      {
        id: "spare",
        title: "Something that fits the time you have",
        body: [
          "**I have…** on the same line asks how long you have: **5 minutes**, **10 minutes** or **20 minutes**, each with how many unread stories fit, for example **10 minutes · 2 fit**. Choose one and HackerNewt opens the longest unread story that fits (the higher in the queue, of two the same) and says so, for example **About 8 min: The quiet return of server-rendered HTML**. A time nothing fits is greyed out. Stories whose article hasn't been timed yet aren't offered.",
        ],
        shot: { file: "later-spare.webp", alt: "Read later with the I have… menu open: 5 minutes · 1 fits, 10 minutes · 1 fits, 20 minutes · 1 fits" },
        controls: [
          { icon: "clock", name: "I have…", how: "Click", does: "Opens the three times." },
          { name: "5 / 10 / 20 minutes · N fit", how: "Click", does: "Opens the longest unread story that fits." },
        ],
      },
      {
        id: "tidy",
        title: "Tidying up",
        body: [
          "**Tidy up** on the same line takes stories off in one go: **Remove the 2 you've read**, or **Remove the 3 saved over a month ago**. Each says how many it would take and is greyed out at none, and each offers **Undo**, which puts the whole queue back. A story removed here only leaves Read later; it stays in any other collection it's in.",
        ],
        shot: { file: "later-tidy.webp", alt: "Read later with the line About 1 h 25 min of reading, comments included, Shortest first, and the Tidy up menu open: Remove the 2 you've read, and Remove the 0 saved over a month ago greyed out" },
        controls: [
          { icon: "check", name: "Tidy up", how: "Click", does: "Opens the two choices." },
          { name: "Remove the N you've read", how: "Click", does: "Takes the stories you've opened off the queue." },
          { name: "Remove the N saved over a month ago", how: "Click", does: "Takes the stories queued more than 30 days ago off the queue." },
        ],
      },
      {
        id: "read-by",
        title: "Read by a date",
        body: [
          "Give a queued story a date: right-click it and choose **Save ▸ Read by ▸** **Today**, **Tomorrow**, **This Friday** (offered Monday to Thursday) or **In a week**. Its card in Read later gets a chip, for example **Read by Sunday**; it turns orange on the day (**Read by today**) and says **Overdue since yesterday** once it's past. **No date** takes the date off; so does taking the story out of Read later.",
          "When HackerNewt starts with stories due, a message says so after a few seconds, for example **2 stories in Read later due today**.",
          "While HackerNewt is in the background, a system notification says the same once a day, **Read by today: 2 stories in Read later due today. Click to open the queue.**, and clicking it opens Read later. Turn it off with **Remind me when Read later stories are due** in **Settings → Account**.",
        ],
        shot: { file: "read-by.webp", alt: "Read later with a story's menu open at Save ▸ Read by ▸: Today, Tomorrow, In a week, and the cards' chips Read by today and Read by Sunday" },
        controls: [
          { icon: "bell", name: "Read by ▸", how: "Right-click a queued story → Save ▸", does: "**Today**, **Tomorrow**, **This Friday**, **In a week**; **No date** once one is set." },
          { icon: "bell", name: "Read by … (chip)", how: "Look", does: "On the card in Read later: orange when due or overdue." },
          { icon: "bell", name: "Remind me when Read later stories are due", how: "Click", does: "In **Settings → Account**: the once-a-day notification, on or off. On by default." },
        ],
      },
      {
        id: "listen",
        title: "Listening to the queue",
        body: [
          "Over the queue, a strip offers to **Listen to Read later**: your computer's voice reads each story's title and then its article, and moves on to the next by itself, the way a podcast would. While it plays, the strip says where it is, for example **1 OF 4**, and which story it's reading; **Getting the story…** shows while an article not kept yet loads (up to 15 seconds, then it reads the title alone and moves on).",
          "It uses the same voice as [Read aloud](/docs/threads/#aloud). Starting something else reading aloud, or quitting HackerNewt, stops it.",
        ],
        shot: { file: "later-listen.webp", alt: "The Read later page with the listening strip: 1 OF 4, the first story's title, and Next and Stop" },
        controls: [
          { icon: "volume", name: "Listen to Read later", how: "Click", does: "Starts with the first story in the queue." },
          { icon: "chevron-right", name: "Next", how: "Click", does: "Skips to the next story." },
          { icon: "close", name: "Stop", how: "Click", does: "Stops reading." },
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
          { icon: "eye", name: "Watch for new comments / Stop watching", how: "Right-click a story → Explore ▸", does: "The same as the eye, from the [item menu](/docs/menus/)." },
        ],
      },
      {
        id: "page",
        title: "The Watching page",
        body: [
          "Open it from the **Watching** row in the left panel, between **Saved** and **History**, with the **8** key, or from the [command palette](/docs/command-palette/). Under its name the row says how many stories you watch, for example **3 stories**.",
          "Every story you watch is a card in columns, with its top replies under it, as on [Rising](/docs/rising/). Each card is topped with how many of its comments you haven't read, for example **4 new comments**, or **Nothing new since you read it**. Stories with new comments come first, the most first; the rest follow, newest watch first. While you're on the page cards keep their places, even as counts change. The header counts them, for example **3 stories · 2 with new comments**.",
        ],
        controls: [
          { icon: "eye", name: "Watching (left panel)", how: "Click", does: "Opens the Watching page. The eye fills in while the page is open. When watched stories have new comments, the row shows how many stories, for example **2 stories with new comments**, with a badge." },
          { name: "A card", how: "Click", does: "Opens the story, which marks its comments read." },
          { icon: "eye-on", name: "Lit eye on a card", how: "Click", does: "Stops watching; the card leaves the page." },
        ],
      },
      {
        id: "catch-up",
        title: "Catching up",
        body: [
          "When watched stories have new comments, **Catch up** at the right of the header goes through them one after another, the most new comments first. Each opens with its new comments tagged **New** (and [Show new](/docs/threads/#new) ready), under a bar that says where you are: **Catching up · 1 of 2 · next: Our build cache got 40× faster…**.",
          "**Next thread** moves on; opening a story counts as reading it, so it leaves the list behind it. On the last one the bar says **the last one** and **Done** ends it, with the message **All caught up**. **Stop** ends it where you are.",
          "Catch up can also start from the [tray icon's](/docs/tray-and-hotkey/#tray) menu, which counts the threads waiting, for example **Catch up: 3 threads with new comments**.",
        ],
        shot: { file: "catch-up.webp", alt: "The tool thread opened by Catch up, with the bar “Catching up · 1 of 2 · next: Our build cache got 40× faster when we stopped hashing timestamps”, Stop and Next thread" },
        controls: [
          { icon: "play", name: "Catch up", how: "Click", does: "On the Watching page's header, when any watched story has new comments: opens the first." },
          { icon: "chevron-right", name: "Next thread", how: "Click", does: "Opens the next watched story with new comments." },
          { icon: "check", name: "Done", how: "Click", does: "On the last one: ends it, saying **All caught up**." },
          { icon: "close", name: "Stop", how: "Click", does: "Ends it and leaves you on the thread." },
        ],
      },
      {
        id: "since",
        title: "Since your last Catch up",
        body: [
          "When a Catch up reaches its last thread, HackerNewt notes how many comments each watched story had. From then on the page's header adds how many came in since, across those stories, and when you finished, for example **· 5 comments since your last Catch up, 5h ago**, and the Watching row in the left panel adds **· 5 since Catch up**. The next finished Catch up starts the count again.",
        ],
        shot: { file: "watching-since.webp", alt: "The Watching page's header: 3 stories · 2 with new comments · 5 comments since your last Catch up, 5h ago" },
        controls: [
          { icon: "eye", name: "N comments since your last Catch up", how: "Look", does: "On the header line, once a Catch up has finished. Counted from what's loaded." },
        ],
      },
      {
        id: "morning",
        title: "Catch up in the morning",
        body: [
          "Choose an hour under **Settings → Account → Watching → Catch up in the morning**: **Off** at first, or **7:00**, **8:00**, **9:00** or **10:00**. From then on, once a day at that hour (or as soon as HackerNewt runs after it), a system notification says how many watched threads have something new, for example **Catch up**, then **3 watched threads have new comments. Click to catch up.** Clicking it brings HackerNewt forward and starts [Catch up](#catch-up) on the first. A day with nothing new sends nothing, and [Quiet hours](/docs/account/#quiet-hours) hold it like any other notification.",
        ],
        shot: { file: "settings-catch-up.webp", alt: "Settings, Account: the Watching card with Catch up in the morning set to 8:00, among the notification switches" },
        controls: [
          { icon: "clock", name: "Catch up in the morning", how: "Click", does: "In **Settings → Account → Watching**: **Off**, **7:00**, **8:00**, **9:00** or **10:00**." },
          { icon: "bell", name: "The notification", how: "Click", does: "Starts Catch up on the first watched thread with new comments." },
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
        body: ["The page says “You aren't watching any stories yet” and how to start: the eye under any story, or **Watch for new comments** in its right-click menu, under **Explore ▸**."],
        tip: "The stories you watch are kept in a small file, `watching.json`, in the app's data folder ([where it is](/docs/files/)). Clearing the cache never touches it.",
      },
    ],
  },
  {
    slug: "history",
    kind: "feature",
    title: "History",
    subtitle: "Every story you've opened",
    icon: "clock",
    tone: "text-lagoon",
    group: "You",
    intro:
      "History lists the stories you've opened in HackerNewt, the latest first, grouped by day. Each one says how many comments came in since you read it, so it's also the quickest way back to a discussion you were following. It's kept only on this computer.",
    hero: { file: "history.webp", alt: "The History page: five stories under Today and Yesterday, three with a “+4 new” style chip" },
    blocks: [
      {
        id: "open",
        title: "Opening History",
        body: [
          "Click **History** in the left panel, under **Watching**; its row says how many stories you've read, for example **5 stories read**. **Ctrl H** (⌘ Y on macOS) opens it from anywhere, and so does **History** in the [command palette](/docs/command-palette/).",
          "A story joins History when it [counts as read](/docs/feeds/#read): you opened its thread or its link. Opening it again moves it to the top.",
        ],
        controls: [
          { icon: "clock", name: "History (left panel)", how: "Click  Ctrl H", does: "Opens the page." },
        ],
      },
      {
        id: "list",
        title: "The list",
        body: [
          "Stories are grouped under **Today**, **Yesterday**, a weekday for the last week, then dates. Each row shows when you read it, its title and site, who posted it, its points and comments, and **+3 new** when comments came in since. The newest 500 show; type in **Filter history…** to find older ones by words from the title, the site or the poster's name.",
        ],
        shot: { file: "history.webp", alt: "History rows with read times, titles, sites, posters and new-comment chips" },
        controls: [
          { name: "A row", how: "Click", does: "Opens the story's thread." },
          { name: "Time (“5h”)", how: "Hover", does: "The full date and time you read it." },
          { name: "Title", how: "Hover", does: "The whole title, when it's cut short." },
          { icon: "globe", name: "Site", how: "Click", does: "Opens the [site view](/docs/domains/)." },
          { name: "Poster's name", how: "Click  Hover", does: "Opens their profile; hovering shows their profile card." },
          { icon: "search", name: "Search history, comments too…", how: "Type", does: "Shows only the stories whose title, site or poster has every word you type, or with a comment that has them. See [Searching comments](#search). The **×** at its end clears it." },
          { name: "“brannoch answered ×2”", how: "Look", does: "The poster commented in their own thread after your visit. See [Follow-ups](#followups)." },
          { name: "Remove from History", how: "Right-click a row", does: "Below the usual [item menu](/docs/menus/). The story counts as unread again; the message has **Undo**." },
        ],
      },
      {
        id: "stats",
        title: "Your reading",
        body: [
          "Over the list, a card shows how you read, from the stories you opened: the **Last two weeks** day by day with how many this week, against last week and your streak (for example **23 this week · up 15% on last week · 4 days in a row**), **When you read** by hour of the day (for example **Mostly evenings, around 21:00**), and the **Top sites** you read from. Each story counts once, on its last visit. The card hides while you search.",
        ],
        shot: { file: "history.webp", alt: "History with the Your reading card: bars for the last two weeks and the hours of the day, and the top sites, over the list of stories read" },
        controls: [
          { icon: "chart", name: "A bar", how: "Hover", does: "Its day or hour, and how many stories." },
          { icon: "globe", name: "A top site", how: "Click", does: "Lists only the stories you read from it; see [One site](#site). Clicking it again shows every site." },
        ],
      },
      {
        id: "year",
        title: "Your year",
        body: [
          "Under **Your reading**, the **Your year** card draws the last 53 weeks as a grid, a column a week from Monday to Sunday, the month's name over its first week. Each square is a day, darker the more stories you opened, from none to five or more (**Less ▢▢▢▢▢ More** under it). As on the rest of the card, a story counts once, on the day you last opened it.",
          "The line over the grid sums it up, for example **148 stories read on 61 days · longest streak 9 days · 4 days in a row now**: a streak is days in a row with at least one story opened. The card hides while you search, and until there's a day to show.",
          "A day with a [note](#day-notes) of yours has a violet ring. With the [streak freeze](#streak-freeze) on, a day off it spent keeping a run going has a blue ring, and the line adds how many, for example **· 4 days off kept**.",
        ],
        shot: { file: "history-year.webp", alt: "History's Your year card: a year of small squares in shades of orange by day, month names along the top, and the line with the days read and the longest streak" },
        controls: [
          { icon: "calendar", name: "A day's square", how: "Hover", does: "The day and how many stories you opened, for example **Tue, Dec 8: 3 stories · click to list them**, or **nothing read**; then **Your note: …** on a noted day, and **Day off: the streak freeze kept your run going** on a frozen one." },
          { icon: "calendar", name: "A day's square", how: "Click", does: "Lists only that day's stories; see [One day](#day). Clicking it again shows every day." },
          { name: "N stories read on N days · longest streak · N days in a row now", how: "Look", does: "Over the grid; the last part only while a streak is going." },
          { icon: "download", name: "Save as image…", how: "Click", does: "Opens the picture's menu; see [Your year as an image](#year-image)." },
        ],
      },
      {
        id: "day",
        title: "One day",
        body: [
          "Click a square of **Your year** to see what you read that day. The list below shows only the stories you last opened then, under a bar naming the day and counting them, for example **Friday, December 11, 2026 · 3 stories**, and the square gets an outline. A story you opened again later counts on that later day instead, as everywhere on History.",
          "**Every day** at the bar's right shows the whole list again, as does clicking the same square. The search box still works while a day is picked: it searches within that day.",
        ],
        shot: { file: "history-day.webp", alt: "History with Friday's square outlined in Your year, and under the cards the bar “Friday, December 11, 2026 · 3 stories” with Every day, over the three stories read that day" },
        controls: [
          { icon: "calendar", name: "Friday, December 11, 2026 · 3 stories", how: "Look", does: "The day shown, and how many stories you last opened then." },
          { icon: "close", name: "Every day", how: "Click", does: "Shows the stories of every day again." },
          { icon: "tag", name: "Add a note / Edit note", how: "Click", does: "Asks for a line about the day; see [Notes on days](#day-notes)." },
        ],
      },
      {
        id: "day-notes",
        title: "Notes on days",
        body: [
          "With a day picked, **Add a note** in its bar asks for one line of your own about it, up to 140 characters: **Flight to Lisbon: read offline the whole way**, **Read the whole local-first thread**. Any day can carry a note, read or not. The note then shows under the bar, with **Remove**, and the button becomes **Edit note**.",
          "On **Your year** a noted day has a violet ring and its tooltip ends with **Your note: …**, so the year reads like a diary at a glance. Notes stay on this computer.",
        ],
        shot: { file: "history-day-note.webp", alt: "History with Thursday, December 10, 2026 · 2 stories picked: the bar with Edit note and Every day, and under it the note Flight to Lisbon: read offline the whole way with Remove" },
        controls: [
          { icon: "tag", name: "Add a note", how: "Click", does: "In the day's bar: asks for a line about that day; **Save note** keeps it." },
          { icon: "tag", name: "Edit note", how: "Click", does: "Asks again, with the note filled in." },
          { icon: "close", name: "Remove", how: "Click", does: "Takes the note off the day." },
          { icon: "calendar", name: "A noted day's square", how: "Hover", does: "Ends with **Your note: …**; the square has a violet ring." },
        ],
      },
      {
        id: "site",
        title: "One site",
        body: [
          "Click a site under **Top sites** in **Your reading** to see only the stories you read from it. A bar over the list names it and counts them, for example **lowtide.io · 3 stories**, and the site is drawn bold in Top sites.",
          "**Site page** opens the site's own page, with everything Hacker News has from it; **Every site**, or clicking the same site again, shows the whole list. A picked site works with a picked day and with words in the search box, so **lowtide.io on Tuesday** is two clicks.",
        ],
        shot: { file: "history-site.webp", alt: "History with lowtide.io picked in Top sites, and the bar lowtide.io · 3 stories with Site page and Every site over its stories" },
        controls: [
          { icon: "globe", name: "A top site", how: "Click", does: "Lists only its stories; again, every site." },
          { icon: "link", name: "Site page", how: "Click", does: "Opens the [site view](/docs/domains/)." },
          { icon: "close", name: "Every site", how: "Click", does: "Shows the stories of every site again." },
        ],
      },
      {
        id: "year-image",
        title: "Your year as an image",
        body: [
          "**Save as image…** at the top right of **Your year** opens a menu. **Save image…** saves the grid as a PNG picture, to keep or to share: the squares with the months above them, a title, how many stories you read on how many days and your longest streak, and the legend. It asks where to save, starting in Pictures, with a name such as **My year on Hacker News 2026-12-12.png**, and the message says when it's written.",
        ],
        shot: { file: "history-year-image-menu.webp", alt: "Your year with the Save as image… menu open: Save image…, then Wide (ticked) and Square, for social posts, then In the app's colours (ticked), Light and Dark" },
        controls: [
          { icon: "download", name: "Save as image…", how: "Click", does: "Opens the menu." },
          { icon: "download", name: "Save image…", how: "Click", does: "Asks where, then writes the PNG; the message says, for example, **Saved your year as My year on Hacker News 2026-12-12.png**." },
        ],
      },
      {
        id: "year-image-looks",
        title: "Wide or square, light or dark",
        body: [
          "Under **Save image…** in the menu are two choices, each ticked when in use and remembered for next time. **Wide** draws the whole year in a long strip, the title and totals on one line above it, as here in the app's dark colours.",
          "**In the app's colours**, **Light** and **Dark** pick the picture's colours, so a dark theme needn't mean a dark picture.",
        ],
        shot: { file: "year-image.webp", alt: "The saved wide picture: MY YEAR ON HACKER NEWS, 655 stories on 279 days · longest streak 19 days, a year of orange squares under the month names, Less to More, and HackerNewt" },
        controls: [
          { name: "Wide / Square, for social posts", how: "Click", does: "The picture's shape; the one in use is ticked." },
          { name: "In the app's colours / Light / Dark", how: "Click", does: "The picture's colours; the one in use is ticked." },
        ],
      },
      {
        id: "year-image-square",
        title: "A square picture for social posts",
        body: [
          "**Square, for social posts** draws a 1080 × 1080 picture that fits a post without cropping: a larger title, then the stories, days read and longest streak as big numbers three abreast, then the months, the squares (smaller, to fit) and the legend, centred. Here it is in **Light**.",
        ],
        shot: { file: "year-image-square.webp", alt: "The square picture, light: MY YEAR ON HACKER NEWS, then 781 stories, 253 days read and 30 longest streak in big orange numbers, over the year's squares and the legend" },
      },
      {
        id: "goal",
        title: "A daily reading goal",
        body: [
          "The button at the right of **Your reading** sets how many stories you mean to read a day: **Off** at first (**Set a daily goal**), or **3**, **5** or **10 stories a day**. With a goal set, the header shows today's progress as a short bar and, for example, **4 of 5 today**, turning teal with **Goal met: 5 of 5 today** once you're there.",
          "Opening the story that meets it says so with a message, **Daily goal met: 5 stories read today**, once a day. Today is your computer's day, and a story counts on its last visit, as on the rest of the card; opening one again counts only when it has new comments.",
        ],
        shot: { file: "history-goal.webp", alt: "History's Your reading card with 4 of 5 today and its bar, and the goal menu open: Off, 3, 5 (ticked) and 10 stories a day" },
        controls: [
          { icon: "check", name: "Set a daily goal / Daily goal: 5", how: "Click", does: "Opens **Off**, **3 stories a day**, **5 stories a day** and **10 stories a day**." },
          { name: "4 of 5 today", does: "Today's progress, with a bar." },
        ],
      },
      {
        id: "streak-nudge",
        title: "The evening streak nudge",
        body: [
          "Once you've read on two or more days in a row, HackerNewt keeps an eye on the evening. From 19:00, on a day you haven't opened a story yet, one system notification says how long the run is, for example **Keep your 6-day streak**, then **You've read on 6 days in a row. Open a story today to keep it going.** Clicking it opens History. It comes once a day at most, never on a day you've already read, and [Quiet hours](/docs/account/#quiet-hours) hold it like any other notification.",
          "Turn it off with **Nudge me in the evening to keep my reading streak** in **Settings → Account → Watching**.",
        ],
        shot: { file: "settings-streak-nudge.webp", alt: "Settings, Account: the Watching card's switch Nudge me in the evening to keep my reading streak, on" },
        controls: [
          { icon: "bell", name: "Nudge me in the evening to keep my reading streak", how: "Click", does: "In **Settings → Account → Watching**: the nudge on or off. On by default." },
          { icon: "bell", name: "The notification", how: "Click", does: "Opens History." },
        ],
      },
      {
        id: "streak-freeze",
        title: "The streak freeze",
        body: [
          "A streak ends on the first day you open nothing, which can make one busy day undo weeks. Turn on **Let one day off a week keep my streak** in **Settings → Account → Watching** and a single day without a story in a week, Monday to Sunday, keeps the run going instead: the day adds nothing, but the run carries on past it. A second day off in the same week, or two in a row, still ends it. Today never counts as a day off until it's over.",
          "Each day the freeze spent keeping a run has a blue ring on [Your year](#year), its tooltip says **Day off: the streak freeze kept your run going**, and the line over the grid counts them. The longest streak, the run now and the [evening nudge](#streak-nudge) all count this way while it's on.",
        ],
        shot: { file: "settings-streak-nudge.webp", alt: "Settings, Account: the Watching card with Nudge me in the evening to keep my reading streak, Let one day off a week keep my streak and Bundle saved searches into one morning notification, all on" },
        controls: [
          { icon: "snowflake", name: "Let one day off a week keep my streak", how: "Click", does: "In **Settings → Account → Watching**: the freeze on or off. Off by default." },
          { icon: "calendar", name: "A blue-ringed square", how: "Hover", does: "A day off the freeze spent: **Day off: the streak freeze kept your run going**." },
        ],
      },
      {
        id: "later",
        title: "Read later at a glance",
        body: [
          "Under Your reading, a **Read later** card sums up your [queue](/docs/read-later/): how many stories are **waiting**, how many you've **read, still queued**, how many were **added this week**, how long the **oldest has waited**, the **average wait before reading** (for stories you opened after queueing them), and, when any are due, how many are **due by their read-by date**. It shows once anything is queued.",
        ],
        shot: { file: "history-later-stats.webp", alt: "History with the Read later card: 2 waiting, 2 read still queued, 4 added this week, oldest has waited under a day, average wait before reading under a day, and Open Read later" },
        controls: [
          { icon: "later", name: "Open Read later", how: "Click", does: "Opens the queue on the Saved page." },
        ],
      },
      {
        id: "week",
        title: "Your week",
        body: [
          "A line over the list sums up the last seven days, for example **Your week: 12 stories read · up 20% on the week before**. Click **See your week** for the card: stories read against the week before, your busiest day, how many articles you read and how long they were, the highlights you kept, and the sites you read most. **Hide** folds it back into the line.",
          "**Save as Markdown** opens a preview of the week as Markdown: the card's numbers, then **Read** and **Saved**, every story you opened and every post you saved in those seven days, newest first, each a link to its page. **Stories read** and **Posts saved** at the top put each list in or leave it out, and the preview follows. **Copy** puts the text on the clipboard; **Save…** writes it to a file you choose (in Documents, for example “My week to 2026-12-11.md”). Paste it into a journal or a notes app.",
          "On Sunday evening (from 18:00, once a week) HackerNewt sends the same summary as a system notification, **Your week: 12 stories read**, when it's in the background; clicking it opens the card. Turn it off with **Weekly report** in **Settings → Account**.",
        ],
        shot: { file: "history-week.webp", alt: "History with the Your week card open: stories read, busiest day, articles, highlights kept and the top sites, with a Hide button" },
        controls: [
          { icon: "chart", name: "See your week", how: "Click", does: "Opens the card." },
          { icon: "download", name: "Save as Markdown", how: "Click", does: "Opens the preview." },
          { icon: "close", name: "Hide", how: "Click", does: "Folds it back into one line." },
          { icon: "globe", name: "A site", how: "Click", does: "Opens the [site view](/docs/domains/)." },
          { icon: "bell", name: "Weekly report", how: "Click", does: "In **Settings → Account**: the Sunday notification, on or off. On by default." },
        ],
      },
      {
        id: "week-preview",
        title: "Your week as Markdown",
        body: ["The preview shows exactly what will be copied or saved, in a monospaced box that scrolls."],
        shot: { file: "history-week-preview.webp", alt: "The Your week as Markdown dialog: Stories read and Posts saved lit, the Markdown text of the week, and Cancel, Copy and Save…" },
        controls: [
          { icon: "check", name: "Stories read / Posts saved", how: "Click", does: "Puts that list in (lit) or leaves it out." },
          { icon: "win-close", name: "Cancel", how: "Click", does: "Closes the preview." },
          { icon: "copy", name: "Copy", how: "Click", does: "Copies the text shown; a message says so." },
          { icon: "download", name: "Save…", how: "Click", does: "Asks where, then writes the text shown as a Markdown file; a message names it." },
        ],
      },
      {
        id: "search",
        title: "Searching comments",
        body: [
          "The box also searches the text of every comment kept on this computer under the stories you've read, offline. A story shows when its title, site or poster matches, or when any comment in its thread holds every word you typed. Under it, up to three matching comments show who wrote them and a piece of the text around the first word, the words marked.",
        ],
        shot: { file: "history-search.webp", alt: "History with “checkpoint” typed: the SQLite WAL story, and under it quietlamp's comment with “checkpoint” marked" },
        controls: [
          { icon: "comment", name: "A matching comment", how: "Click", does: "Opens that comment." },
        ],
      },
      {
        id: "export",
        title: "Exporting your history",
        body: [
          "**Export CSV…** at the right of the list's header asks where to save, starting in Documents, and writes every story in your History, newest first, as a spreadsheet file, for example **HackerNewt history 2026-12-12.csv**. Each row has when you opened it, the title, the site, the link, the thread on Hacker News, how many comments it had when you read it and has now, and its article's reading time in minutes when it was measured. The message says how many stories it wrote. Excel, Numbers, LibreOffice and Google Sheets all open it.",
        ],
        controls: [
          { icon: "download", name: "Export CSV…", how: "Click", does: "Saves all of History as a CSV file; the message names it, for example **Exported 148 stories to HackerNewt history 2026-12-12.csv**." },
        ],
      },
      {
        id: "import",
        title: "Importing a history",
        body: [
          "**Import CSV…**, next to Export, reads a file that Export CSV wrote, on this computer or another, and adds its visits to your History: handy for moving to a new computer, or putting two together. A story already in your History keeps whichever visit is later, so importing the same file twice changes nothing. Any CSV with **opened** and **thread** columns works; **comments_seen**, when there, sets how many comments count as already seen.",
          "The button shows even when History is empty, so a new computer can start from your old one.",
        ],
        shot: { file: "history.webp", alt: "The top of History, with Export CSV… and Import CSV… beside the search box" },
        controls: [
          { icon: "upload", name: "Import CSV…", how: "Click", does: "Asks for a file, then adds its visits. The message says, for example, **Added 148 visits to History from HackerNewt history 2026-12-12.csv**, or **Everything in … is already in History**." },
        ],
      },
      {
        id: "followups",
        title: "Follow-ups",
        body: [
          "When the person who posted a story you read comments in its thread afterwards, often answering questions, History marks the story, for example **brannoch answered ×2**, next to its **+4 new** count. Opening the story clears it; the answers are marked **New** there.",
          "Every 20 minutes HackerNewt checks the stories you read in the last 3 days (up to 25) with Hacker News search. While it's in the background, a system notification says so, for example **brannoch answered in their thread**; clicking it opens the story. Turn it off in **Settings → Account → Watching → Notify me when a poster answers in a thread I read**.",
        ],
      },
      {
        id: "keys",
        title: "From the keyboard",
        body: ["Click the page once and the [reading keys](/docs/shortcuts/#reading) work: **j** and **k** select rows, **Enter** opens the story and **o** its link."],
      },
    ],
  },
  {
    slug: "highlights",
    kind: "feature",
    title: "Highlights",
    subtitle: "Passages you kept, with your notes",
    icon: "highlight",
    tone: "text-amber",
    group: "Your things",
    intro:
      "Keep the passage that made you think: a few sentences of a comment or an article, with a note on why. Highlights collect on their own page, newest first, to find again and copy into your notes.",
    hero: { file: "highlights.webp", alt: "The Highlights page: four passages from the Driftwood and build cache threads, each with its note, author and story, and Open, Note…, Copy and Remove" },
    blocks: [
      {
        id: "keep",
        title: "Keeping a passage",
        body: [
          "Right-click a comment (or a post with text) and choose **Save ▸** → **Highlight a passage…**, press **Shift+H** on the comment you selected with j / k, or click **Highlight** over an article in [reading mode](/docs/threads/#reader). A dialog lists the text sentence by sentence: click the ones to keep, in any order (a gap between them becomes “…”), add a note if you like, and click **Save highlight**.",
        ],
        shot: { file: "highlight-picker.webp", alt: "The Highlight a passage dialog over the Driftwood thread: brannoch's comment in three sentences, the first two picked with an amber edge, “2 picked”, the note “Why plain files beat a sync service” and Save highlight" },
        controls: [
          { icon: "highlight", name: "Highlight a passage…", how: "Right-click → Save ▸", does: "In the [item menu](/docs/menus/) of anything with text." },
          { icon: "highlight", name: "Highlight", how: "Click", does: "Over an article you read in the app: the same dialog, with the article's text." },
          { icon: "highlight", name: "Highlight the selected comment", how: "Shift+H", does: "While reading: the same dialog for the comment you selected with j / k (or the post itself, when it has text)." },
          { name: "A sentence", how: "Click", does: "Picks it, or unpicks it. The line at the top counts them." },
          { icon: "check", name: "Save highlight", how: "Click", does: "Keeps the passage and your note. Dimmed until a sentence is picked; **Cancel** closes the dialog." },
        ],
      },
      {
        id: "page",
        title: "The page",
        body: [
          "Open **Highlights** in the left panel, under History (it says how many you have), or from the [command palette](/docs/command-palette/). Each highlight shows the passage with an amber rule, your note, who wrote it and on which story, and when you kept it.",
        ],
        controls: [
          { icon: "search", name: "Find in highlights", how: "Type", does: "Keeps the highlights with every word you type in their passage, note, author or story." },
          { icon: "copy", name: "Copy all as Markdown", how: "Click", does: "Every highlight as a Markdown quote, credited and linked, ready for your notes." },
          { icon: "download", name: "Export for Readwise…", how: "Click", does: "Saves every highlight as a CSV file Readwise can import; see [Highlights in Readwise](#readwise)." },
          { icon: "thread", name: "Open", how: "Click", does: "Opens the comment or story it's from." },
          { icon: "pencil", name: "Note…", how: "Click", does: "Write or change your note." },
          { icon: "copy", name: "Copy", how: "Click", does: "This highlight as a Markdown quote: the passage, **— name, on [story](link)**, then your note." },
          { icon: "close", name: "Remove", how: "Click", does: "Takes it away; the message has **Undo**." },
        ],
        tip: "Highlights are kept on this computer, in its database. The Highlights row can be [moved or hidden](/docs/appearance/#left-panel) like the other pages.",
      },
      {
        id: "readwise",
        title: "Highlights in Readwise",
        body: [
          "If you keep your reading in Readwise, **Export for Readwise…** in the Highlights header saves every highlight as a CSV file in Readwise's import layout: **Highlight, Title, Author, URL, Note, Location, Date**. It asks where to save, starting in Documents, with a name such as **HackerNewt highlights for Readwise 2026-12-12.csv**.",
          "The highlight is the passage, the title its story's, the author whoever wrote it, the URL its Hacker News page and the date when you kept it. Tags go into the note as Readwise's **.tag** words (a tag with spaces gets dashes, **.open-source**), so they arrive tagged. The message after saving says where to import the file: **readwise.io/import_bulk**.",
        ],
        shot: { file: "highlights.webp", alt: "Highlights with its header: Copy all as Markdown, Export for Readwise… and the folder button, over the kept passages" },
        controls: [
          { icon: "download", name: "Export for Readwise…", how: "Click", does: "Asks where, then writes the file; the message says, for example, **Exported 5 highlights to HackerNewt highlights for Readwise 2026-12-12.csv: import it at readwise.io/import_bulk**." },
        ],
      },
      {
        id: "tags",
        title: "Tags",
        body: [
          "Group passages by subject: **Tags…** under a highlight asks for its tags, separated by commas, for example **sync, ideas**, and **Save tags** keeps them, in lower case. They show on the card in teal, **#sync #ideas**, and [Copy](#page) adds a **Tags:** line to the Markdown.",
          "Once any passage has a tag, a row under the search box lists them, the most used first, each with its count: **All · #sync 4 · #ci 1**. Click one to see only its passages; click it again, or **All**, to see every one. Searching works within the tag.",
        ],
        shot: { file: "highlights-tags.webp", alt: "The Highlights page with the tag row All, #sync 4, #ci 1, #decisions 1, #ideas 1 and #open source 1, #sync picked, and the passages tagged sync" },
        controls: [
          { icon: "tag", name: "Tags…", how: "Click", does: "Under a highlight: the **Tags for this passage** dialog. Clear the box to take every tag off." },
          { name: "All / #tag N", how: "Click", does: "Shows the passages with that tag, or all of them." },
        ],
      },
      {
        id: "revisit",
        title: "Revisit",
        body: [
          "Kept passages are easy to forget. Once you have highlights a week old or more, the top of the page brings one back each day in a **Revisit** card: the passage, who wrote it and on which story, your note, and when you kept it, for example **A passage you kept on Nov 26**. The day picks it, so it stays the same until tomorrow. The card hides while you search.",
        ],
        shot: { file: "highlights-revisit.webp", alt: "The Highlights page with the Revisit card on top: “The plain-files approach is the right call.” by brannoch, the note, and Open and Another" },
        controls: [
          { icon: "thread", name: "Open", how: "Click", does: "Opens the comment or story it's from." },
          { icon: "refresh", name: "Another", how: "Click", does: "Shows a different passage a week old or more; the card keeps it until you quit." },
        ],
      },
      {
        id: "digest",
        title: "The Revisit digest",
        body: [
          "On Monday mornings, from 9:00, a system notification brings back three passages a week old or more: **3 passages to revisit**, then the first one and who wrote it. Clicking it opens Highlights. It comes once a week, only when you have passages that old, and [Quiet hours](/docs/account/#quiet-hours) hold it. Turn it off with **Revisit digest** in **Settings → Account**, under Daily digest.",
        ],
        shot: { file: "settings-revisit-digest.webp", alt: "Settings, Account: the Daily digest card with Weekly report and Revisit digest switched on" },
        controls: [
          { icon: "highlight", name: "Revisit digest", how: "Click", does: "In **Settings → Account**: the Monday notification, on or off. On by default." },
        ],
      },
      {
        id: "folder",
        title: "Keeping them in a folder",
        body: [
          "To have your highlights in a notes app such as Obsidian, click **Keep in a folder…** at the top of the page and choose a folder. HackerNewt writes one Markdown file per story, named after it: each passage as a quote, who wrote it with a link, and your note. From then on the files follow your highlights: adding, changing or removing one rewrites its story's file, and a story's file goes when its last highlight does.",
          "Tags go along: a passage's [tags](#tags) are written under it as `#tag`, which Obsidian and similar apps pick up, and each tag gets a file of its own in a **Tags** folder inside, for example **Tags/sync.md**, with every passage that carries it and a link back to its story's file (`[[Show HN- Driftwood]]`) and to Hacker News.",
          "HackerNewt only touches the files it wrote (it keeps a list of them in the folder, `.hackernewt-highlights.json`), so the folder can hold your own notes too.",
        ],
        shot: { file: "highlights-folder.webp", alt: "The Highlights page with the In a folder menu open: Write them again now, Show the folder, Stop keeping them there" },
        controls: [
          { icon: "folder", name: "Keep in a folder…", how: "Click", does: "Asks for a folder and writes every highlight there. The message says how many files." },
          { icon: "folder", name: "In a folder ▸", how: "Click", does: "Once a folder is chosen; its tooltip names it. **Write them again now**, **Show the folder** in your file manager, or **Stop keeping them there** (the files stay)." },
        ],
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
        id: "your-posts",
        title: "Your posts",
        body: [
          "When the watched name has posted stories in the last two days, a **Your posts** card at the top of the Inbox follows each one: its title, points, comments and age, a small line of its points over time, and where it stands, for example **#4 on the front page** or **Not on the front page**. The stories are checked every five minutes, so the line fills in as they climb.",
          "When one of them reaches the front page (the first 30 of Top Stories), you hear about it once: a message in the app, for example **Your story is on the front page at #12: …**, or a system notification, **Your story reached the front page at #12**, while HackerNewt is in the background.",
        ],
        controls: [
          { icon: "thread", name: "A story", how: "Click", does: "Opens its thread." },
          { icon: "trend", name: "The points line", how: "Hover", does: "Shows how many points it gained in the last hour. See [Score trends](/docs/score-trends/)." },
        ],
        tip: "How the watched person's karma grows is drawn on [their profile](/docs/profiles/#karma).",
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
    slug: "who-is-hiring",
    kind: "feature",
    title: "Who is hiring",
    subtitle: "This month's job postings, filtered",
    icon: "briefcase",
    tone: "text-lagoon",
    group: "You",
    intro:
      "At the start of each month, Hacker News posts **Ask HN: Who is hiring?**, and hundreds of companies answer, one comment each. **Who is hiring** in the left panel turns this month's thread into a board you can filter: one card per posting, with its company, role, place and terms as tags.",
    hero: { file: "hiring.webp", alt: "The Who is hiring board for December 2026: 10 postings, a filter box, Remote, Onsite and Visa switches, and cards for Quillstack, Pebblestat and Slowcraft" },
    blocks: [
      {
        id: "board",
        title: "The board",
        body: [
          "The header names the thread, for example **Who is hiring? (December 2026)**, and how many postings it has. Each card starts with the company, then the parts of the posting's first line as tags (role, city, salary), with **Remote**, **Onsite** and **Visa** lit when the posting says so. Under them is the posting's text and who posted it.",
          "The thread is read once each time HackerNewt starts. If it can't be found, the board says so; click the refresh button to try again.",
        ],
        controls: [
          { icon: "briefcase", name: "Who is hiring (left panel)", how: "Click", does: "Opens the board. **Who is hiring** in the [command palette](/docs/command-palette/) does too." },
          { icon: "thread", name: "Open thread", how: "Click", does: "Opens the whole Ask HN thread." },
          { icon: "refresh", name: "Read the thread again", how: "Click", does: "Fetches this month's thread again." },
          { icon: "comment", name: "Open the posting", how: "Click", does: "Opens that comment as a thread, to read the replies or answer it." },
        ],
      },
      {
        id: "filter",
        title: "Filtering",
        body: [
          "Type in **Filter: rust, berlin, senior…** to keep the postings that mention every word you type, anywhere in the text: a language, a city, a company. The switches narrow it further. With nothing left, the board says **No postings match. Try fewer words or switches.**",
        ],
        shot: { file: "hiring-filter.webp", alt: "The Who is hiring board filtered by “rust” with Remote on, leaving the postings that mention Rust and remote work" },
        controls: [
          { icon: "search", name: "Filter box", how: "Type", does: "Keeps the postings that have every word, ignoring case." },
          { name: "Remote / Onsite / Visa", how: "Click", does: "Keeps only the postings that say so. Click again to turn the switch off." },
        ],
        tip: "The [Jobs board](/docs/jobs/) and the [job board](/docs/job-board/) in the left panel list YC companies' own job posts; Who is hiring is the much larger monthly thread.",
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
