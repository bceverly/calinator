//! `.ics` files and `webcal:` links: import once, or subscribe (a read-only
//! calendar refreshed in the background).

use std::time::Duration;

use chrono_tz::Tz;

use crate::edit::Changes;
use crate::ical;
use crate::model::{Calendar, Event, new_id};
use crate::store::Store;

/// Subscribed calendars keep their link in `account` as `webcal:<https url>`.
pub const PREFIX: &str = "webcal:";

/// `webcal://x` → `https://x`.
pub fn http_url(link: &str) -> String {
    match link.strip_prefix("webcal://").or_else(|| link.strip_prefix("webcals://")) {
        Some(rest) => format!("https://{rest}"),
        None => link.to_string(),
    }
}

pub fn is_link(s: &str) -> bool {
    ["webcal://", "webcals://", "https://", "http://"].iter().any(|p| s.starts_with(p))
}

/// Downloads a calendar (30 s limit).
pub fn fetch(url: &str) -> Result<String, String> {
    let agent: ureq::Agent = ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(30))).build().into();
    let mut resp = agent.get(url).call().map_err(|e| format!("could not download {url}: {e}"))?;
    resp.body_mut().with_config().limit(50 * 1024 * 1024).read_to_string().map_err(|e| format!("could not read {url}: {e}"))
}

const COLORS: [&str; 6] = ["#94e2d5", "#f5c2e7", "#74c7ec", "#f9e2af", "#cba6f7", "#a6e3a1"];

fn new_calendar(store: &Store, name: &str, account: &str, read_only: bool) -> Result<Calendar, String> {
    let n = store.calendars().map_err(|e| e.to_string())?.len();
    let cal = Calendar {
        id: new_id(),
        name: name.into(),
        color: COLORS[n % COLORS.len()].into(),
        enabled: true,
        default: false,
        account: account.into(),
        read_only,
        remote: None,
    };
    store.save_calendar(&cal).map_err(|e| e.to_string())?;
    Ok(cal)
}

/// Imports a file's events into `calendar` (by name or id), else the default
/// calendar. Importing the same file again updates its events instead of
/// adding copies.
pub fn import_file(store: &mut Store, path: &std::path::Path, calendar: Option<&str>, zone: Tz) -> Result<String, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let cals = store.calendars().map_err(|e| e.to_string())?;
    let cal = match calendar {
        Some(name) => {
            cals.iter().find(|c| c.name.eq_ignore_ascii_case(name) || c.id == name).ok_or_else(|| format!("no calendar “{name}”"))?
        }
        None => cals
            .iter()
            .find(|c| c.default && !c.read_only)
            .or_else(|| cals.iter().find(|c| !c.read_only))
            .ok_or("no calendar to import into")?,
    };
    if cal.read_only {
        return Err(format!("“{}” is read-only", cal.name));
    }
    let mut events = ical::events(&text, &cal.id, &[], zone);
    if events.is_empty() {
        return Err("No events found in this file".into());
    }
    let old: Vec<Event> = store.events().map_err(|e| e.to_string())?.into_iter().filter(|e| e.calendar == cal.id).collect();
    for e in &mut events {
        if let Some(o) = old.iter().find(|o| o.uid == e.uid && o.recurrence_id == e.recurrence_id) {
            e.id = o.id.clone();
        }
    }
    let n = events.len();
    store.apply(&Changes::new(events, vec![])).map_err(|e| e.to_string())?;
    Ok(format!("Imported {n} event{} into “{}”", if n == 1 { "" } else { "s" }, cal.name))
}

/// Subscribes to a link: a read-only calendar, filled now.
pub fn subscribe(store: &mut Store, link: &str, zone: Tz) -> Result<String, String> {
    let url = http_url(link);
    if let Some(c) = store.calendars().map_err(|e| e.to_string())?.into_iter().find(|c| c.account == format!("{PREFIX}{url}")) {
        return Err(format!("Already subscribed as “{}”", c.name));
    }
    let text = fetch(&url)?;
    let name =
        ical::calendar_name(&text).unwrap_or_else(|| url.rsplit('/').next().unwrap_or("Subscribed").trim_end_matches(".ics").to_string());
    let cal = new_calendar(store, &name, &format!("{PREFIX}{url}"), true)?;
    let n = replace(store, &cal, &text, zone)?;
    Ok(format!("Subscribed to “{name}” ({n} events). It updates every hour."))
}

/// Replaces a subscribed calendar's events with the downloaded ones.
fn replace(store: &mut Store, cal: &Calendar, text: &str, zone: Tz) -> Result<usize, String> {
    let new: Vec<Event> = ical::events(text, &cal.id, &[], zone);
    let old: Vec<String> = store.events().map_err(|e| e.to_string())?.into_iter().filter(|e| e.calendar == cal.id).map(|e| e.id).collect();
    let n = new.len();
    store.apply(&Changes::new(new, old)).map_err(|e| e.to_string())?;
    Ok(n)
}

/// Downloads every subscribed calendar again. Errors per calendar.
pub fn refresh_all(store: &mut Store, zone: Tz) -> Vec<String> {
    let cals: Vec<Calendar> = store.calendars().unwrap_or_default().into_iter().filter(|c| c.account.starts_with(PREFIX)).collect();
    let mut errors = Vec::new();
    for cal in cals {
        let url = &cal.account[PREFIX.len()..];
        if let Err(e) = fetch(url).and_then(|t| replace(store, &cal, &t, zone)) {
            errors.push(format!("{}: {e}", cal.name));
        }
    }
    errors
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn import_goes_to_the_default_calendar_once() {
        let mut store = Store::open_in_memory().unwrap();
        store.ensure_calendar().unwrap();
        let path = std::env::temp_dir().join(format!("mutt.{}", new_id()));
        std::fs::write(
            &path,
            "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VEVENT\r\nUID:invite-1@example.com\r\nDTSTART:20261210T150000Z\r\nDTEND:20261210T160000Z\r\nSUMMARY:Review\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n",
        )
        .unwrap();
        let zone: Tz = "UTC".parse().unwrap();
        let first = import_file(&mut store, &path, None, zone);
        let again = import_file(&mut store, &path, None, zone);
        let into_missing = import_file(&mut store, &path, Some("Work"), zone);
        std::fs::remove_file(&path).unwrap();
        assert_eq!(first.unwrap(), "Imported 1 event into “Personal”");
        assert!(again.is_ok());
        assert!(into_missing.is_err());
        assert_eq!(store.calendars().unwrap().len(), 1);
        let events = store.events().unwrap();
        assert_eq!((events.len(), events[0].calendar.as_str()), (1, "personal"));
    }
}
