//! Editing an event's title and notes in `$VISUAL` / `$EDITOR`.
//!
//! The file holds the title on its first line, then a blank line, then the
//! notes, like a commit message.

use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use std::process::Command;

/// Title and notes as the text the editor opens.
pub fn join(title: &str, notes: &str) -> String {
    format!("{title}\n\n{notes}\n")
}

/// The editor's text back as title and notes.
pub fn split(text: &str) -> (String, String) {
    let mut lines = text.lines();
    let title = lines.next().unwrap_or("").trim().to_string();
    let notes: Vec<&str> = lines.skip_while(|l| l.trim().is_empty()).collect();
    (title, notes.join("\n").trim_end().to_string())
}

/// Opens `text` in the user's editor and returns what they saved. The file
/// is new, private (0600) and removed afterwards.
pub fn edit(text: &str) -> Result<String, String> {
    let path = std::env::temp_dir().join(format!("calinator-{}.md", crate::model::new_id()));
    let mut f =
        std::fs::OpenOptions::new().write(true).create_new(true).mode(0o600).open(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let written = f.write_all(text.as_bytes());
    drop(f);
    let result = written.map_err(|e| e.to_string()).and_then(|()| {
        let editor =
            ["VISUAL", "EDITOR"].iter().filter_map(|v| std::env::var(v).ok()).find(|v| !v.trim().is_empty()).unwrap_or_else(|| "vi".into());
        // Through the shell, so an editor with arguments ("code --wait") works.
        let status = Command::new("sh")
            .arg("-c")
            .arg(format!("{editor} \"$1\""))
            .arg("sh")
            .arg(&path)
            .status()
            .map_err(|e| format!("could not start {editor}: {e}"))?;
        if !status.success() {
            return Err(format!("{editor} quit with an error; nothing changed"));
        }
        std::fs::read_to_string(&path).map_err(|e| e.to_string())
    });
    let _ = std::fs::remove_file(&path);
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn title_and_notes_round_trip() {
        let text = join("Dentist", "Bring the card.\n\nRoom 4");
        assert_eq!(split(&text), ("Dentist".into(), "Bring the card.\n\nRoom 4".into()));
        assert_eq!(split("  Lunch  \n"), ("Lunch".into(), String::new()));
        assert_eq!(split("Call\nno blank line\n\n"), ("Call".into(), "no blank line".into()));
        assert_eq!(split(""), (String::new(), String::new()));
    }
}
