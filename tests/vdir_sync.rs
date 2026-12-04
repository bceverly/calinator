//! Sync engine with a local vdir folder (as vdirsyncer keeps it): events from
//! the files appear, local edits are written back as files, and a file
//! changed by vdirsyncer meanwhile is kept as a conflict, never overwritten.

use std::fs;
use std::path::PathBuf;

use calinator::accounts::{Account, Kind};
use calinator::edit::Changes;
use calinator::model::Event;
use calinator::store::Store;
use calinator::sync::engine::{Report, sync_account};
use calinator::sync::vdir::Vdir;
use chrono::{NaiveDateTime, Utc};

const ICS: &str = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//vdirsyncer test//EN\r\nBEGIN:VEVENT\r\nUID:standup@x\r\nDTSTAMP:20261201T000000Z\r\nDTSTART:20261207T090000Z\r\nDTEND:20261207T093000Z\r\nSUMMARY:Standup\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";

struct World {
    root: PathBuf,
    store: Store,
    account: Account,
}

impl Drop for World {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

impl World {
    fn new(name: &str) -> Self {
        let root = std::env::temp_dir().join(format!("calinator-vdir-sync-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("work")).unwrap();
        fs::write(root.join("work/displayname"), "Work").unwrap();
        fs::write(root.join("work/standup.ics"), ICS).unwrap();
        let path = root.to_string_lossy().into_owned();
        let account =
            Account { id: "acc".into(), kind: Kind::Vdir, name: "Folder".into(), url: path.clone(), username: path, ..Default::default() };
        let store = Store::open_in_memory().unwrap();
        store.save_account(&account).unwrap();
        World { root, store, account }
    }

    fn sync(&mut self) -> Report {
        let mut p = Vdir::new(&self.root);
        let r = sync_account(&mut self.store, &mut self.account, &mut p);
        assert!(r.errors.is_empty(), "{:?}", r.errors);
        r
    }

    fn local(&self, uid: &str) -> Vec<Event> {
        self.store.group(uid).unwrap()
    }

    fn file(&self, name: &str) -> String {
        fs::read_to_string(self.root.join("work").join(name)).unwrap_or_default()
    }
}

#[test]
fn files_come_in_and_edits_go_back_as_files() {
    let mut w = World::new("roundtrip");
    w.sync();
    let cal = w.store.calendars().unwrap().into_iter().find(|c| c.name == "Work").unwrap();
    assert_eq!(w.local("standup@x")[0].title, "Standup");

    // Edit here: the file changes.
    let mut e = w.local("standup@x").remove(0);
    e.title = "Standup (room 4)".into();
    w.store.apply(&Changes::new(vec![e], vec![])).unwrap();
    w.sync();
    assert!(w.file("standup.ics").contains("SUMMARY:Standup (room 4)"));

    // New here: a new file named after the UID.
    let t = |s| NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M").unwrap();
    let new = Event {
        uid: "dentist-1".into(),
        title: "Dentist".into(),
        calendar: cal.id.clone(),
        start: t("2026-12-08 15:00"),
        end: t("2026-12-08 16:00"),
        tz: "Europe/Berlin".into(),
        updated: Utc::now(),
        ..Default::default()
    };
    w.store.apply(&Changes::new(vec![new], vec![])).unwrap();
    w.sync();
    assert!(w.file("dentist-1.ics").contains("SUMMARY:Dentist"));

    // Deleted here: the file goes.
    let id = w.local("dentist-1")[0].id.clone();
    w.store.apply(&Changes::new(vec![], vec![id])).unwrap();
    w.sync();
    assert!(!w.root.join("work/dentist-1.ics").exists());
    assert_eq!(w.store.pending().unwrap().iter().map(|(_, n)| n).sum::<i64>(), 0);

    // Deleted by vdirsyncer (on the server): gone here too.
    fs::remove_file(w.root.join("work/standup.ics")).unwrap();
    w.sync();
    assert!(w.local("standup@x").is_empty());
}

#[test]
fn a_file_changed_meanwhile_is_not_overwritten() {
    let mut w = World::new("conflict");
    w.sync();
    // Changed here…
    let mut e = w.local("standup@x").remove(0);
    e.title = "Mine".into();
    w.store.apply(&Changes::new(vec![e], vec![])).unwrap();
    // …and vdirsyncer brought a newer version before the next sync.
    std::thread::sleep(std::time::Duration::from_millis(20));
    fs::write(w.root.join("work/standup.ics"), ICS.replace("SUMMARY:Standup", "SUMMARY:From the server")).unwrap();
    let r = w.sync();
    assert_eq!(r.conflicts, 1);
    assert!(w.file("standup.ics").contains("SUMMARY:From the server"));
    assert_eq!(w.local("standup@x")[0].title, "From the server");
    // Mine is kept in the conflicts list.
    let c = w.store.conflicts().unwrap();
    assert_eq!(c[0].mine[0].title, "Mine");
}
