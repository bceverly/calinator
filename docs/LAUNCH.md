# Launch copy

Texts for each place, in Steve's voice. One line per paragraph. Order and rules: `~/Projects/Stevinator/docs/LAUNCH_PLAYBOOK.md`.

- Blog post: https://stevinator.com/blog/programming/calinator-a-calendar-for-the-terminal
- App page: https://stevinator.com/apps/calinator
- Repo: https://github.com/smanookian/calinator (created 2026-11-02)
- Media: `docs/demo/calinator-demo.gif` (1.5 MB), `docs/demo/calinator-demo.mp4` (0.7 MB)

## Status

| Place | Status |
|---|---|
| Blog post | ✓ posted 2026-12-04 |
| Newsletter (Kit) | ✓ sent 2026-12-04 |
| r/omarchy | ✓ posted 2026-12-04: https://www.reddit.com/r/omarchy/comments/1yciq8o/ |
| r/unixporn | ✓ posted 2026-12-04 (Material): https://www.reddit.com/r/unixporn/comments/1ycivcc/ |
| r/CLI, r/tui | ✓ posted 2026-12-04: https://www.reddit.com/r/CLI/comments/1ycj20b/ · crosspost https://www.reddit.com/r/tui/comments/1ycj2f9/ (AI assisted) |
| r/rust weekly thread | ✓ commented 2026-12-04 (week 49): https://www.reddit.com/r/rust/comments/1y90xaz/comment/19tlud2w7p6oy/ |
| Hacker News (Show HN) | ✗ [dead] right after posting (2026-12-04): https://news.ycombinator.com/item?id=50758157; account limited since the flagged Musinator post. Emailed hn@ycombinator.com 2026-12-04 asking for a review |
| X | ✓ posted 2026-12-04 (5-post thread with video): https://x.com/StepanManookian/status/2128930444821598571 |
| Bluesky | ✓ posted 2026-12-04 (4-post thread with video): https://bsky.app/profile/stevinator.com |
| Omarchy Discord | ✓ posted 2026-12-04 in #omarchy-apps |
| dev.to, Medium, Substack | dev.to ✓ https://dev.to/smanookian/calinator-your-calendar-in-the-terminal-synced-pih · Medium ✓ https://medium.com/@smanookian/calinator-your-calendar-in-the-terminal-synced-stevinator-fc291fb81a51 · Substack ✓ https://smanookian.substack.com/p/calinator-my-calendar-moved-into |
| LinkedIn | planned Fri 2026-12-11 (reminder in Todonator): story about the first week |
| r/commandline | planned Mon 2026-12-07 (reminder in Todonator); written by Steve |

## r/omarchy

Submit: https://old.reddit.com/r/omarchy/submit (rules read 2026-12-04: self-promotion fine for a tool made for Omarchy, flair **I Made a Thing**, one post per project).

Image post: attach `docs/demo/calinator-demo.gif`, then paste the text as normal text (not the code-block button). Flair: **I Made a Thing**.

**Title:**
```
I built a terminal calendar for Omarchy: Google, iCloud and CalDAV sync, and it follows your theme
```

**Text:**
```
My calendar was the one thing I still opened in a browser tab. So I built Calinator, a calendar for the terminal that syncs both ways with Google Calendar, iCloud and any CalDAV server.

- "Match Omarchy" theme: switch your Omarchy theme and Calinator follows right away
- Quick add in plain words: press a and type "lunch with Sarah tomorrow 1pm"
- Day, week, month and agenda views; repeating events ask "this one, this and following, or all"
- Reminders as desktop notifications, also with the app closed
- Invites: answer yes, maybe or no; it asks before it emails your guests
- Next event in the Omarchy bar with a countdown (a small Waybar module, in the README)
- Works offline and never loses an edit; passwords go in your keyring

One line to install, no sudo:
curl -fsSL https://raw.githubusercontent.com/smanookian/calinator/main/install.sh | sh

Then press @ and add your account. Updates come inside the app with U.

Page with screenshots: https://stevinator.com/apps/calinator
How I built it: https://stevinator.com/blog/programming/calinator-a-calendar-for-the-terminal

Free, MIT. Most of the code was written with an AI coding assistant; I designed it, reviewed it and tested it on my machine with my own calendars.

If something doesn't sync or looks off on your machine, tell me. I would rather hear about it than not.

I hope to see you next time. Steve out. Tschau!
```

## r/unixporn

Submit: https://old.reddit.com/r/unixporn/submit as a **new** post (not a crosspost). Rules read 2026-12-04: Material needs the `[OC]` tag, must do something original (rule 4), and needs a **details comment**. **No Omarchy anywhere:** many users there dislike it. Name Hyprland and the terminal instead.

Image post: attach `docs/demo/calinator-demo.gif`. Flair: **Material** (under "View all flairs"). Body empty.

**Title:**
```
[OC] Calinator – a terminal calendar with two-way Google, iCloud and CalDAV sync
```

**Details comment** (post it right after submitting):
```
Details:

- App: Calinator, a calendar TUI I wrote in Rust (ratatui)
- WM: Hyprland · Terminal: Ghostty · Font: JetBrains Mono · Theme in the GIF: Retro Stripes
- Themes: 20+ built in, previewed live with T, every one passes a contrast check

What it does that calcurse and khal don't:
- Two-way sync built in: Google is one sign-in in the browser (no own API keys), plus iCloud and any CalDAV server
- Works offline; edits wait and sync later, and a clash keeps both versions for you to pick
- Repeating events: change this one, this and following, or all
- Quick add in plain words ("gym every mon and wed 7am for 45m")
- Invites with yes / maybe / no, and it asks before emailing guests
- Reminders as desktop notifications, also with the app closed

Source (MIT): https://github.com/smanookian/calinator

Most of the code was written with an AI coding assistant; I designed it, reviewed it and tested it with my own calendars.
```

## r/CLI, then r/tui

r/CLI rules read 2026-12-04: be kind, stay on topic (CLI), no spam, no NSFW. No flairs. r/tui: flair **AI assisted** required; max one post per week per project; crosspost from r/CLI is fine.

Submit: https://old.reddit.com/r/CLI/submit. Image post with `docs/demo/calinator-demo.gif`, text below.

**Title:**
```
Calinator: a terminal calendar in Rust with two-way Google, iCloud and CalDAV sync, plus a JSON command line
```

**Text:**
```
I wanted my calendar in the terminal without a browser tab, and in sync with my phone. So I wrote Calinator in Rust (ratatui).

- Day, week, month and agenda views; quick add in plain words ("dentist fri 3pm")
- Two-way sync: Google (one sign-in in the browser), iCloud, any CalDAV server
- Works offline; edits wait and sync later; a clash keeps both versions
- Repeating events: change this one, this and following, or all
- Invites, reminders as desktop notifications (also with the app closed), time zones

And a command line for scripts, with --json everywhere:
calinator agenda --days 3
calinator events create "lunch with Sarah tomorrow 1pm"
calinator search dentist --json
calinator --bar   (next event for Waybar)

Similar programs: calcurse (great local calendar, CalDAV sync is a separate script), khal with vdirsyncer (two tools to set up, and your own Google API keys), gcalcli (Google only, no TUI). Calinator does views, sync and the command line in one program.

Most of the code was written with an AI coding assistant; I designed it, reviewed it and tested it with my own calendars.

Linux x86_64, MIT: https://github.com/smanookian/calinator

I hope to see you next time. Steve out. Tschau!
```

r/tui: on the r/CLI post click **Crosspost** → r/tui, keep the title, flair **AI assisted**.

## X thread

Relay extension **off** first (chrome://extensions), or post from the phone app. Post 1 with the video `docs/demo/calinator-demo.mp4`, then 2–5 with "+" in the same composer, then "Post all". No curl line on X. Max 280 characters per post (checked).

**1/** (with the video)
```
My calendar was the one thing I still opened in a browser tab.

So I built Calinator: a calendar for the terminal that syncs both ways with Google Calendar, iCloud and any CalDAV server. Free and open source, for Omarchy and Linux.

#Omarchy #Linux #Rust
```

**2/**
```
Press a and type "lunch with Sarah tomorrow 1pm". It's in your calendar, and on your phone a minute later.

Day, week, month and agenda views. Repeating events ask: this one, this and following, or all.
```

**3/**
```
Works offline and never loses an edit. If an event changed on both sides, your version is kept.

Reminders even with the app closed. It follows your Omarchy theme live and shows the next event in the bar.
```

**4/**
```
The first day brought three wishes on Reddit, and all three shipped the same day: vdirsyncer folders for khal users, a config file for your dotfiles, and editing events from the command line.

Updates come inside the app with U.
```

**5/**
```
Everything else, and the one-line install:
https://stevinator.com/apps/calinator

I hope to see you next time. Steve out. Tschau!
```

## Bluesky

300 characters per post. Video `docs/demo/calinator-demo.mp4` on post 1. Build the thread in one composer ("Add another post"). Post by hand, not from a debug-attached browser.

**1/** (with the video)
```
My calendar was the one thing I still opened in a browser tab.

So I built Calinator: a calendar for the terminal that syncs both ways with Google Calendar, iCloud and any CalDAV server. Free and open source, for Omarchy and any Linux.

#Linux #Rust #Omarchy #OpenSource
```

**2/**
```
Press a and type "lunch with Sarah tomorrow 1pm". It's in your calendar, and on your phone a minute later.

Day, week, month and agenda views. Repeating events ask: this one, this and following, or all.
```

**3/**
```
It works offline and never loses an edit. If an event changed on both sides, your version is kept.

Reminders even with the app closed, invites with yes / maybe / no, and it follows your Omarchy theme live. Updates come inside the app with U.
```

**4/**
```
One line to install, no sudo, and everything else:
https://stevinator.com/apps/calinator

Most of the code was written with an AI coding assistant; I designed it, reviewed it and tested it with my own calendars.
```

## Omarchy Discord

Invite: https://discord.gg/tXFUdasqhY. Post in **#omarchy-apps** (server "Omacom"). Attach the GIF with **+**; **shift+enter** for new lines.

```
New one for Omarchy: Calinator, a calendar for the terminal. It syncs both ways with Google Calendar, iCloud and CalDAV, follows your Omarchy theme live, and can show your next event in the bar. Quick add in plain words ("lunch with Sarah tomorrow 1pm"), reminders even with the app closed, and updates inside the app with U.

https://github.com/smanookian/calinator

What would you need from a terminal calendar to use it every day?

I hope to see you next time. Steve out. Tschau!
```

## r/commandline (Monday 2026-12-07, written by Steve)

Rules read 2026-12-04: title and text must **not** be AI-written; projects older than 30 days (created 2026-11-02 ✓); the post must say **"This software's code is partially AI-generated."**; list similar software and how it differs (rule 8); link directly; flair **Terminal User Interface**. Show the draft for a fact/rule check before posting.

Facts (angle: what happened after the launch):
- Terminal calendar with two-way sync for Google, iCloud and CalDAV; since v0.1.4 also vdirsyncer folders (khal users).
- Three features from comments within a day: vdir support (v0.1.4), settings and keys in `~/.config/calinator/config.toml` for dotfiles (v0.1.5), `calinator events edit` with `--scope this|following|all` for series (v0.1.5).
- CLI: `--json` everywhere; `agenda`, `events create/edit/delete`, `search`, `sync`; `--bar` for Waybar.
- Alternatives: calcurse (local-first, CalDAV sync is a separate script), khal + vdirsyncer (two tools, own Google API keys; Calinator can now use khal's folder), gcalcli (Google only, no TUI).
- Designed, reviewed and tested by Steve (15+ years as a developer) with his own calendars.
- Link: https://github.com/smanookian/calinator

## Newsletter (Kit)

Start from the **Stevinator** template. No AI-assistant note in the newsletter (Steve's choice, 2026-12-04). Subject and preview text in their fields, body in the editor. GIF `docs/demo/calinator-demo.gif` under the second paragraph, linked to the blog post. Install line in an HTML block (dark code box, as in the Musinator newsletter). One button.

**Subject:**
```
Calinator: your calendar in the terminal, synced
```

**Preview text:**
```
Google, iCloud and CalDAV in one terminal app. Quick add in plain words. Free.
```

**Body:**
```
Your calendar in the terminal, synced

I live in the terminal on Omarchy. My calendar was the one thing that still needed a browser tab. So I built Calinator: a calendar for the terminal that syncs both ways with Google Calendar, iCloud and any CalDAV server. It's free and open source.

[GIF]

Press a and type "lunch with Sarah tomorrow 1pm", and it's in your calendar and on your phone a minute later. Day, week, month and agenda views, repeating events done right, time zones, invites and reminders. It works offline, never loses an edit, and never emails your guests without asking you first.

One honest thing: before anyone could sign in with Google, Google had to check the app. That took a week, and one of their questions was whether Calinator uses AI. It doesn't.

One line installs it, no sudo. After that, U in the app gets you every update:
[HTML code box] curl -fsSL https://raw.githubusercontent.com/smanookian/calinator/main/install.sh | sh

[BUTTON: Read the post → https://stevinator.com/blog/programming/calinator-a-calendar-for-the-terminal]

If you try it, tell me what looks wrong or doesn't sync on your machine: open an issue on GitHub [link: https://github.com/smanookian/calinator/issues], or leave a comment under the blog post [link: post URL].

I hope to see you next time. Steve out. Tschau!
```
