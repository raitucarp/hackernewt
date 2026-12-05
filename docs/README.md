# HackerNewt landing page

The website for HackerNewt at **https://hackernewt.raitucarp.name**, built
with Next.js (App Router, static export) and Tailwind CSS, and published to
GitHub Pages by [`.github/workflows/pages.yml`](../.github/workflows/pages.yml)
on every push to `main` that touches `docs/`.

```sh
pnpm install
pnpm dev     # http://localhost:3000
pnpm lint    # type-check
pnpm build   # static site in ./out
```

- Colours come from the app's default "Ember Night" theme (`app/globals.css`).
- Links (site, repository, releases, author, Ko-fi) live in `lib/site.ts`.
- Feature cards live in `lib/features.ts`.
- `public/screenshot.png` is a capture of the desktop app.

## Downloads

The Download section links to
`https://github.com/raitucarp/hackernewt/releases/latest/download/<asset>`.
The release workflow ([`.github/workflows/release.yml`](../.github/workflows/release.yml))
publishes assets under the same names every time, so these links always
fetch the newest stable release without touching the site. If you rename an
asset there, rename it in `components/Download.tsx` too.

## Hosting on the custom domain

1. **Settings → Pages → Source**: GitHub Actions.
2. **Settings → Pages → Custom domain**: `hackernewt.raitucarp.name`, then
   tick **Enforce HTTPS** once the certificate is issued.
3. DNS: a `CNAME` record for `hackernewt` on `raitucarp.name` pointing at
   `raitucarp.github.io`.

`public/CNAME` records the domain in the exported site as well. With a
custom domain the site is served from the root, so `actions/configure-pages`
reports an empty base path; on a plain `*.github.io/hackernewt` URL it
reports `/hackernewt` and `next.config.ts` prefixes every link with it.
