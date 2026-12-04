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
| Newsletter (Kit) | open: text below |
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

## Newsletter (Kit)

Start from the **Stevinator** template. Subject and preview text in their fields, body in the editor. GIF `docs/demo/calinator-demo.gif` under the second paragraph, linked to the blog post. Install line in an HTML block (dark code box, as in the Musinator newsletter). One button.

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

Most of the code was written with an AI coding assistant; I designed it, reviewed it and tested it on my machine.

I hope to see you next time. Steve out. Tschau!
```
