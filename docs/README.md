# HackerNewt website and docs

The website for HackerNewt at **https://hackernewt.raitucarp.name**: a
landing page and a full user guide under `/docs/`. Built with Next.js (App
Router, static export) and Tailwind CSS v4, and published to GitHub Pages by
[`.github/workflows/pages.yml`](../.github/workflows/pages.yml) on every push
to `main` that touches `docs/` or the app's icons.

```sh
pnpm install
pnpm dev     # http://localhost:3000
pnpm lint    # type-check
pnpm build   # static site in ./out
```

`dev`, `build` and `lint` first run `scripts/icons.mjs`, which copies the
app's own SVG icons from `crates/hackernewt/assets/icons` into `public/icons`
(not committed), so the site draws exactly the same glyphs as the app.

## Layout

| Where | What |
| --- | --- |
| `app/globals.css` | The app's palettes as CSS variables: Ember Night (dark, default) and Ember Day (`[data-theme="light"]`), plus the panel, card and masonry classes. |
| `app/page.tsx`, `components/landing/` | The landing page: hero, features, speed, shortcuts, download, support, footer. |
| `app/docs/` | The docs: `/docs/` lists every page, `/docs/<slug>/` renders one with the sidebar, "On this page" and previous/next. |
| `components/docs/` | Docs rendering: sidebar, screenshot frame, control tables, blocks. |
| `components/ui/` | Shared pieces: the title bar, app icons, theme toggle, the Ctrl K search, rich text. |
| `lib/docs/*.ts` | **The docs content**, one file per group (start, reading, people, you, yours, reference); `lib/docs/index.ts` sets the order. |
| `lib/features.ts` | Landing-page feature cards, each linking to its docs page and screenshot. |
| `lib/site.ts` | Links: site, repository, releases, author, Ko-fi. |
| `public/shots/` | Screenshots of the desktop app, as `.webp`. |

## Writing docs

A page is a `DocPage` (`lib/types.ts`): a title, an intro, an optional hero
screenshot and a list of blocks. A block has body paragraphs, an optional
`shot`, and `controls`: one row for every clickable thing in that part of
the app, saying how to use it (Click, Right-click, Hover, a key) and what it
does. Text understands `**bold**`, `` `code` `` and `[links](/docs/slug/)`.

**Every feature ships with its docs.** When the app gains a view, button,
menu entry, setting or shortcut, add or update its controls here and
recapture the screenshots it changes, in the same pull request.

## Screenshots

Capture the app window at 1600 × 1000 (window borders cropped, 1584 × 984),
in the dark Ember Night theme unless the shot is about themes, and save it as
`.webp` in `public/shots/` under the name the docs use. Keep them free of
anything private: local folder paths, the signed-in account, other people's
email addresses in profiles. Blur those before committing.

## Downloads

The Download section links to
`https://github.com/raitucarp/hackernewt/releases/latest/download/<asset>`.
The release workflow ([`.github/workflows/release.yml`](../.github/workflows/release.yml))
publishes assets under the same names every time, so these links always
fetch the newest stable release without touching the site. If you rename an
asset there, rename it in `components/landing/Download.tsx` too.

## Hosting on the custom domain

1. **Settings → Pages → Source**: GitHub Actions.
2. **Settings → Pages → Custom domain**: `hackernewt.raitucarp.name`, then
   tick **Enforce HTTPS** once the certificate is issued.
3. DNS: a `CNAME` record for `hackernewt` on `raitucarp.name` pointing at
   `raitucarp.github.io`.

`public/CNAME` records the domain in the exported site as well. With a
custom domain the site is served from the root, so `actions/configure-pages`
reports an empty base path; on a plain `*.github.io/hackernewt` URL it
reports `/hackernewt` and `next.config.ts` prefixes every link and asset with
it.
