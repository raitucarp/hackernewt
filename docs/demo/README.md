# Demo data

`fixture.json` is a small, made-up Hacker News: a dozen stories with
conversations, eight job posts, a few people with bios, link previews and
site icons. Every person, company, site and post in it is invented.

```sh
cargo run -p hackernewt -- --demo docs/demo/fixture.json --open item:47100001
```

In demo mode the app starts on a fresh data folder of its own (in the
system temp folder, wiped each run) and answers every Hacker News, search
and release request from the fixture. Only DiceBear avatars still come from
the network; they are drawn from the username alone. Signing in, voting and
replying are turned off.

## Flags

| Flag | Does |
| --- | --- |
| `--demo <file>` | Start in demo mode with this fixture. |
| `--open <where>` | `feed:top\|new\|best\|ask\|show\|jobs`, `item:<id>`, `user:<name>`, `domain:<host>`, `rising`, `watching`, `saved`, `following`, `inbox`, `profiles`, `live`, `settings:<tab>` |
| `--theme <name>` | A theme by name, e.g. `"Ember Day"`. |
| `--search <text>` | Type `text` into the search box and show the results. |
| `--palette <text>` | Open the command palette with `text` typed in (`""` for empty). |
| `--json <id>` | Open the JSON viewer on an item. |
| `--size <w>x<h>` | Window size in logical pixels. |

## The file

```jsonc
{
  "app": { "saved": [47100001], "following": ["oskarv"], "following_new": 2, "inbox": "mirelle",
           "watching": [{ "id": 47100003, "new": 4 }], "recent_searches": ["sqlite wal"],
           "notes": { "47100001": "Try this for the team wiki" } },
  // bookmarks; people to follow; how many of each one's newest posts start out new; whose replies the Inbox watches;
  // stories to watch, each with how many of its comments start out unread; searches run before, newest first;
  // your notes on saved posts, by id
  "users": [{ "id": "mirelle", "karma": 8421, "joined": "9y", "about": "HTML" }],
  "stories": [
    { "id": 47100001, "by": "mirelle", "ago": "6h", "score": 742, "title": "…", "url": "…", "text": "HTML",
      "comments": [{ "by": "ann", "ago": "5h", "text": "HTML", "replies": [ … ] }] },
    { "id": 47100101, "type": "job", "by": "acme", "ago": "3h", "title": "Acme (YC W25) Is Hiring …", "url": "…" }
  ],
  "previews": { "<page url>": { "title": "…", "description": "…", "image": "media/x.png", "site": "…" } },
  "icons": { "<host>": "media/host.png" },
  "json": { "<any url>": { } }                              // answered as is (the release check)
}
```

- Times are relative to launch: `45s`, `20m`, `3h`, `2d`, `5w`, `7y`. A
  reply is never older than what it answers.
- Each story gets a made-up score history, climbing from 1 point when it
  was posted to its `score` just now, so its trend lines have a shape on
  the first launch. The same file always draws the same curves.
- Comment ids, `kids`, comment counts and each user's `submitted` are
  worked out from the tree. Comments are numbered after the highest story
  id, depth first.
- People who aren't listed under `users` still get a profile, with karma
  and an age that stay the same between runs.
- Lists: Top is the stories in file order, New is newest first, Best is by
  score, Ask and Show go by title, Jobs are the `job` items. The live
  columns get the 40 most recent items and their authors: first without the
  newest six, then everything three seconds later, so the "new updates"
  pills show up the way they do on a live connection.
- Search runs over every item, the way Algolia would answer the app.

`media/` is drawn by `docs/scripts/demo-media.py`. The website's
screenshots are captured from demo mode by `docs/scripts/capture-shots.py`.
