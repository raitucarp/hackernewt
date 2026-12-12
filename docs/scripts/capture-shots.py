"""Capture the website's screenshots from the app's demo mode.

    cargo build -p hackernewt
    python docs/scripts/capture-shots.py            # every shot
    python docs/scripts/capture-shots.py thread json  # just these

Each shot starts `hackernewt --demo docs/demo/fixture.json` with the flags
below, waits, does any hovers, clicks or scrolls, then captures the window's client area into
docs/public/shots/<name>.webp. The window is never brought forward and the
mouse never moves: clicks are posted to the window, so you can keep working.
The window is sent behind every other window as soon as it opens, so your
own clicks land on your windows and cannot change what is captured.

Windows only (PrintWindow and PostMessage). Needs Pillow. Only DiceBear
avatars come from the network; everything else is the fixture.
"""

import ctypes
import subprocess
import sys
import time
from ctypes import wintypes
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[2]
EXE = ROOT / "target" / "debug" / "hackernewt.exe"
FIXTURE = ROOT / "docs" / "demo" / "fixture.json"
OUT = ROOT / "docs" / "public" / "shots"
SIZE = (1584, 984)
WAIT = 7.0

# Client-area points used by the clicks below. They follow from the fixture
# and the window size, so they only change when the layout does.
STORY_AVATAR = (330, 153)
STORY_TITLE = (640, 171)
FEED_MIDDLE = (790, 600)
PEOPLE_KNOWN = (458, 166)
SORT_KARMA = (1031, 166)
LEFT_NAV = (140, 200)
WATCH_EYE = (550, 560)
VK_J = 0x4A  # the j key: next story
VK_R = 0x52  # the r key: reading mode
VK_N = 0x4E  # the n key: next page, or a thread's next new comment
VK_TAB = 0x09
COMPACT = 770  # the feed header's Compact pill
ANY_POINTS = (862, 79)  # the feed header's minimum points pill
ANY_AGE = (952, 79)  # the feed header's story age pill
SAVE_FEED = (1012, 79)  # the feed header's funnel: save as your feed
SPLIT = (1240, 78)  # the center header's split view button
BACK = (308, 78)  # the center header's back arrow
COMPACT_ROW = [(560, 124), (566, 186), (480, 306)]  # titles of the first, second and fourth compact rows
LEFT_ROW = (110, 170)  # New Stories in the left panel
VK_F11 = 0x7A  # focus mode
REMIND = (1125, 79)  # a thread's Remind me button
NEW_WINDOW = (1198, 79)  # a thread's Open in a new window button
VK_M = 0x4D  # the m key: the selected post's menu
VK_D = 0x44  # the d key: the next read-by date on Saved
FIRST_CARD = (500, 156)  # the first story in Top, for its right-click menu
FOLLOW_MUTE = [("hover", 560, 408), ("hover", 564, 408)]  # its Follow & mute ▸, under Recent
SNOOZE = (717, 548)  # Follow & mute ▸ Snooze ▸
MUTE_WEEK = (742, 515)  # Follow & mute ▸ Mute for a week ▸

# name -> (flags, steps); a step is (action, x, y[, amount]).
SHOTS = {
    "feed": (["--open", "feed:top"], []),
    "feed-sticky": (["--open", "feed:top"], [("wheel", *FEED_MIDDLE, -720)]),
    "thread": (["--open", "item:47100001"], []),
    "hovercard": (["--open", "item:47100001"], [("hover", *STORY_AVATAR)]),
    "menu": (["--open", "item:47100001"], [("right", *STORY_TITLE)]),
    "json": (["--open", "item:47100001", "--json", "47100001"], []),
    "thread-sticky": (["--open", "item:47100001"], [("wheel", *FEED_MIDDLE, -960)]),
    "profile": (["--open", "user:mirelle"], []),
    "profile-sticky": (["--open", "user:mirelle"], [("wheel", *FEED_MIDDLE, -600)]),
    "profiles": (["--open", "profiles"], []),
    "profiles-filtered": (["--open", "profiles"], [("click", *PEOPLE_KNOWN), ("click", *SORT_KARMA)]),
    "live": (["--open", "live"], []),
    "offline": (["--open", "saved", "--offline"], []),
    "offline-empty": (["--open", "item:47199999", "--offline"], []),
    "domain": (["--open", "domain:fernhollow.dev"], []),
    "search": (["--open", "feed:top", "--search", "rust"], []),
    "search-jump": (["--open", "feed:top", "--search", "https://news.ycombinator.com/item?id=47100184"], []),
    "search-offline": (["--open", "feed:top", "--offline", "--search", "local-first sync"], []),
    "search-keys": (["--open", "feed:top", "--search", "sync"], [("click", 800, 24), ("key", 0x28, 2)]),
    "search-more": (["--open", "feed:top", "--search", "the"], [("wheel", 800, 300, -6000), ("hover", 1570, 970)]),
    "search-author": (["--open", "feed:top", "--search", "by:brannoch"], [("hover", 1570, 970)]),
    "search-since": (["--open", "feed:top", "--search", "the"], [("click", 1110, 76), ("click", 632, 118), ("click", 1110, 76), ("hover", 1570, 970)]),
    "search-recent": (["--open", "feed:top"], [("click", 800, 24), ("key", 0x28, 2)]),
    "feed-hide-read": (["--open", "feed:ask"], [("click", 1076, 78), ("hover", 1570, 970)]),
    "save-key": (["--open", "feed:top"], [("click", 330, 78), ("key", 0x4A, 3), ("key", 0x53, 1)]),
    "shortcut-sheet": (["--open", "feed:top"], [("click", 330, 78), ("key", 0x70, 1)]),
    "saved-note": (["--open", "saved"], [("click", 447, 192)]),
    "saved-find": (["--open", "saved"], [("click", 950, 130), ("text", "html", 0), ("hover", 1570, 970)]),
    "search-threads": (["--open", "feed:top", "--search", "plain"], [("click", 728, 76)]),
    "search-kind": (["--open", "feed:top", "--search", "sync"], [("click", 916, 75), ("hover", 1570, 970)]),
    "palette": (["--open", "feed:top", "--palette", ""], []),
    "palette-search": (["--open", "feed:top", "--palette", "notes"], []),
    "saved": (["--open", "saved"], []),
    "inbox": (["--open", "inbox"], []),
    "following": (["--open", "following"], []),
    "rising": (["--open", "rising"], [("wheel", *LEFT_NAV, -150)]),
    "rising-keys": (["--open", "rising"], [("key", VK_J, 2)]),
    "following-new": (["--open", "feed:top"], [("wheel", *LEFT_NAV, -450)]),
    "watching": (["--open", "watching"], [("wheel", *LEFT_NAV, -330)]),
    "watch": (["--open", "item:47100001"], [("click", *WATCH_EYE), ("hover", *FEED_MIDDLE)]),
    "ask": (["--open", "feed:ask"], []),
    "show": (["--open", "feed:show"], []),
    "jobs": (["--open", "feed:jobs"], []),
    "light": (["--open", "feed:top", "--theme", "Ember Day"], []),
    **{f"settings-{tab}": (["--open", f"settings:{tab}"], []) for tab in ("appearance", "account", "avatars", "filters", "data", "browser", "shortcuts", "about")},
    "find": (["--open", "item:47100001", "--find", "merge"], []),
    "submit": (
        ["--open", "submit", "--as", "jun_ito"],
        [
            ("click", 660, 327),
            ("text", "https://kelp.tools", 0),
            ("click", 660, 450),
            ("text", "Kelp shows what changed between two versions of a spreadsheet, cell by cell. I built it after one too many budget reviews.", 0),
            ("click", 660, 255),
            ("text", "Kelp – a visual diff for spreadsheets", 0),
            ("click", 518, 181),
        ],
    ),
    "reader": (["--open", "item:47100002"], [("click", 800, 79), ("key", VK_R, 1), ("wheel", *FEED_MIDDLE, -240)]),
    "thread-collapse": (["--open", "item:47100001"], [("click", 330, 78), ("key", 0x43, 1), ("wheel", *FEED_MIDDLE, -900)]),
    "thread-next": (["--open", "feed:top"], [("click", 330, 78), ("key", VK_J, 1), ("key", 0x0D, 1), ("wheel", *FEED_MIDDLE, -3000), ("wheel", *FEED_MIDDLE, -3000)]),
    "feed-compact": (["--open", "feed:top"], [("click", COMPACT, 78), ("hover", 1570, 970)]),
    "palette-mark-read": (["--open", "feed:ask", "--palette", "mark"], []),
    "thread-poster": (["--open", "item:47100001"], [("wheel", *FEED_MIDDLE, -480), ("click", 587, 547), ("hover", 1570, 970)]),
    "hovercard-name": (["--open", "item:47100001"], [("hover", 382, 143)]),
    "history": (["--open", "history"], [("hover", 1570, 970)]),
    "feed-min-points": (["--open", "feed:top"], [("click", *ANY_POINTS)]),
    "feed-all-hidden": (["--open", "feed:ask"], [("click", *ANY_POINTS), ("click", ANY_POINTS[0] + 11, 235), ("hover", 1570, 970)]),
    "thread-newest": (["--open", "item:47100001"], [("wheel", *FEED_MIDDLE, -480), ("click", 889, 550), ("hover", 1570, 970)]),
    "settings-quiet": (["--open", "settings:account"], [("wheel", *FEED_MIDDLE, -1500), ("click", 1211, 701), ("wheel", *FEED_MIDDLE, -1500), ("hover", 1570, 970)]),
    "search-saved": (["--open", "feed:top", "--search", "rust"], [("click", 652, 75), ("key", 0x1B, 1), ("wheel", 140, 150, -3000), ("hover", 1570, 970)]),
    "profile-missing": (["--open", "user:nobody_here"], [("hover", 1570, 970)]),
    "following-replies": (["--open", "following"], [("hover", 1570, 970)]),
    "thread-keys": (["--open", "item:47100001"], [("click", 800, 79), ("key", VK_J, 2)]),
    "thread-new": (["--open", "item:47100013"], [("click", 800, 79), ("wheel", *FEED_MIDDLE, -240)]),
    "highlight": (["--open", "feed:show"], []),
    "menu-filters": (["--open", "feed:show"], [("right", 420, 433), ("hover", 460, 685), ("hover", 464, 685)]),
    "settings-rising": (["--open", "settings:data"], [("wheel", 880, 600, -400), ("click", 1210, 540), ("click", 1072, 600), ("wheel", *LEFT_NAV, -150)]),
    "split-view": (["--open", "feed:top"], [("click", COMPACT, 78), ("click", *SPLIT), ("click", *COMPACT_ROW[0]), ("hover", 1570, 970)]),
    # The tab strip appears with the second thread and moves the rows down by its height.
    # The demo adds a few comments to a thread a moment after you leave its tab, so the tabs show counts.
    "thread-tabs": (["--open", "feed:top"], [("click", COMPACT, 78), ("click", *COMPACT_ROW[0]), ("click", *BACK), ("click", *COMPACT_ROW[1]), ("click", *BACK), ("click", COMPACT_ROW[2][0], COMPACT_ROW[2][1] + 41), ("hover", 1570, 970), ("hover", 1572, 970), ("hover", 1574, 970), ("hover", 1576, 970)]),
    "resume": (["--open", "item:47100001"], [("hover", 1570, 970)]),
    "settings-reading": (["--open", "settings:appearance"], [("wheel", 880, 600, -2400), ("hover", 1570, 970)]),
    "left-menu": (["--open", "feed:top"], [("hover", *LEFT_ROW), ("right", *LEFT_ROW)]),
    "left-drag": (["--open", "feed:top"], [("hover", *LEFT_ROW), ("press", *LEFT_ROW), ("drag", LEFT_ROW[0], 290)]),
    "settings-left-panel": (["--open", "feed:top"], [("hover", *LEFT_ROW), ("right", *LEFT_ROW), ("hover", 150, 241), ("click", 150, 241), ("click", 240, 72), ("wheel", 880, 600, -2400), ("hover", 1570, 970)]),
    "discussed": (["--open", "item:47100001"], [("wheel", 780, 600, -360), ("hover", 1570, 970)]),
    "past": (["--open", "past:"], [("hover", 1570, 970)]),
    "past-calendar": (["--open", "past:"], [("click", 510, 206)]),
    "hiring": (["--open", "hiring:"], [("hover", 1570, 970)]),
    "hiring-filter": (["--open", "hiring:"], [("click", 480, 206), ("text", "rust", 0), ("click", 704, 206), ("hover", 1570, 970)]),
    "muted-comment": (["--open", "item:47100016"], [("wheel", 780, 600, -500), ("hover", 1570, 970)]),
    # oskarv's name on the first reply; the demo's note on oskarv shows on the card.
    "person-note": (["--open", "item:47100018"], [("wheel", 780, 600, -300), ("hover", 368, 836)]),
    "focus-ring": (["--open", "feed:top"], [("hover", 1570, 970), ("key", VK_TAB, 5)]),
    "settings-tray": (["--open", "settings:account"], [("wheel", 880, 600, -4000), ("hover", 1570, 970)]),
    "settings-hotkey": (["--open", "settings:shortcuts"], [("hover", 1570, 970)]),
    "read-later": (["--open", "saved:read-later"], [("hover", 1570, 970)]),
    "digest": (["--open", "digest"], [("hover", 1570, 970)]),
    "custom-feed": (["--open", "feed:feed-1"], [("hover", 1570, 970)]),
    "custom-feed-save": (["--open", "feed:top"], [("click", *SAVE_FEED)]),
    "history-search": (["--open", "history"], [("click", 1130, 158), ("text", "checkpoint", 0), ("hover", 1570, 970)]),
    # The outline strip and Best of thread sit on the line over the replies, under the Related discussions card.
    "thread-outline": (["--open", "item:47100001"], [("wheel", *FEED_MIDDLE, -480), ("hover", 441, 573), ("hover", 443, 573)]),
    "thread-best": (["--open", "item:47100001"], [("wheel", *FEED_MIDDLE, -480), ("click", 730, 547), ("hover", 1570, 970)]),
    # brannoch's first reply carries the demo's edit; its Edited chip opens what changed.
    "edited": (["--open", "item:47100001"], [("wheel", *FEED_MIDDLE, -480), ("click", 540, 648)]),
    "settings-digest": (["--open", "settings:account"], [("wheel", 880, 600, -1500), ("click", 1210, 359), ("hover", 1570, 970)]),
    "settings-accounts": (["--open", "settings:account", "--as", "jun_ito"], [("hover", 1570, 970)]),
    "palette-draft": (["--open", "feed:top", "--palette", "draft"], []),
    "focus-mode": (["--open", "item:47100001"], [("key", VK_F11, 1), ("hover", 1570, 970)]),
    "related": (["--open", "item:47100001"], [("wheel", *FEED_MIDDLE, -560), ("hover", 1570, 970)]),
    "poll": (["--open", "item:47100019"], [("hover", 1570, 970)]),
    "remind": (["--open", "item:47100001"], [("click", *REMIND)]),
    "word-alerts": (["--open", "settings:filters"], [("wheel", 880, 600, -1200), ("hover", 1570, 970)]),
    "hide-read": (["--open", "item:47100013"], [("click", 800, 79), ("wheel", *FEED_MIDDLE, -240), ("click", 830, 218), ("hover", 1570, 970)]),
    # The fixture's draft on Pebble uses *italics* and code, so the preview shows.
    "reply-preview": (["--open", "item:47100005", "--as", "jun_ito"], [("wheel", *FEED_MIDDLE, -300), ("hover", 1570, 970)]),
    "settings-offline": (["--open", "settings:data"], [("wheel", 880, 600, -500), ("hover", 1570, 970)]),
    "highlights": (["--open", "highlights"], [("hover", 1570, 970)]),
    # brannoch's comment, its menu's "Highlight a passage…", its first two sentences and a note.
    "highlight-picker": (["--open", "item:47100109"], [("right", 700, 300), ("hover", 740, 451), ("hover", 744, 451), ("click", 880, 483), ("click", 640, 182), ("click", 700, 214), ("click", 790, 290), ("text", "Why plain files beat a sync service", 0), ("hover", 1570, 970)]),
    "comment-media": (["--open", "item:47100019"], [("wheel", *FEED_MIDDLE, -900), ("hover", 1570, 970)]),
    "settings-your-shortcuts": (["--open", "settings:shortcuts"], [("wheel", 880, 600, -110), ("hover", 1570, 970)]),
    # "Open the link in your browser", Change…, then K: the dialog says Previous has it.
    "shortcut-change": (["--open", "settings:shortcuts"], [("wheel", 880, 600, -240), ("click", 1185, 663), ("key", 0x4B, 1), ("hover", 1570, 970)]),
    # A ("window",) step captures the window the steps opened instead of the main one.
    "thread-window": (["--open", "item:47100001"], [("click", *NEW_WINDOW), ("window", 0, 0)]),
    # Batch 4: saved tags and select, article search, highlights folder, go-to keys, muted conversations,
    # lit words, reading time, weekly report, heated badge, front-page history, pins, listening,
    # timed theme and hover previews.
    "saved-tags": (["--open", "saved"], [("click", 336, 176), ("hover", 1570, 970)]),
    "saved-select": (["--open", "saved"], [("click", 986, 130), ("click", 460, 330), ("click", 840, 330), ("hover", 1570, 970)]),
    "search-articles": (["--open", "feed:top", "--search", "modification time"], []),
    "highlights-folder": (["--open", "highlights"], [("click", 1208, 156)]),
    "keys-goto": (["--open", "feed:top"], [("click", 330, 78), ("key", 0x70, 1)]),
    "thread-muted": (["--open", "item:47100001"], [("wheel", *FEED_MIDDLE, -480), ("right", 760, 640), ("hover", 822, 842), ("hover", 826, 842), ("hover", 1000, 867), ("click", 1000, 867), ("hover", 1570, 970)]),
    "comments-lit": (["--open", "item:47100001"], [("wheel", *FEED_MIDDLE, -700), ("hover", 1570, 970)]),
    "reading-time": (["--open", "item:47100002"], []),
    "history-week": (["--open", "history"], [("click", 1185, 241), ("hover", 1570, 970)]),
    "thread-heated": (["--open", "item:47100004"], [("hover", 1570, 970)]),
    "front-page": (["--open", "item:47100004"], [("wheel", *FEED_MIDDLE, -200), ("hover", 1570, 970)]),
    "left-pinned": (["--open", "feed:top"], [("right", 440, 156), ("hover", 480, 358), ("hover", 484, 358), ("click", 640, 515), ("hover", 1570, 970)]),
    "later-listen": (["--open", "saved:read-later"], [("click", 1185, 179), ("hover", 1570, 970)]),
    "settings-theme-auto": (["--open", "settings:appearance"], [("click", 1187, 260), ("hover", 1570, 970)]),
    # Batch 5: Read later order, threads at a glance, links, back-and-forths, compare, your reading
    # from a site, code copy, story age, Surprise me, mute preview, font pairings, tabs and the menu.
    "saved-order": (["--open", "saved:read-later"], [("hover", 564, 311), ("hover", 566, 311)]),
    "thread-glance": (["--open", "item:47100001"], [("wheel", *FEED_MIDDLE, -480), ("click", 442, 589), ("hover", 1570, 970)]),
    "thread-links": (["--open", "item:47100001"], [("wheel", *FEED_MIDDLE, -480), ("click", 442, 589), ("click", 1042, 742), ("hover", 1570, 970)]),
    "back-and-forth": (["--open", "item:47100001"], [("wheel", *FEED_MIDDLE, -480), ("right", 500, 880), ("hover", 544, 903), ("hover", 548, 903), ("click", 720, 903), ("hover", 1570, 970)]),
    "thread-compare": (["--open", "item:47100001"], [("wheel", *FEED_MIDDLE, -150), ("click", 1200, 706), ("hover", 1570, 970)]),
    "domain-yours": (["--open", "domain:driftwoodnotes.app"], [("hover", 1570, 970)]),
    "code-copy": (["--open", "item:47100006"], [("wheel", *FEED_MIDDLE, -600), ("hover", 1570, 970)]),
    "feed-age": (["--open", "feed:top"], [("click", *ANY_AGE)]),
    "surprise": (["--open", "feed:top"], [("hover", 166, 72), ("hover", 167, 72)]),
    "mute-preview": (["--open", "settings:filters"], [("click", 940, 326), ("text", "sqlite", 0), ("hover", 1570, 970)]),
    "font-pairs": (["--open", "settings:appearance"], [("hover", 900, 600), ("wheel", 900, 600, -1200), ("click", 832, 358), ("hover", 1570, 970)]),
    "tab-reopen": (["--open", "feed:top"], [("click", COMPACT, 78), ("click", *COMPACT_ROW[0]), ("click", *BACK), ("click", *COMPACT_ROW[1]), ("click", *BACK), ("click", COMPACT_ROW[2][0], COMPACT_ROW[2][1] + 41), ("click", 944, 124), ("hover", 1570, 970), ("hover", 1572, 970), ("hover", 1574, 970), ("hover", 1576, 970)]),
    "item-menu": (["--open", "feed:top"], [("right", 500, 156), ("hover", 540, 358), ("hover", 545, 358), ("hover", 680, 383), ("hover", 684, 383)]),
    "feed-compact-peek": (["--open", "feed:top"], [("click", COMPACT, 78), ("hover", *COMPACT_ROW[1]), ("hover", COMPACT_ROW[1][0] + 2, COMPACT_ROW[1][1])]),
    # Batch 6: the keyboard menu, Recent, snooze, mute for a week, only-new feeds, pinned tabs,
    # thread map, Read later tools, saving as PDF, copy formats, the daily goal and the accent.
    "key-menu": (["--open", "feed:top"], [("click", 600, 79), ("key", VK_J, 1), ("key", VK_M, 1)]),
    "menu-snooze": (["--open", "feed:top"], [("right", *FIRST_CARD), *FOLLOW_MUTE, ("hover", *SNOOZE), ("hover", SNOOZE[0] + 4, SNOOZE[1])]),
    "menu-mute-week": (["--open", "feed:top"], [("right", *FIRST_CARD), *FOLLOW_MUTE, ("hover", *MUTE_WEEK), ("hover", MUTE_WEEK[0] + 4, MUTE_WEEK[1])]),
    "filters-until": (
        ["--open", "feed:top"],
        [
            *[("right", *FIRST_CARD), *FOLLOW_MUTE, ("hover", *MUTE_WEEK), ("hover", MUTE_WEEK[0] + 4, MUTE_WEEK[1]), ("hover", 933, 517), ("click", 933, 517)],
            # The next story is watched already, so its Recent is one entry shorter: every row 25 px up.
            *[("right", *FIRST_CARD), ("hover", 560, 383), ("hover", 564, 383), ("hover", 717, 523), ("hover", 721, 523), ("hover", 905, 549), ("click", 905, 549)],
            ("click", 1382, 25),
            ("click", 373, 283),
            ("hover", 1570, 970),
        ],
    ),
    "feed-seen": (["--open", "settings:data"], [("click", 1210, 937), ("click", 108, 117), ("hover", 1570, 970), ("click", 108, 228), ("hover", 1570, 970)]),
    "thread-map": (["--open", "item:47100013"], [("hover", 1267, 700), ("hover", 1268, 700)]),
    "later-tidy": (["--open", "saved:read-later"], [("click", 1220, 225), ("hover", 1250, 253), ("hover", 1252, 253)]),
    "save-thread": (["--open", "feed:top"], [("click", 600, 79), ("key", VK_J, 1), ("key", VK_M, 1), ("hover", 423, 344), ("hover", 425, 345), ("hover", 567, 476), ("hover", 569, 476)]),
    "copy-menu": (["--open", "feed:top"], [("click", 600, 79), ("key", VK_J, 1), ("key", VK_M, 1), ("hover", 423, 318), ("hover", 425, 319)]),
    "copy-formats": (["--open", "settings:browser"], [("wheel", 880, 600, -1500), ("hover", 1570, 970)]),
    "history-goal": (["--open", "history"], [("click", 1194, 301)]),
    "accent": (["--open", "settings:appearance"], [("click", 647, 352), ("hover", 1570, 970)]),
    # Batch 7: catch up, your part on the map, the parent preview, read-by dates, the time you have,
    # folded one-line replies, books, the copy keys, Recent's switch, Latest, retitled stories.
    "catch-up": (["--open", "watching"], [("click", 1209, 157), ("hover", 1570, 970)]),
    "thread-map-yours": (["--open", "item:47100001", "--as", "jun_ito"], [("hover", 1267, 200), ("hover", 1268, 200)]),
    "reply-parent": (["--open", "feed:top"], [("hover", 1365, 482), ("hover", 1366, 482)]),
    "read-by": (["--open", "saved:read-later"], [("right", 400, 450), ("hover", 436, 626), ("hover", 438, 626), ("hover", 620, 652), ("hover", 624, 652)]),
    "later-spare": (["--open", "saved:read-later"], [("click", 1027, 224), ("hover", 1060, 258), ("hover", 1062, 258)]),
    "fold-short": (
        ["--open", "item:47090040"],
        [("click", 1382, 24), ("click", 362, 322), ("click", 1211, 937), ("click", *BACK), ("wheel", 790, 600, -480), ("hover", 1570, 970)],
    ),
    "saved-book": (["--open", "saved"], [("hover", 1206, 130), ("hover", 1207, 130)]),
    "copy-keys": (["--open", "settings:shortcuts"], [("wheel", 880, 600, -2400), ("hover", 1570, 970)]),
    "menu-recent-off": (["--open", "settings:data"], [("wheel", 880, 600, -2500), ("hover", 1570, 970)]),
    "thread-latest-menu": (["--open", "item:47100001"], [("wheel", 790, 600, -700), ("click", 1212, 184), ("hover", 1240, 240), ("hover", 1242, 240)]),
    "thread-latest": (["--open", "item:47100001"], [("wheel", 790, 600, -700), ("click", 1212, 184), ("click", 1240, 240), ("hover", 1570, 970)]),
    "retitled": (["--open", "item:47100006"], [("hover", 1213, 170), ("hover", 1214, 170)]),
    # Batch 8: Read later stats, retitled stories, read-by reminders, you were here, this thread in
    # Live activity, fold words, since Catch up, Revisit, the week's preview, EPUB, typical reading
    # time, snoozing a person, pinned threads in the palette.
    "history-later-stats": (["--open", "history"], [("hover", 800, 30), ("hover", 801, 30)]),
    "history-week-preview": (["--open", "history"], [("click", 1185, 241), ("click", 1093, 248), ("hover", 800, 30)]),
    "settings-retitled": (["--open", "settings:data"], [("wheel", 880, 600, -3000), ("hover", 1570, 970)]),
    "notify-read-by": (["--open", "settings:account"], [("wheel", 880, 600, -1500), ("hover", 1570, 970)]),
    "settings-fold-words": (["--open", "settings:filters"], [("wheel", 880, 600, -1400), ("hover", 1570, 970)]),
    "thread-fold-word": (["--open", "item:47100008"], [("wheel", 790, 600, -500), ("hover", 800, 30)]),
    "thread-were-here": (["--open", "item:47100013"], [("wheel", 790, 600, -500), ("click", 720, 166), ("hover", 800, 30)]),
    "live-thread": (["--open", "item:47100013"], [("wheel", 790, 600, -500), ("hover", 1523, 180), ("hover", 1524, 180)]),
    "watching-since": (["--open", "watching"], [("hover", 1570, 970)]),
    "highlights-revisit": (["--open", "highlights"], [("hover", 1570, 970)]),
    "saved-epub": (["--open", "saved"], [("hover", 1208, 128), ("hover", 1209, 128)]),
    "domain-typical": (["--open", "domain:fernhollow.dev"], [("hover", 340, 360), ("hover", 341, 360)]),
    "typical-tag": (["--open", "item:47100016"], [("hover", 630, 143), ("hover", 631, 143)]),
    "menu-snooze-person": (["--open", "feed:top"], [("right", 500, 156), ("hover", 560, 408), ("hover", 564, 408), ("hover", 740, 541), ("hover", 744, 541)]),
    # Batch 9: your year, the reads from a site, the morning Catch up, saved search and Revisit
    # notifications, a thread as an e-book, highlight tags, folding in one thread, what changed,
    # activity sparklines, muted for a while, Read later from the keyboard and the clipboard.
    "history-year": (["--open", "history"], [("wheel", 790, 600, -120), ("hover", 1570, 970)]),
    "domain-reads": (["--open", "domain:lowtide.io"], [("click", 1184, 380), ("hover", 1570, 970)]),
    "settings-catch-up": (["--open", "settings:account"], [("wheel", 880, 600, -300), ("hover", 1570, 970)]),
    "settings-revisit-digest": (["--open", "settings:account"], [("wheel", 880, 600, -600), ("hover", 1570, 970)]),
    "highlights-tags": (["--open", "highlights"], [("click", 382, 430), ("hover", 1570, 970)]),
    "thread-fold-here": (["--open", "item:47100014"], [("wheel", 790, 600, -500), ("hover", 1570, 970)]),
    "thread-what-changed": (["--open", "item:47100013"], [("wheel", 790, 600, -500), ("hover", 1570, 970)]),
    "filters-for-a-while": (["--open", "settings:filters"], [("hover", 1570, 970)]),
    "read-later-keys": (["--open", "saved:read-later"], [("click", 600, 40), ("key", VK_J, 2), ("key", VK_D, 2)]),
    "palette-later-paste": (["--open", "feed:top", "--palette", "clipboard"], []),
    "shortcuts-later": (["--open", "settings:shortcuts"], [("wheel", 880, 600, -3000), ("hover", 1570, 970)]),
    # Batch 10: one day of History, the streak nudge, What changed links, a bell per saved search,
    # the usual posting hour, the morning e-book, snoozing and highlighting from the keyboard,
    # fold-word suggestions, muting a site for a while, History import, tags in the palette.
    "history-day": (["--open", "history"], [("wheel", 790, 600, -60), ("click", 1067, 508), ("hover", 800, 30)]),
    "settings-streak-nudge": (["--open", "settings:account"], [("wheel", 880, 600, -400), ("hover", 1570, 970)]),
    "left-search-bells": (["--open", "feed:top"], [("wheel", 140, 150, -3000), ("hover", 140, 300)]),
    "settings-morning-book": (["--open", "settings:data"], [("wheel", 880, 600, -500), ("hover", 1570, 970)]),
    "settings-fold-suggestions": (["--open", "settings:filters"], [("wheel", 880, 600, -1400), ("hover", 1570, 970)]),
    "domain-mute": (["--open", "domain:fernhollow.dev"], [("click", 1192, 151), ("hover", 1200, 196)]),
    "palette-tags": (["--open", "feed:top", "--palette", "rust"], []),
    "thread-every": (["--open", "item:47100001"], [("wheel", 790, 600, -700), ("click", 1105, 184), ("hover", 800, 30), ("hover", 801, 30)]),
    "thread-quiet": (["--open", "item:47100001"], [("wheel", 790, 600, -700), ("click", 340, 222), ("hover", 380, 262), ("hover", 381, 262)]),
    "history-day-note": (["--open", "history"], [("wheel", 790, 600, -60), ("click", 1067, 494), ("hover", 800, 30)]),
    "history-site": (["--open", "history"], [("wheel", 790, 600, -60), ("click", 968, 268), ("hover", 800, 30)]),
    "settings-site-offers": (["--open", "settings:filters"], [("wheel", 880, 600, -280), ("hover", 800, 30)]),
    "saved-tag-picker": (["--open", "saved"], [("key", 0x4A, 1), ("key", 0x54, 1), ("text", "ru", 0)]),
    "history-year-image-menu": (["--open", "history"], [("wheel", 790, 600, -60), ("click", 1185, 406), ("hover", 1200, 478), ("hover", 1202, 478)]),
    "palette-recent-tags": (["--open", "feed:top", "--palette", ""], []),
}
# The palette with a pinned thread: pin the first story as left-pinned does, then open the palette.
SHOTS["palette-pinned"] = (["--open", "feed:top"], [*SHOTS["left-pinned"][1][:-1], ("click", 1342, 25), ("hover", 1570, 970)])
# A pinned tab: the tab strip of thread-tabs, then the first tab's menu ▸ Pin tab.
SHOTS["tab-pinned"] = (SHOTS["thread-tabs"][0], [*SHOTS["thread-tabs"][1][:-4], ("right", 400, 124), ("hover", 440, 138), ("click", 440, 138), ("hover", 1570, 970)])

user32 = ctypes.windll.user32
gdi32 = ctypes.windll.gdi32
user32.SetProcessDPIAware()
# 64-bit handles and message parameters must not be squeezed into C ints.
HANDLE = ctypes.c_void_p
user32.SetWindowPos.argtypes = [wintypes.HWND, wintypes.HWND, ctypes.c_int, ctypes.c_int, ctypes.c_int, ctypes.c_int, wintypes.UINT]
user32.PostMessageW.argtypes = [wintypes.HWND, wintypes.UINT, wintypes.WPARAM, wintypes.LPARAM]
user32.GetDC.restype = HANDLE
user32.ReleaseDC.argtypes = [wintypes.HWND, HANDLE]
user32.PrintWindow.argtypes = [wintypes.HWND, HANDLE, wintypes.UINT]
gdi32.CreateCompatibleDC.argtypes = [HANDLE]
gdi32.CreateCompatibleDC.restype = HANDLE
gdi32.CreateCompatibleBitmap.argtypes = [HANDLE, ctypes.c_int, ctypes.c_int]
gdi32.CreateCompatibleBitmap.restype = HANDLE
gdi32.SelectObject.argtypes = [HANDLE, HANDLE]
gdi32.SelectObject.restype = HANDLE
gdi32.GetDIBits.argtypes = [HANDLE, HANDLE, wintypes.UINT, wintypes.UINT, ctypes.c_void_p, ctypes.c_void_p, wintypes.UINT]
gdi32.DeleteObject.argtypes = [HANDLE]
gdi32.DeleteDC.argtypes = [HANDLE]
HWND_BOTTOM, SWP_NOSIZE, SWP_NOMOVE, SWP_NOACTIVATE = 1, 0x1, 0x2, 0x10
WM_MOUSEMOVE, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_RBUTTONDOWN, WM_RBUTTONUP, WM_MOUSEWHEEL = 0x200, 0x201, 0x202, 0x204, 0x205, 0x20A
WM_KEYDOWN, WM_KEYUP, WM_CHAR = 0x100, 0x101, 0x102


def lparam(x, y):
    return (y & 0xFFFF) << 16 | (x & 0xFFFF)


def window_of(pid, timeout=20.0):
    """The visible top-level window of process `pid`."""
    found = []
    proc = ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)

    def each(hwnd, _):
        owner = wintypes.DWORD()
        user32.GetWindowThreadProcessId(hwnd, ctypes.byref(owner))
        if owner.value == pid and user32.IsWindowVisible(hwnd):
            found.append(hwnd)
        return True

    end = time.time() + timeout
    while time.time() < end:
        user32.EnumWindows(proc(each), 0)
        if found:
            return found[0]
        time.sleep(0.2)
    raise RuntimeError("the app opened no window")


def other_window(pid, main):
    """A visible top-level window of process `pid` other than `main`, or `main`."""
    found = []
    proc = ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)

    def each(hwnd, _):
        owner = wintypes.DWORD()
        user32.GetWindowThreadProcessId(hwnd, ctypes.byref(owner))
        if owner.value == pid and user32.IsWindowVisible(hwnd) and hwnd != main:
            found.append(hwnd)
        return True

    user32.EnumWindows(proc(each), 0)
    return found[0] if found else main


def hide(hwnd):
    """Send the window to the back, under the windows you are using."""
    user32.SetWindowPos(hwnd, HWND_BOTTOM, 0, 0, 0, 0, SWP_NOSIZE | SWP_NOMOVE | SWP_NOACTIVATE)


def capture(hwnd):
    """The client area, drawn by the window itself (works when covered)."""
    win, client = wintypes.RECT(), wintypes.RECT()
    user32.GetWindowRect(hwnd, ctypes.byref(win))
    user32.GetClientRect(hwnd, ctypes.byref(client))
    origin = wintypes.POINT(0, 0)
    user32.ClientToScreen(hwnd, ctypes.byref(origin))
    w, h = win.right - win.left, win.bottom - win.top
    screen = user32.GetDC(0)
    dc = gdi32.CreateCompatibleDC(screen)
    bitmap = gdi32.CreateCompatibleBitmap(screen, w, h)
    gdi32.SelectObject(dc, bitmap)
    user32.PrintWindow(hwnd, dc, 2)
    header = (ctypes.c_uint32 * 10)(40, w, (-h) & 0xFFFFFFFF, 1 | 32 << 16, 0, 0, 0, 0, 0, 0)
    pixels = ctypes.create_string_buffer(w * h * 4)
    gdi32.GetDIBits(dc, bitmap, 0, h, pixels, header, 0)
    gdi32.DeleteObject(bitmap)
    gdi32.DeleteDC(dc)
    user32.ReleaseDC(0, screen)
    image = Image.frombuffer("RGB", (w, h), pixels, "raw", "BGRX", 0, 1)
    left, top = origin.x - win.left, origin.y - win.top
    return image.crop((left, top, left + client.right, top + client.bottom))


def step(hwnd, action, x, y, amount=0):
    post = user32.PostMessageW
    if action == "text":
        # x is the text to type into whatever has focus.
        for ch in x:
            post(hwnd, WM_CHAR, ord(ch), 1)
            time.sleep(0.03)
        time.sleep(0.8)
        return
    if action == "key":
        # x is a virtual-key code, y how many presses.
        for _ in range(y):
            post(hwnd, WM_KEYDOWN, x, 1)
            post(hwnd, WM_KEYUP, x, 0xC0000001)
            time.sleep(0.4)
        time.sleep(1.0)
        return
    if action in ("press", "drag", "release"):
        # Dragging: press the left button, move with it held, let go.
        held = 1  # MK_LBUTTON
        if action == "press":
            post(hwnd, WM_MOUSEMOVE, 0, lparam(x, y))
            time.sleep(0.1)
            post(hwnd, WM_LBUTTONDOWN, held, lparam(x, y))
        elif action == "drag":
            for i in range(1, 11):
                post(hwnd, WM_MOUSEMOVE, held, lparam(x, y + (i - 10) * 2))
                time.sleep(0.05)
        else:
            post(hwnd, WM_LBUTTONUP, 0, lparam(x, y))
        time.sleep(0.8)
        return
    post(hwnd, WM_MOUSEMOVE, 0, lparam(x, y))
    time.sleep(0.1)
    if action == "hover":
        # Hover cards wait for the pointer to rest; keep it there.
        for i in range(30):
            post(hwnd, WM_MOUSEMOVE, 0, lparam(x + i % 2, y))
            time.sleep(0.1)
    elif action == "click":
        post(hwnd, WM_LBUTTONDOWN, 1, lparam(x, y))
        post(hwnd, WM_LBUTTONUP, 0, lparam(x, y))
    elif action == "right":
        post(hwnd, WM_RBUTTONDOWN, 2, lparam(x, y))
        post(hwnd, WM_RBUTTONUP, 0, lparam(x, y))
    elif action == "wheel":
        point = wintypes.POINT(x, y)
        user32.ClientToScreen(hwnd, ctypes.byref(point))
        post(hwnd, WM_MOUSEWHEEL, (amount & 0xFFFF) << 16, lparam(point.x, point.y))
    time.sleep(1.5)


def shoot(name, flags, steps, tries=3):
    """Capture one shot; a window that opened at the wrong size is retried."""
    for _ in range(tries):
        image = attempt(flags, steps)
        if not image.convert("L").getbbox():
            print(f"{name}: the capture came back black, trying again")
            continue
        if image.size == SIZE or any(s[0] == "window" for s in steps):
            image.save(OUT / f"{name}.webp", "WEBP", quality=86, method=6)
            print(f"{name}: {image.width}x{image.height}")
            return
        print(f"{name}: window was {image.width}x{image.height}, trying again")
    sys.exit(f"{name}: the window never opened at {SIZE[0]}x{SIZE[1]}")


def attempt(flags, steps):
    args = [str(EXE), "--demo", str(FIXTURE), "--size", f"{SIZE[0]}x{SIZE[1]}", *flags]
    app = subprocess.Popen(args, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    try:
        hwnd = window_of(app.pid)
        hide(hwnd)
        time.sleep(WAIT)
        for s in steps:
            if s[0] != "window":
                step(hwnd, *s)
        if not steps:
            # Park the pointer outside the window so nothing looks hovered.
            user32.PostMessageW(hwnd, WM_MOUSEMOVE, 0, lparam(SIZE[0] - 2, SIZE[1] - 2))
            time.sleep(0.3)
        if any(s[0] == "window" for s in steps):
            time.sleep(WAIT / 2)
            hwnd = other_window(app.pid, hwnd)
        image = capture(hwnd)
    finally:
        app.terminate()
        app.wait()
    return image


def main():
    if not EXE.exists():
        sys.exit(f"build the app first: cargo build -p hackernewt ({EXE} is missing)")
    wanted = sys.argv[1:] or list(SHOTS)
    unknown = [n for n in wanted if n not in SHOTS]
    if unknown:
        sys.exit(f"unknown shots: {', '.join(unknown)}; known: {', '.join(SHOTS)}")
    OUT.mkdir(parents=True, exist_ok=True)
    for name in wanted:
        shoot(name, *SHOTS[name])


if __name__ == "__main__":
    main()
