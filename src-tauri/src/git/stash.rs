use std::path::Path;

use serde::Serialize;

use super::runner::run;
use crate::error::Result;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Stash {
    /// Reference such as `stash@{0}`.
    pub name: String,
    pub message: String,
    pub time: i64,
}

pub fn list(repo: &Path) -> Result<Vec<Stash>> {
    let out = run(repo, &["stash", "list", "--format=%gd%x1f%s%x1f%ct"])?;
    Ok(out
        .lines()
        .filter_map(|line| {
            let mut f = line.split('\u{1f}');
            Some(Stash {
                name: f.next()?.to_string(),
                message: f.next()?.to_string(),
                time: f.next()?.parse().unwrap_or(0),
            })
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn lists_stashes() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path();
        run(p, &["init", "-b", "main"]).unwrap();
        run(p, &["config", "user.name", "T"]).unwrap();
        run(p, &["config", "user.email", "t@x"]).unwrap();
        fs::write(p.join("a"), "1").unwrap();
        run(p, &["add", "."]).unwrap();
        run(p, &["commit", "-m", "init"]).unwrap();
        assert!(list(p).unwrap().is_empty());
        fs::write(p.join("a"), "2").unwrap();
        run(p, &["stash", "push", "-m", "wip tests"]).unwrap();
        let s = list(p).unwrap();
        assert_eq!(s.len(), 1);
        assert_eq!(s[0].name, "stash@{0}");
        assert!(s[0].message.contains("wip tests"));
    }
}
