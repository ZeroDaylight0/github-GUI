//! Starter files for a new repository: README, `.gitignore` and a license.
//!
//! `.gitignore` templates are bundled so they work offline. MIT is bundled too;
//! other licenses come from GitHub's public licenses API (the same texts GitHub
//! uses when it creates a repository), so they are always the official wording.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};

const OS_JUNK: &str = "# Operating system\n.DS_Store\nThumbs.db\ndesktop.ini\n";
const EDITORS: &str = "# Editors\n.idea/\n.vscode/*\n!.vscode/extensions.json\n*.swp\n";
const ENV: &str = "# Secrets\n.env\n.env.*\n!.env.example\n";

/// The bundled `.gitignore` kinds, with what each one ignores.
fn gitignore_body(kind: &str) -> Option<&'static str> {
    Some(match kind {
        "node" => {
            "# Node\nnode_modules/\ndist/\nbuild/\ncoverage/\n.cache/\n*.log\nnpm-debug.log*\nyarn-error.log*\n.pnpm-store/\n"
        }
        "python" => {
            "# Python\n__pycache__/\n*.py[cod]\n.venv/\nvenv/\nenv/\n*.egg-info/\ndist/\nbuild/\n.pytest_cache/\n.mypy_cache/\n.ipynb_checkpoints/\n"
        }
        "rust" => "# Rust\ntarget/\n**/*.rs.bk\n",
        "go" => "# Go\n/bin/\n*.exe\n*.test\n*.out\nvendor/\ngo.work.sum\n",
        "java" => "# Java\n*.class\n*.jar\n*.war\ntarget/\nbuild/\n.gradle/\nout/\n",
        "dotnet" => "# .NET\nbin/\nobj/\n*.user\n*.suo\n.vs/\nTestResults/\n*.nupkg\n",
        "cpp" => {
            "# C and C++\nbuild/\ncmake-build-*/\n*.o\n*.obj\n*.a\n*.lib\n*.so\n*.dll\n*.exe\n*.pdb\n"
        }
        "unity" => {
            "# Unity\n/[Ll]ibrary/\n/[Tt]emp/\n/[Oo]bj/\n/[Bb]uild/\n/[Bb]uilds/\n/[Ll]ogs/\n/[Uu]ser[Ss]ettings/\n*.csproj\n*.sln\n"
        }
        "web" => "# Web\nnode_modules/\ndist/\n.next/\n.nuxt/\n.svelte-kit/\n.output/\n*.log\n",
        "none" => "",
        _ => return None,
    })
}

/// Licenses offered in the interface, as SPDX ids.
const LICENSES: &[&str] = &[
    "mit",
    "apache-2.0",
    "gpl-3.0",
    "bsd-3-clause",
    "mpl-2.0",
    "unlicense",
];

const MIT: &str = "MIT License\n\nCopyright (c) [year] [fullname]\n\nPermission is hereby granted, free of charge, to any person obtaining a copy\nof this software and associated documentation files (the \"Software\"), to deal\nin the Software without restriction, including without limitation the rights\nto use, copy, modify, merge, publish, distribute, sublicense, and/or sell\ncopies of the Software, and to permit persons to whom the Software is\nfurnished to do so, subject to the following conditions:\n\nThe above copyright notice and this permission notice shall be included in all\ncopies or substantial portions of the Software.\n\nTHE SOFTWARE IS PROVIDED \"AS IS\", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR\nIMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,\nFITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE\nAUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER\nLIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,\nOUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE\nSOFTWARE.\n";

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StarterFiles {
    /// Project title for README.md; `None` skips the README.
    pub readme: Option<String>,
    pub description: Option<String>,
    /// One of the bundled kinds (`node`, `python`, …); `None` skips `.gitignore`.
    pub gitignore: Option<String>,
    /// SPDX id in lower case; `None` skips the license.
    pub license: Option<String>,
    /// Name for the copyright line of the license.
    pub author: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StarterResult {
    /// Files that were written.
    pub written: Vec<String>,
    /// Files that already existed and were left alone.
    pub skipped: Vec<String>,
}

pub fn readme_text(title: &str, description: Option<&str>) -> String {
    let mut s = format!("# {}\n", title.trim());
    if let Some(d) = description.map(str::trim).filter(|d| !d.is_empty()) {
        s.push('\n');
        s.push_str(d);
        s.push('\n');
    }
    s
}

pub fn gitignore_text(kind: &str) -> Result<String> {
    let body = gitignore_body(kind)
        .ok_or_else(|| Error::Other(format!("Unknown .gitignore template: {kind}")))?;
    let mut s = String::new();
    if !body.is_empty() {
        s.push_str(body);
        s.push('\n');
    }
    s.push_str(ENV);
    s.push('\n');
    s.push_str(EDITORS);
    s.push('\n');
    s.push_str(OS_JUNK);
    Ok(s)
}

fn fill_license(text: &str, author: &str, year: i32) -> String {
    text.replace("[year]", &year.to_string())
        .replace("[yyyy]", &year.to_string())
        .replace("[fullname]", author)
        .replace("[name of copyright owner]", author)
}

async fn license_text(id: &str) -> Result<String> {
    if !LICENSES.contains(&id) {
        return Err(Error::Other(format!("Unknown license: {id}")));
    }
    if id == "mit" {
        return Ok(MIT.to_string());
    }
    let url = format!("https://api.github.com/licenses/{id}");
    let resp = crate::net::client(20)?
        .get(&url)
        .header("Accept", "application/vnd.github+json")
        .send()
        .await
        .map_err(|e| {
            Error::Other(format!(
                "Could not download the license text ({e}). MIT works offline."
            ))
        })?;
    if !resp.status().is_success() {
        return Err(Error::Other(format!(
            "GitHub returned {} for the license text",
            resp.status()
        )));
    }
    let v: serde_json::Value = resp.json().await.map_err(|e| Error::Other(e.to_string()))?;
    v["body"]
        .as_str()
        .map(str::to_string)
        .ok_or_else(|| Error::Other("The license text was empty".into()))
}

fn current_year() -> i32 {
    // Days since 1970 → civil year (Howard Hinnant's algorithm), no date crate needed.
    let days = (std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
        / 86_400) as i64;
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + i64::from(month <= 2)) as i32
}

fn write_new(dir: &Path, name: &str, text: &str, out: &mut StarterResult) -> Result<()> {
    let p: PathBuf = dir.join(name);
    if p.exists() {
        out.skipped.push(name.to_string());
        return Ok(());
    }
    std::fs::write(&p, text)?;
    out.written.push(name.to_string());
    Ok(())
}

/// Writes the chosen starter files into the project folder. Existing files are never overwritten.
#[tauri::command]
pub async fn repo_starter_files(path: PathBuf, files: StarterFiles) -> Result<StarterResult> {
    let mut out = StarterResult {
        written: vec![],
        skipped: vec![],
    };
    // Download first, so nothing is written when the network fails.
    let license = match files.license.as_deref().filter(|l| !l.is_empty()) {
        Some(id) => {
            let author = files
                .author
                .as_deref()
                .map(str::trim)
                .filter(|a| !a.is_empty())
                .unwrap_or("The authors")
                .to_string();
            Some(fill_license(
                &license_text(id).await?,
                &author,
                current_year(),
            ))
        }
        None => None,
    };
    if let Some(title) = files.readme.as_deref().filter(|t| !t.trim().is_empty()) {
        write_new(
            &path,
            "README.md",
            &readme_text(title, files.description.as_deref()),
            &mut out,
        )?;
    }
    if let Some(kind) = files.gitignore.as_deref().filter(|k| !k.is_empty()) {
        write_new(&path, ".gitignore", &gitignore_text(kind)?, &mut out)?;
    }
    if let Some(text) = license {
        write_new(&path, "LICENSE", &text, &mut out)?;
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gitignore_has_secrets_and_kind() {
        let g = gitignore_text("node").unwrap();
        assert!(g.contains("node_modules/"));
        assert!(g.contains(".env\n"));
        assert!(g.contains("Thumbs.db"));
        assert!(gitignore_text("cobol").is_err());
    }

    #[test]
    fn mit_is_filled_in() {
        let t = fill_license(MIT, "dev-a", 2026);
        assert!(t.contains("Copyright (c) 2026 dev-a"));
        assert!(!t.contains('['));
    }

    #[test]
    fn year_is_sane() {
        let y = current_year();
        assert!((2024..2200).contains(&y));
    }

    #[test]
    fn readme_with_description() {
        assert_eq!(
            readme_text(" Shop ", Some("A store")),
            "# Shop\n\nA store\n"
        );
        assert_eq!(readme_text("Shop", Some("  ")), "# Shop\n");
    }

    #[test]
    fn existing_files_are_kept() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("README.md"), "mine").unwrap();
        let mut out = StarterResult {
            written: vec![],
            skipped: vec![],
        };
        write_new(dir.path(), "README.md", "new", &mut out).unwrap();
        write_new(dir.path(), ".gitignore", "x", &mut out).unwrap();
        assert_eq!(
            std::fs::read_to_string(dir.path().join("README.md")).unwrap(),
            "mine"
        );
        assert_eq!(out.skipped, vec!["README.md"]);
        assert_eq!(out.written, vec![".gitignore"]);
    }
}
