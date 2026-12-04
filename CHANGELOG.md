# Changelog

The section for a version is its release note on GitHub, and what Calinator shows when you press `U`.

## v0.1.4

- **vdirsyncer folders.** Add a "Local folder" account (`@` → `a`, or `calinator accounts add vdir ~/.calendars`): Calinator reads and writes the `.ics` files that vdirsyncer keeps in sync, the way khal does. A file changed by vdirsyncer meanwhile is never overwritten; your version goes to the conflicts list.

## v0.1.3

- The update window shows all of what's new, wrapped to fit, with its keys.
- The install script is quiet on a computer without a ~/.config folder.

## v0.1.2

- **Updates inside the app.** At the first start Calinator asks whether it may look for a new version once a day. When one is out, the status bar says so: press `U` to see what's new, install it and restart. Or run `calinator update`.
- **The install script checks the download** against its checksum, and installs the Calinator icon for your app launcher.
- **Keys:** in Settings → Keys, `a` adds another key to an action and keeps the ones it has. Enter still replaces them.
- On other processors than x86_64, the install script says how to build from source.

## v0.1.1

- The calendar file can only be read by you.
- Opens in the view you left, always on today.
- Sign in again (`@`, then `r`) when a Google sign-in has run out.
- Clearer sync errors.

## v0.1.0

- First release.
