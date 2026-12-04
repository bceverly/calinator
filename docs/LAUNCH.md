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
| r/omarchy | open |
| r/unixporn | open |
| r/CLI, r/tui | open |
| r/rust weekly thread | open |
| Hacker News (Show HN) | open |
| X | open |
| Omarchy Discord | open |
| dev.to, Medium, Substack | open |
| LinkedIn | open (after the first week) |
| r/commandline | open (repo is older than 30 days; written by Steve) |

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
