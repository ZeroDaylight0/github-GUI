use std::path::Path;

use super::runner::run;
use crate::error::Result;

/// Every file git knows about or would pick up: tracked files plus untracked
/// files that are not ignored. Used to show the whole project, not only changes.
pub fn list(repo: &Path) -> Result<Vec<String>> {
    let out = run(
        repo,
        &[
            "ls-files",
            "-z",
            "--cached",
            "--others",
            "--exclude-standard",
        ],
    )?;
    let mut files: Vec<String> = out
        .split('\0')
        .filter(|p| !p.is_empty())
        .map(str::to_string)
        .collect();
    files.sort();
    files.dedup();
    Ok(files)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn lists_tracked_and_untracked_but_not_ignored() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path();
        run(p, &["init", "-b", "main"]).unwrap();
        fs::write(p.join(".gitignore"), "secret.txt\n").unwrap();
        fs::write(p.join("a.txt"), "a").unwrap();
        fs::write(p.join("secret.txt"), "s").unwrap();
        run(p, &["add", "a.txt"]).unwrap();
        fs::create_dir(p.join("src")).unwrap();
        fs::write(p.join("src/new.rs"), "n").unwrap();

        let files = list(p).unwrap();
        assert_eq!(files, vec![".gitignore", "a.txt", "src/new.rs"]);
    }
}
