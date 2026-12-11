//! Recently opened files, newest first: one absolute path per line in
//! `~/.config/folio/recent`. Folio keeps its own short list rather than
//! GNOME's shared one, so nothing is parsed or written beyond a few lines.

use std::path::{Path, PathBuf};

/// Paths kept; the header menu shows fewer.
pub const KEEP: usize = 20;
/// Paths shown in the header menu and the empty window.
pub const SHOW: usize = 10;

pub fn parse(text: &str) -> Vec<PathBuf> {
    let mut list = Vec::new();
    for l in text.lines().map(str::trim).filter(|l| l.starts_with('/')) {
        let p = PathBuf::from(l);
        if !list.contains(&p) {
            list.push(p);
        }
    }
    list.truncate(KEEP);
    list
}

pub fn format(list: &[PathBuf]) -> String {
    list.iter().filter_map(|p| p.to_str()).map(|p| format!("{p}\n")).collect()
}

/// Move `p` to the front. Returns false if it was already there.
pub fn push(list: &mut Vec<PathBuf>, p: &Path) -> bool {
    if list.first().is_some_and(|f| f == p) {
        return false;
    }
    list.retain(|q| q != p);
    list.insert(0, p.to_path_buf());
    list.truncate(KEEP);
    true
}

/// `path` with the home folder shown as `~`.
pub fn tilde(path: &Path, home: Option<&Path>) -> String {
    match home.and_then(|h| path.strip_prefix(h).ok()) {
        Some(rest) if rest.as_os_str().is_empty() => "~".into(),
        Some(rest) => format!("~/{}", rest.display()),
        None => path.display().to_string(),
    }
}

/// Menu labels: the file name, plus its folder where names repeat
/// (several `README.md`s).
pub fn labels(list: &[PathBuf], home: Option<&Path>) -> Vec<String> {
    let name = |p: &PathBuf| p.file_name().map_or_else(|| p.display().to_string(), |n| n.to_string_lossy().into_owned());
    list.iter()
        .map(|p| {
            let n = name(p);
            if list.iter().filter(|q| name(q) == n).count() > 1 {
                format!("{n} — {}", tilde(p.parent().unwrap_or(p), home))
            } else {
                n
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_newest_first_without_duplicates() {
        let mut list = parse("/a/x.md\n\nrelative.md\n/b/y.md\n/a/x.md\n");
        assert_eq!(list, [PathBuf::from("/a/x.md"), PathBuf::from("/b/y.md")]);
        assert!(push(&mut list, Path::new("/b/y.md")));
        assert!(!push(&mut list, Path::new("/b/y.md")));
        assert_eq!(format(&list), "/b/y.md\n/a/x.md\n");
        for i in 0..30 {
            push(&mut list, &PathBuf::from(format!("/n/{i}.md")));
        }
        assert_eq!(list.len(), KEEP);
        assert_eq!(list[0], PathBuf::from("/n/29.md"));
    }

    #[test]
    fn labels_show_folders_only_for_repeated_names() {
        let home = Path::new("/home/u");
        let list: Vec<PathBuf> = ["/home/u/p/README.md", "/srv/q/README.md", "/home/u/notes.md"].iter().map(PathBuf::from).collect();
        assert_eq!(labels(&list, Some(home)), ["README.md — ~/p", "README.md — /srv/q", "notes.md"]);
        assert_eq!(tilde(Path::new("/home/u"), Some(home)), "~");
    }
}
