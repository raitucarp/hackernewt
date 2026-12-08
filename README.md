<p align="center">
  <img src="crates/hackernewt/assets/windows/hackernewt-256.png" width="96" alt="HackerNewt logo">
</p>

<h1 align="center">HackerNewt</h1>

<p align="center">
  A fast, native desktop reader for Hacker News, written in Rust with GPUI.<br>
  <a href="https://hackernewt.raitucarp.name"><b>hackernewt.raitucarp.name</b></a>
  ·
  <a href="https://hackernewt.raitucarp.name/download/">Download</a>
  ·
  <a href="https://hackernewt.raitucarp.name/docs/">Docs</a>
</p>

<p align="center">
  <a href="https://github.com/raitucarp/hackernewt/actions/workflows/ci.yml"><img src="https://github.com/raitucarp/hackernewt/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="https://github.com/raitucarp/hackernewt/actions/workflows/release.yml"><img src="https://github.com/raitucarp/hackernewt/actions/workflows/release.yml/badge.svg" alt="Release"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue" alt="MIT license"></a>
</p>

![HackerNewt showing Top Stories with comment chains, the job board and live activity](docs/public/shots/feed.webp)

## What it does

- **Live, not refreshed.** Rankings, scores and new comments stream in over
  Server-Sent Events from the official Firebase API. When the ranking order
  changes after you've scrolled, the page doesn't move under you; a
  "Rankings updated" pill in the header waits until you click it.
- **Context that stays put.** Each story's top comments sit under it as reply
  chains, laid out in columns that re-flow as the window resizes. Scroll past
  a story into its comments and a bar with its title sticks to the top of the
  feed. Threads do the same with the story, and profiles with the person's
  name and karma.
- **Readable comments.** Hacker News HTML is converted to GitHub-flavoured
  Markdown: quotes, code blocks, italics and links render properly. Hover a
  link to preview it; links to other HN items open in the app.
- **Bookmarks and collections.** Save any story or comment, sort them into
  your own collections, and find them on the Saved page. They live in a plain
  `collections.json` on your machine. Export any collection, or all of
  them, to Markdown or JSON.
- **Follow people.** Click Follow on a profile, a profile tile or a hover
  card, or choose Follow author on any post. The Following page in the left
  panel shows the newest stories and comments of everyone you follow, and a
  chip per person narrows it to one. A count on the Following row, New tags
  and optional system notifications tell you when they post, and their names
  and avatars stand out in every thread. The list is a plain `follows.json`
  on your machine; Hacker News is never told.
- **Watch a story.** Click the eye under any story, or choose Watch for new
  comments in its right-click menu. The Watching page (key 8) counts the
  comments you haven't read on each story you watch, a count on its row
  tells you when there are new ones, and an optional system notification
  arrives while you're elsewhere. The list is a plain `watching.json` on
  your machine.
- **Submit a story.** Post a link, an Ask HN or a Show HN with your account
  from the + in the left panel. The form adds the prefix, counts the title
  and says what to fix before anything is sent.
- **Reading mode.** Press R in a thread to read the linked article above
  the comments: just its text, headings, lists and code, with a reading
  time. Leave it on and every thread opens with its article.
- **New since your last visit.** Reopen a story and the comments posted
  since you last read it are tagged New; Show new (or N) lists just those,
  with the replies that lead to each.
- **Read a thread from the keyboard.** j and k walk through every
  conversation card, Enter opens one, n and p jump between new comments.
- **Find in a thread.** Ctrl+F searches every comment under a story, even
  the replies a conversation card leaves out, and lists each match with the
  replies that lead to it. Enter and Shift+Enter jump between them.
- **Mute and highlight.** Hide stories by title words, sites or people from
  every feed, or mark the ones you care about with an amber edge and an
  optional notification. Add rules in Settings → Mute & highlight or from a
  story's right-click menu; they're kept in `filters.json` on your machine.
- **See what's climbing.** A small line beside every story's points shows how
  they grew since it was posted, with the last hour's gain; a story's page
  charts its points and comments over time. Hacker News keeps no score
  history, so HackerNewt records its own, locally.
- **Rising.** A page that ranks stories by the points they gained in the
  last hour, so you catch a story while it is taking off. Press 7, and
  turn on Rising alerts to be notified when a story climbs past +25, +50,
  +100 or +200 points in an hour.
- **Command palette.** Ctrl+P (⌘P) jumps to any page, setting, collection,
  person you follow or loaded story from a few letters, and reads `#8863`,
  `@name`, a site or an HN link as a place to go.
- **Remembers what you read.** Read stories are dimmed, and a "+12 new" badge
  shows how much a thread has grown since your last visit.
- **Who's active, right now.** The right panel shows faces whose profiles
  just changed and the stories and comments HN reports as just posted or
  changed. Open either as a full page of profile tiles (filtered to people
  you know or sorted by karma or account age) or conversation cards; new
  arrivals wait behind a pill instead of moving what you read.
- **Badges.** Profiles, hover cards and profile tiles show badges for
  tenure, karma, posts and recent activity, from Newcomer to Pioneer.
- **Boards for Ask, Show and Jobs.** Ask HN reads like a Q&A site (votes,
  answers, the question and who asked), Show HN like a launch board (logo,
  name and tagline from the title, upvote box), and Jobs as a board of
  company, role, place, seniority and remote, with Apply on every row.
- **A calm job board.** Hacker News job posts in the left panel as clean
  cards with role, seniority, location and remote filters, and a quiet
  season mark for each YC batch.
- **Vote and reply.** Sign in to upvote and reply. Your password goes straight
  to news.ycombinator.com; only the session cookie is kept.
- **Hear back.** Hacker News never tells you about replies; the Inbox does.
  It watches your 30 newest posts and badges new direct replies. Replies are
  public, so a username is enough, no sign-in needed.
- **Yours to shape.** Dark and light themes, your own JSON themes with live
  reload, any font, DiceBear avatars in 30 styles, and live / polling / paused
  sync.
- **Works offline.** Everything fetched is cached locally (redb + files) and
  shown instantly on the next start. Saved posts keep their whole thread
  and article, even through Clear cache. When Hacker News stops answering,
  the title bar says so and live lists wait instead of reconnecting.

## Install

Grab the latest build for your platform from
[the download page](https://hackernewt.raitucarp.name/download/) or
[GitHub Releases](https://github.com/raitucarp/hackernewt/releases/latest):

| Platform | Files |
|---|---|
| Windows 10/11 x64 | `HackerNewt-windows-x64-setup.exe` (per-user installer) or `HackerNewt-windows-x64.zip` (portable) |
| macOS 11+ (Apple silicon and Intel) | `HackerNewt-macos-universal.dmg` or `.zip` |
| Linux x86_64 / aarch64 | `HackerNewt-linux-x86_64.deb` or `HackerNewt-linux-x86_64.tar.gz` (ARM64: `-aarch64` instead of `-x86_64`). In the extracted `.tar.gz`, run `./install.sh`. |

Every release ships `SHA256SUMS.txt`, and each file has a build-provenance
attestation: `gh attestation verify <file> --repo raitucarp/hackernewt`.

## Build from source

The toolchain is pinned in `rust-toolchain.toml`; rustup installs it on first
use.

```sh
git clone https://github.com/raitucarp/hackernewt
cd hackernewt
cargo run --release -p hackernewt
```

Platform prerequisites (the same ones CI installs, see
[`.github/actions/gpui-deps`](.github/actions/gpui-deps/action.yml)):

- **Windows**: Visual Studio Build Tools with the C++ workload.
- **macOS**: Xcode (GPUI compiles its Metal shaders with `xcrun metal`; on
  Xcode 26 run `xcodebuild -downloadComponent MetalToolchain` once).
- **Linux** (Debian/Ubuntu names):
  `pkg-config clang cmake libxkbcommon-dev libxkbcommon-x11-dev libwayland-dev libx11-xcb-dev libxcb1-dev libvulkan-dev libfontconfig1-dev libfreetype-dev`

Set `RUST_LOG=hackernewt=debug` to see what the app is doing.

## Workspace

| Crate | What it is |
|---|---|
| [`hackernewt`](crates/hackernewt) | The desktop app: GPUI views, state, themes, settings |
| [`hn-api`](crates/hn-api) | Typed client for the HN Firebase API, its SSE streams, Algolia search, OpenGraph previews and DiceBear avatars |
| [`hn-cache`](crates/hn-cache) | Local persistence: redb for structured data, files for media, pruning |
| [`hn-sync`](crates/hn-sync) | The sync engine on its own Tokio runtime: live streams, cache-first fetching, media downloads |
| [`hn-jobs`](crates/hn-jobs) | Parses free-form job titles into company, YC cohort, roles, seniority and location |

Conventions: every Rust file stays at **200 lines or fewer** (CI enforces
it), formatting follows `rustfmt.toml`, and clippy runs with warnings denied.

```sh
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## Packaging and releases

- `packaging/windows/build.ps1`: NSIS installer and portable zip.
- `packaging/macos/bundle.sh`: universal `.app`, `.dmg` and `.zip`, signed
  ad hoc or with a Developer ID.
- `packaging/linux/bundle.sh`: `.tar.gz` with `install.sh`, and a `.deb`.

Releases are cut by pushing a tag that matches the version in `Cargo.toml`:

```sh
git tag v0.1.0
git push origin v0.1.0
```

[`.github/workflows/release.yml`](.github/workflows/release.yml) then builds
on Windows, macOS and Linux (x86_64 and aarch64), attests every file, and
publishes the GitHub release. The landing page in [`docs/`](docs) is deployed
to GitHub Pages by [`pages.yml`](.github/workflows/pages.yml).

## License

[MIT](LICENSE). Made by [@raitucarp](https://raitucarp.name). If HackerNewt
is useful to you, you can [buy me a coffee](https://ko-fi.com/raitucarp).
