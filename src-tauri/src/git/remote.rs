//! Understands remote URLs: which host, owner and repository they point to.

use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteRepo {
    /// Web host, e.g. `github.com`.
    pub host: String,
    /// Owner path; for GitLab subgroups this can contain slashes (`group/sub`).
    pub owner: String,
    pub name: String,
    /// The remote uses HTTPS (token auth works), as opposed to SSH.
    pub https: bool,
}

impl RemoteRepo {
    pub fn web_url(&self) -> String {
        format!("https://{}/{}/{}", self.host, self.owner, self.name)
    }
}

/// Parses `https://host/owner/repo(.git)`, `git@host:owner/repo.git` and
/// `ssh://git@host[:port]/owner/repo.git`.
pub fn parse(url: &str) -> Option<RemoteRepo> {
    let url = url.trim();
    let (host, path, https) = if let Some(rest) = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))
    {
        let (auth_host, path) = rest.split_once('/')?;
        let host = auth_host.rsplit('@').next()?;
        (host.to_string(), path, true)
    } else if let Some(rest) = url.strip_prefix("ssh://") {
        let (auth_host, path) = rest.split_once('/')?;
        let host = auth_host.rsplit('@').next()?;
        let host = host.split(':').next()?;
        (host.to_string(), path, false)
    } else if let Some((left, path)) = url.split_once(':') {
        // scp-like syntax: user@host:owner/repo.git
        if left.contains('/') || left.len() < 2 {
            return None;
        }
        let host = left.rsplit('@').next()?;
        (host.to_string(), path, false)
    } else {
        return None;
    };
    let path = path.trim_matches('/');
    let path = path.strip_suffix(".git").unwrap_or(path);
    let (owner, name) = path.rsplit_once('/')?;
    if host.is_empty() || owner.is_empty() || name.is_empty() {
        return None;
    }
    Some(RemoteRepo {
        host: host.to_ascii_lowercase(),
        owner: owner.to_string(),
        name: name.to_string(),
        https,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_common_remote_urls() {
        let r = parse("https://github.com/acme/shop-api.git").unwrap();
        assert_eq!(
            (r.host.as_str(), r.owner.as_str(), r.name.as_str(), r.https),
            ("github.com", "acme", "shop-api", true)
        );
        assert_eq!(r.web_url(), "https://github.com/acme/shop-api");

        let r = parse("git@github.com:acme/shop-api.git").unwrap();
        assert_eq!((r.owner.as_str(), r.https), ("acme", false));

        let r = parse("ssh://git@gitlab.corp:2222/group/sub/app.git").unwrap();
        assert_eq!(
            (r.host.as_str(), r.owner.as_str(), r.name.as_str()),
            ("gitlab.corp", "group/sub", "app")
        );

        let r = parse("https://user@GitHub.com/acme/x/").unwrap();
        assert_eq!((r.host.as_str(), r.name.as_str()), ("github.com", "x"));

        assert!(parse("C:\\repos\\local").is_none());
        assert!(parse("/srv/git/repo.git").is_none());
        assert!(parse("https://github.com/").is_none());
    }
}
