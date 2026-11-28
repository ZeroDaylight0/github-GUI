use std::path::Path;

use serde::Serialize;

use super::runner::run;
use crate::error::Result;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ChangeKind {
    Added,
    Modified,
    Deleted,
    Renamed,
    Copied,
    Untracked,
    Conflicted,
    TypeChanged,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FileChange {
    pub path: String,
    pub orig_path: Option<String>,
    pub kind: ChangeKind,
    /// Change already in the index (`git add`ed).
    pub staged: bool,
    /// Change in the working tree that is not staged yet.
    pub unstaged: bool,
    /// File size on disk in bytes, when the file exists.
    pub size: Option<u64>,
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BranchState {
    pub head: Option<String>,
    pub oid: Option<String>,
    pub upstream: Option<String>,
    pub ahead: u32,
    pub behind: u32,
    pub detached: bool,
    /// True before the first commit exists.
    pub unborn: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    pub branch: BranchState,
    pub files: Vec<FileChange>,
}

fn kind_from_code(c: char) -> Option<ChangeKind> {
    Some(match c {
        'A' => ChangeKind::Added,
        'M' => ChangeKind::Modified,
        'D' => ChangeKind::Deleted,
        'R' => ChangeKind::Renamed,
        'C' => ChangeKind::Copied,
        'T' => ChangeKind::TypeChanged,
        _ => return None,
    })
}

fn tracked_change(xy: &str, path: &str, orig: Option<String>) -> FileChange {
    let mut chars = xy.chars();
    let x = chars.next().unwrap_or('.');
    let y = chars.next().unwrap_or('.');
    // The index side wins for renames/additions; otherwise report what the user sees.
    let kind = kind_from_code(x)
        .filter(|k| {
            matches!(
                k,
                ChangeKind::Added | ChangeKind::Renamed | ChangeKind::Copied | ChangeKind::Deleted
            )
        })
        .or_else(|| kind_from_code(y))
        .or_else(|| kind_from_code(x))
        .unwrap_or(ChangeKind::Modified);
    FileChange {
        path: path.to_string(),
        orig_path: orig,
        kind,
        staged: x != '.',
        unstaged: y != '.',
        size: None,
    }
}

/// Parses `git status --porcelain=v2 --branch -z` output.
pub fn parse(output: &str) -> Status {
    let mut branch = BranchState::default();
    let mut files = Vec::new();
    let mut entries = output.split('\0').filter(|e| !e.is_empty());

    while let Some(entry) = entries.next() {
        if let Some(header) = entry.strip_prefix("# ") {
            let (key, value) = header.split_once(' ').unwrap_or((header, ""));
            match key {
                "branch.oid" => {
                    branch.unborn = value == "(initial)";
                    branch.oid = (!branch.unborn).then(|| value.to_string());
                }
                "branch.head" => {
                    branch.detached = value == "(detached)";
                    branch.head = (!branch.detached).then(|| value.to_string());
                }
                "branch.upstream" => branch.upstream = Some(value.to_string()),
                "branch.ab" => {
                    for part in value.split(' ') {
                        if let Some(n) = part.strip_prefix('+') {
                            branch.ahead = n.parse().unwrap_or(0);
                        } else if let Some(n) = part.strip_prefix('-') {
                            branch.behind = n.parse().unwrap_or(0);
                        }
                    }
                }
                _ => {}
            }
            continue;
        }

        let mut fields = entry.splitn(2, ' ');
        let tag = fields.next().unwrap_or("");
        let rest = fields.next().unwrap_or("");
        match tag {
            "1" => {
                // XY sub mH mI mW hH hI path
                let parts: Vec<&str> = rest.splitn(8, ' ').collect();
                if parts.len() == 8 {
                    files.push(tracked_change(parts[0], parts[7], None));
                }
            }
            "2" => {
                // XY sub mH mI mW hH hI Xscore path, then the original path as its own entry
                let parts: Vec<&str> = rest.splitn(9, ' ').collect();
                if parts.len() == 9 {
                    let orig = entries.next().map(str::to_string);
                    files.push(tracked_change(parts[0], parts[8], orig));
                }
            }
            "u" => {
                // XY sub m1 m2 m3 mW h1 h2 h3 path
                let parts: Vec<&str> = rest.splitn(10, ' ').collect();
                if let Some(path) = parts.get(9) {
                    files.push(FileChange {
                        path: path.to_string(),
                        orig_path: None,
                        kind: ChangeKind::Conflicted,
                        staged: false,
                        unstaged: true,
                        size: None,
                    });
                }
            }
            "?" => files.push(FileChange {
                path: rest.to_string(),
                orig_path: None,
                kind: ChangeKind::Untracked,
                staged: false,
                unstaged: true,
                size: None,
            }),
            _ => {}
        }
    }

    Status { branch, files }
}

pub fn status(repo: &Path) -> Result<Status> {
    let out = run(
        repo,
        &[
            "status",
            "--porcelain=v2",
            "--branch",
            "-z",
            "--untracked-files=all",
        ],
    )?;
    let mut status = parse(&out);
    for file in &mut status.files {
        if file.kind != ChangeKind::Deleted {
            file.size = std::fs::metadata(repo.join(&file.path))
                .ok()
                .map(|m| m.len());
        }
    }
    Ok(status)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_branch_and_entries() {
        let raw = "# branch.oid abc123\0# branch.head main\0# branch.upstream origin/main\0# branch.ab +2 -1\0\
1 .M N... 100644 100644 100644 aaa bbb src/main.rs\0\
1 A. N... 000000 100644 100644 000 ccc new.txt\0\
2 R. N... 100644 100644 100644 ddd ddd R100 docs/new name.md\0docs/old.md\0\
u UU N... 100644 100644 100644 100644 a b c conflict.txt\0\
? notes/todo.txt\0";
        let s = parse(raw);
        assert_eq!(s.branch.head.as_deref(), Some("main"));
        assert_eq!(s.branch.ahead, 2);
        assert_eq!(s.branch.behind, 1);
        assert_eq!(s.files.len(), 5);
        assert_eq!(s.files[0].kind, ChangeKind::Modified);
        assert!(s.files[0].unstaged && !s.files[0].staged);
        assert_eq!(s.files[1].kind, ChangeKind::Added);
        assert_eq!(s.files[2].kind, ChangeKind::Renamed);
        assert_eq!(s.files[2].path, "docs/new name.md");
        assert_eq!(s.files[2].orig_path.as_deref(), Some("docs/old.md"));
        assert_eq!(s.files[3].kind, ChangeKind::Conflicted);
        assert_eq!(s.files[4].kind, ChangeKind::Untracked);
    }

    #[test]
    fn detects_unborn_branch() {
        let s = parse("# branch.oid (initial)\0# branch.head main\0? a.txt\0");
        assert!(s.branch.unborn);
        assert!(s.branch.oid.is_none());
        assert_eq!(s.files.len(), 1);
    }
}
