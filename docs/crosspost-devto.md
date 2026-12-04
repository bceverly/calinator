---
title: "Calinator: Your Calendar in the Terminal, Synced"
published: true
description: "A free terminal calendar for Omarchy and Linux with two-way sync for Google Calendar, iCloud and CalDAV. Quick add in plain words, repeating events done right, time zones, invites and reminders."
tags: rust, linux, opensource, showdev
cover_image: https://stevinator.com/apps/calinator/og.png
canonical_url: https://stevinator.com/blog/programming/calinator-a-calendar-for-the-terminal
---

I live in the terminal on Omarchy. My calendar was the one thing that still needed a browser tab.

There are terminal calendars. calcurse is great for a calendar that lives only on your computer. khal with vdirsyncer can sync, but you set up two tools first, and for Google you make your own API keys. I wanted to open one app, sign in once, and see the same calendar as on my phone. So I built it.

## What it does

![Calinator in action: the week view, quick add in plain words, month and agenda views, and live theme switching](https://stevinator.com/apps/calinator/demo.gif)

Day, week, month and agenda views. Your calendars on the left, the week in the middle, the details of an event on the right. `d`, `w`, `m` and `g` switch the view.

**Quick add in plain words.** Press `a` and type `lunch with Sarah tomorrow 1pm`, or `gym every mon and wed 7am for 45m`, or `trip dec 24 all day`. Calinator shows what it understood before you press Enter. `@work` at the end puts it in your Work calendar. `A` opens the full form, with guests, reminders and repeats.

![Quick add: typing "lunch with Sarah tomorrow 1pm" and the preview of what Calinator understood](https://stevinator.com/apps/calinator/quickadd-catppuccin.webp)

**Two-way sync.** Google Calendar, iCloud and any CalDAV server, like Fastmail, Nextcloud or Radicale. Change an event in Calinator and it is on your phone within a minute, and the other way round. Google is one sign-in in your browser. iCloud needs an app-specific password, and Calinator walks you through making one.

**Repeating events done right.** When you change or delete one, Calinator asks: this event, this and following, or all events. Just like your phone does.

![Changing a repeating event: this event, this and following, or all events](https://stevinator.com/apps/calinator/scope-omarchy.webp)

**Looks like your desktop.** Many themes, and "Match Omarchy", which follows your Omarchy theme live. Every theme passes a contrast test, so the text stays readable.

![The month view with the Match Omarchy theme](https://stevinator.com/apps/calinator/month-omarchy.webp)

## The details I cared about

- **It never loses an edit.** It works offline. Changes wait and sync when you are back online. If you change the same event on your phone and in Calinator at the same time, it keeps both versions and lets you choose (`!`).
- **It never emails your guests by surprise.** Before guests get an email about a change, Calinator asks you.
- **Time zones.** Events keep their own zone and show in yours. A second time zone column if you want one. Correct across daylight saving time.
- **Invites.** Press `i` and answer yes, maybe or no.
- **Reminders** as desktop notifications, also when the app is closed.
- **Your passwords and sign-ins** go in your system keyring, not in a file.
- **No servers of mine.** Your calendar goes only between your computer and Google, iCloud or your own server. No account, no telemetry.
- **For scripts and the bar.** `calinator agenda`, `calinator events create "dentist fri 3pm"`, and `--json` everywhere. `calinator --bar` shows the next event in the Omarchy bar.

It also imports `.ics` files and subscribes to calendar links, like your country's holidays.

## What broke along the way

- Google sign-ins ran out every 7 days. Google does that while an app is not verified yet. Now Calinator tells you plainly when a sign-in has run out, and you sign in again with two keys: `@`, then `r`. Since the verification, sign-ins no longer run out.
- If you removed an account while it was syncing, it came back when the sync finished. Now it stays removed.
- Google had to check Calinator before anyone else could sign in. That took a week, and one question was whether Calinator uses AI. It does not. My privacy page covers all my apps, and another one of them has AI features. The page now says it clearly.
- While answering Google, I noticed the calendar file on your disk could be read by other users of the same computer. Now only you can read it.

87 automatic tests run on every change now.

Most of the code was written with an AI coding assistant; I designed it, reviewed it and tested it on my machine, with my own Google and iCloud calendars.

## Install

One line, no sudo:

```sh
curl -fsSL https://raw.githubusercontent.com/smanookian/calinator/main/install.sh | sh
```

Then run `calinator`, press `@` and add your Google, iCloud or CalDAV account. `?` shows all keys. `calinator doctor` checks your setup. An AUR package is coming.

Updates come inside the app: Calinator asks once whether it may look for a new version each day, and when one is out, `U` shows what's new and installs it.

## Where to find it

- App page, keys and FAQ: [stevinator.com/apps/calinator](https://stevinator.com/apps/calinator)
- Source: [github.com/smanookian/calinator](https://github.com/smanookian/calinator)

Rust, MIT license. If something looks wrong or does not sync on your machine, open an issue. I would rather hear about it than not.

*First published on [stevinator.com](https://stevinator.com/blog/programming/calinator-a-calendar-for-the-terminal).*

I hope to see you next time. Steve out. Tschau!
