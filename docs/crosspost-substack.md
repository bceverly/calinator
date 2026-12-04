# Substack article (Stevinator Notes)

Same shape as the Musinator article: short opening, what it does, what broke, one install line, ask for feedback, sign-off.

New post → paste title and subtitle → paste the body → put the GIF (`docs/demo/calinator-demo.gif`) under the first paragraph → "Make the headings": the lines starting with `##` become headings. Format only the `curl` line as code (select it, then the code button).

**Title:**
```
Calinator: My Calendar Moved Into the Terminal
```

**Subtitle:**
```
Two-way sync with Google, iCloud and CalDAV, quick add in plain words, free for Omarchy and Linux. Plus what broke along the way.
```

**Body:**
```
I live in the terminal on Omarchy. My calendar was the one thing that still needed a browser tab. So I built Calinator: a calendar for the terminal that syncs both ways with Google Calendar, iCloud and any CalDAV server. It's free, and it stays free.

## What it does

- Day, week, month and agenda views.
- Quick add in plain words: press a and type "lunch with Sarah tomorrow 1pm". It's on your phone a minute later.
- Repeating events done right: change this one, this and following, or all.
- Time zones that stay correct across daylight saving time.
- Invites with yes, maybe or no. It asks before it emails your guests.
- Reminders as desktop notifications, also when the app is closed.
- Themes that follow your Omarchy theme live.

It works offline and never loses an edit. Your passwords go in your system keyring, and your calendar goes only between your computer and your calendar service. No servers of mine, no account, no tracking.

## What broke along the way

- Google sign-ins ran out every 7 days while the app was not verified yet. Now Calinator says so plainly, and two keys sign you in again.
- An account you removed during a sync came back when the sync finished. Now it stays removed.
- Before anyone could sign in with Google, Google had to check the app. That took a week, and one question was whether Calinator uses AI. It doesn't. My privacy page covers all my apps, and another one has AI features, so the page now says it clearly.
- While answering Google, I noticed the calendar file could be read by other users of the same computer. Now only you can read it.

Most of the code was written with an AI coding assistant; I designed it, reviewed it and tested it with my own calendars.

## Try it

One line, no sudo:

curl -fsSL https://raw.githubusercontent.com/smanookian/calinator/main/install.sh | sh

Then run calinator and press @ to add your account. Updates come inside the app with U.

Screenshots, keys and FAQ: https://stevinator.com/apps/calinator
Source (MIT): https://github.com/smanookian/calinator
The longer story: https://stevinator.com/blog/programming/calinator-a-calendar-for-the-terminal

If you try it, I'd appreciate honest feedback, especially anything that doesn't sync or looks off on your machine.

Steve out. Tschau!
```
