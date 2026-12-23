//! What the app opens in the web browser: its repository (the GitHub logo in the sidebar), this version's release (from
//! the release notes), and the page that explains an alert (the "?" beside it, docs/alerts/ in the repository). The app itself sends nothing; the browser
//! visits GitHub, and only when the user clicks.

const REPOSITORY: &str = "https://github.com/nqble/porchlight";

/// Every page in docs/alerts/, without ".md". Alerts use their kind (`store::SECURITY_KINDS`) as the page's name.
const TOPICS: [&str; 15] = [
    "dhcp-rogue",
    "dns-changed",
    "dns-leak",
    "hosts-changed",
    "isp-changed",
    "new-device",
    "outage",
    "port-opened",
    "risky-ports",
    "rogue-wifi",
    "router-changed",
    "router-dns-changed",
    "router-spoof",
    "scan-failed",
    "unusual-time",
];

/// The address of a topic's page; None for a name that isn't a page, so nothing else can be opened this way.
fn page(topic: &str) -> Option<String> {
    TOPICS
        .contains(&topic)
        .then(|| format!("{REPOSITORY}/blob/main/docs/alerts/{topic}.md"))
}

/// Opens a topic's page in the default browser.
pub fn open_help(topic: &str) -> Result<(), String> {
    open(&page(topic).ok_or("There is no help page for this.")?)
}

/// Opens the repository in the default browser.
pub fn open_repository() -> Result<(), String> {
    open(REPOSITORY)
}

/// Opens a version's release, with its notes, in the default browser.
pub fn open_release(version: &str) -> Result<(), String> {
    open(&format!("{REPOSITORY}/releases/tag/v{version}"))
}

/// The command Windows would run for an https link, for example `"C:\\...\\browser.exe" --single-argument %1`. The first
/// question of a run takes about 50 ms, later ones almost nothing, so `prepare` asks it ahead of time.
fn browser_command() -> Option<String> {
    use windows::core::{w, PWSTR};
    use windows::Win32::UI::Shell::{AssocQueryStringW, ASSOCF_NONE, ASSOCSTR_COMMAND};
    let mut text = [0u16; 2048];
    let mut length = text.len() as u32;
    let buffer = Some(PWSTR(text.as_mut_ptr()));
    let found = unsafe {
        AssocQueryStringW(
            ASSOCF_NONE,
            ASSOCSTR_COMMAND,
            w!("https"),
            w!("open"),
            buffer,
            &mut length,
        )
    };
    found.ok().ok()?;
    // the length counts the closing zero
    Some(String::from_utf16_lossy(text.get(..length.checked_sub(1)? as usize)?))
}

/// Splits a browser's command into its program and its arguments with the address filled in. None for a form it
/// doesn't know: Windows then opens the link itself.
fn fill_in(command: &str, url: &str) -> Option<(String, String)> {
    let (program, arguments) = command.strip_prefix('"')?.split_once('"')?;
    arguments
        .contains("%1")
        .then(|| (program.to_string(), arguments.replace("%1", url)))
}

/// Called when the pointer reaches a button that opens a link, so the click itself doesn't wait.
pub fn prepare() {
    let _ = browser_command();
}

/// Starts the default browser itself, which takes a few hundredths of a second. Asking Windows to open the link
/// (the fallback) takes about half a second the first time, and going through `explorer` longer still.
fn open(url: &str) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    let started = browser_command()
        .and_then(|command| fill_in(&command, url))
        .is_some_and(|(program, arguments)| std::process::Command::new(program).raw_arg(arguments).spawn().is_ok());
    if started {
        Ok(())
    } else {
        open_with_windows(url)
    }
}

fn open_with_windows(url: &str) -> Result<(), String> {
    use windows::core::{w, HSTRING};
    use windows::Win32::UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL};
    let result = unsafe { ShellExecuteW(None, w!("open"), &HSTRING::from(url), None, None, SW_SHOWNORMAL) };
    // by its documentation, anything above 32 means it worked
    match result.0 as usize {
        33.. => Ok(()),
        code => Err(format!("Couldn't open the browser (error {code}).")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_alert_has_a_page() {
        for kind in crate::store::SECURITY_KINDS {
            assert!(
                page(kind).is_some(),
                "write docs/alerts/{kind}.md and add it to TOPICS and docs/alerts/README.md"
            );
        }
    }

    #[test]
    fn topics_match_the_files() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs/alerts");
        let index = std::fs::read_to_string(dir.join("README.md")).unwrap();
        let mut files: Vec<String> = std::fs::read_dir(&dir)
            .unwrap()
            .filter_map(|f| f.ok()?.file_name().to_str()?.strip_suffix(".md").map(String::from))
            .filter(|f| f != "README")
            .collect();
        files.sort();
        assert_eq!(files, TOPICS, "docs/alerts/ and TOPICS list the same pages, in order");
        for topic in TOPICS {
            assert!(
                index.contains(&format!("({topic}.md)")),
                "{topic} is missing from the index"
            );
        }
    }

    /// Opens the repository for real and says how long that took (with COLD=1, without `prepare`):
    /// `cargo test opens_the_browser -- --ignored --nocapture`.
    #[test]
    #[ignore = "opens a browser tab"]
    fn opens_the_browser() {
        let started = std::time::Instant::now();
        if std::env::var_os("COLD").is_none() {
            std::thread::spawn(prepare).join().unwrap();
        }
        let prepared = started.elapsed().as_millis();
        std::thread::spawn(open_repository).join().unwrap().unwrap();
        println!(
            "prepared in {prepared} ms, opened in {} ms",
            started.elapsed().as_millis() - prepared
        );
    }

    #[test]
    fn fills_in_browser_commands() {
        let filled = |c| fill_in(c, "https://x.example").map(|(p, a)| format!("{p}|{}", a.trim()));
        assert_eq!(
            filled(r#""C:\B r\b.exe" --single-argument %1"#).as_deref(),
            Some(r"C:\B r\b.exe|--single-argument https://x.example")
        );
        assert_eq!(
            filled(r#""C:\f.exe" -osint -url "%1""#).as_deref(),
            Some(r#"C:\f.exe|-osint -url "https://x.example""#)
        );
        assert_eq!(filled(r#""C:\f.exe""#), None, "no place for the address");
        assert_eq!(
            filled("C:\\f.exe %1"),
            None,
            "unquoted: the program's end isn't certain"
        );
    }

    #[test]
    fn only_opens_its_own_pages() {
        assert!(page("../../README").is_none());
        assert!(page("arrival").is_none());
    }
}
