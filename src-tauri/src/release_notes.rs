//! Release notes: reads them in the format of docs/RELEASING.md ("Release notes") and knows when to show them. This
//! version's notes are its entry in CHANGELOG.md, built into the app, so showing them needs no connection. A newer
//! version's notes come with the update check (checks/updates.rs). The window is ui/src/sections/release-notes.tsx.

use crate::model::{NoteSection, ReleaseNotes};
use crate::store::Store;

const CHANGELOG: &str = include_str!("../../CHANGELOG.md");
/// Where the version that last showed its notes is saved.
const SEEN: &str = "notes-seen";
/// What follows this line on GitHub (which file to download) is of no use to someone who already has the app.
const END: &str = "---";

/// Every section a release may have, in the order they must appear: its kind, and its heading in the changelog.
const SECTIONS: [(&str, &str); 5] = [
    ("new", "✨ New"),
    ("improved", "🛠 Improved"),
    ("fixed", "🐛 Fixed"),
    ("performance", "⚡ Performance"),
    ("hood", "🧰 Under the hood"),
];

/// The notes of one version of this changelog, or None when it has no entry (a development build).
pub(crate) fn of_version(version: &str) -> Option<ReleaseNotes> {
    entries(CHANGELOG)
        .find(|(v, _, _)| *v == version)
        .map(|(_, title, body)| ReleaseNotes {
            title: title.into(),
            ..parse(body)
        })
}

/// Whether the window should open with this version's notes: once after an update, never on a first start.
/// `used_before` covers updates from versions that didn't save this yet.
pub(crate) async fn due(store: &Store, version: &str, used_before: bool) -> bool {
    match store.get(SEEN).await {
        Ok(Some(seen)) => seen != version && of_version(version).is_some(),
        Ok(None) if used_before => of_version(version).is_some(),
        Ok(None) => {
            let _ = store.set(SEEN, version).await;
            false
        }
        Err(_) => false,
    }
}

pub(crate) async fn mark_seen(store: &Store, version: &str) -> Result<(), String> {
    store.set(SEEN, version).await
}

/// Reads a release's text. Sections it doesn't know are left out.
pub(crate) fn parse(text: &str) -> ReleaseNotes {
    let mut notes = ReleaseNotes::default();
    let mut in_unknown = false;
    for line in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
        if line == END {
            break;
        }
        if let Some(heading) = heading(line) {
            let found = section(heading);
            in_unknown = found.is_none();
            notes.sections.extend(found);
        } else if in_unknown {
            continue;
        } else if let Some(section) = notes.sections.last_mut() {
            section.items.extend(line.strip_prefix("- ").map(String::from));
        } else if let Some(title) = whole_bold(line).filter(|_| notes.title.is_empty()) {
            notes.title = title.into();
        } else {
            notes.intro.push(line.into());
        }
    }
    notes
}

/// Every entry of a changelog: "## v1.0.0 — title" as its version, its title and what follows it.
fn entries(changelog: &str) -> impl Iterator<Item = (&str, &str, &str)> {
    changelog.split("\n## v").skip(1).map(|entry| {
        let (heading, body) = entry.split_once('\n').unwrap_or((entry, ""));
        let (version, title) = heading.split_once(" — ").unwrap_or((heading, ""));
        (version.trim(), title.trim(), body)
    })
}

fn heading(line: &str) -> Option<&str> {
    line.starts_with('#').then(|| line.trim_start_matches('#').trim_start())
}

/// "⚡ Performance — v1.1.0 vs v1.0.0" is Performance: what follows " — " is a free note.
fn section(heading: &str) -> Option<NoteSection> {
    // emoji may carry an invisible "show in color" mark or not; both mean the same icon
    let heading = heading.replace('\u{FE0F}', "");
    let (name, note) = heading.split_once(" — ").unwrap_or((&heading, ""));
    let (kind, _) = SECTIONS.iter().find(|(_, known)| *known == name.trim())?;
    Some(NoteSection {
        kind: (*kind).into(),
        note: note.trim().into(),
        items: vec![],
    })
}

fn whole_bold(line: &str) -> Option<&str> {
    line.strip_prefix("**")?
        .strip_suffix("**")
        .filter(|t| !t.contains("**"))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What is wrong with a changelog entry's body (empty: nothing).
    fn problems(body: &str) -> Vec<String> {
        let mut found = vec![];
        let mut last = None;
        for line in body.lines().map(str::trim) {
            if let Some(h) = heading(line) {
                let Some(s) = section(h) else {
                    found.push(format!("unknown section \"{h}\""));
                    continue;
                };
                if !line.starts_with("### ") {
                    found.push(format!("write \"{h}\" as ### {h}"));
                }
                let index = SECTIONS.iter().position(|(kind, _)| *kind == s.kind);
                if index <= last {
                    found.push(format!("\"{h}\" is repeated or out of order"));
                }
                last = last.max(index);
            } else if last.is_some() && !line.is_empty() && !line.starts_with("- **") {
                found.push(format!("an item is one line that starts with \"- **\": {line}"));
            }
        }
        if last.is_none() {
            found.push("it has no sections".into());
        }
        found
    }

    #[test]
    fn every_changelog_entry_follows_the_format() {
        let all: Vec<_> = entries(CHANGELOG).collect();
        assert!(!all.is_empty());
        for (version, title, body) in all {
            assert_eq!(problems(body), Vec::<String>::new(), "v{version}");
            assert!(!title.is_empty(), "v{version} needs a title: ## v{version} — title");
        }
    }

    #[test]
    fn this_version_has_notes() {
        assert!(of_version(env!("CARGO_PKG_VERSION")).is_some_and(|n| !n.sections.is_empty()));
        assert!(of_version("0.0.0").is_none());
    }

    #[test]
    fn the_format_check_names_mistakes() {
        assert_eq!(
            problems("### 🐛 Fixed\n- **a**\n### ✨ New\n- **b**"),
            ["\"✨ New\" is repeated or out of order"]
        );
        assert_eq!(problems("### ✨ New\n### 🚀 Shiny"), ["unknown section \"🚀 Shiny\""]);
        assert_eq!(problems("## ✨ New"), ["write \"✨ New\" as ### ✨ New"]);
        assert_eq!(problems("Just text"), ["it has no sections"]);
        assert_eq!(problems("### ✨ New\n- **a** long\n  second line").len(), 1);
    }

    #[test]
    fn reads_a_release_from_github() {
        let notes = parse(
            "**v1.1.0 — logos**\r\n\r\nHello.\r\n\r\n### ✨ New\r\n\r\n- **One** thing\r\n- Two\r\n\r\n\
             ### ⚡ Performance — v1.1.0 vs v1.0.0\r\n- a\r\n### Other\r\n- hidden\r\n\r\n---\r\n\r\n**Download:** x",
        );
        assert_eq!(notes.title, "v1.1.0 — logos");
        assert_eq!(notes.intro, ["Hello."]);
        assert_eq!(notes.sections.len(), 2);
        assert_eq!(notes.sections[0].kind, "new");
        assert_eq!(notes.sections[0].items, ["**One** thing", "Two"]);
        assert_eq!(notes.sections[1].note, "v1.1.0 vs v1.0.0");
        assert_eq!(notes.sections[1].items, ["a"]);
    }

    #[tokio::test]
    async fn notes_open_once_after_an_update_and_not_on_a_first_start() {
        let version = env!("CARGO_PKG_VERSION");
        let dir = std::env::temp_dir().join(format!("porchlight-notes-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let store = Store::open(&dir.join("t.db")).await.unwrap();
        assert!(due(&store, version, true).await, "from a version that saved nothing");
        assert!(!due(&store, version, false).await, "a first start");
        assert!(!due(&store, version, true).await, "and not the start after it");
        store.set(SEEN, "0.9.0").await.unwrap();
        assert!(due(&store, version, true).await, "after an update");
        assert!(!due(&store, "0.0.0", true).await, "a build without notes");
        mark_seen(&store, version).await.unwrap();
        assert!(!due(&store, version, true).await, "only once");
        drop(store);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
