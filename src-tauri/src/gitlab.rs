//! GitLab. For now only recognizes GitLab repos (the sidebar shows their icon); there is
//! no synchronization with GitLab yet.

/// Whether a remote URL is of a GitLab server: `gitlab.com` or a self-hosted one whose
/// host starts with `gitlab.` (e.g. `gitlab.company.com`). Accepts `https://host/…`,
/// `git@host:…` and `ssh://git@host/…`.
pub fn is_gitlab_url(url: &str) -> bool {
    let lower = url.trim().to_ascii_lowercase();
    let rest = lower
        .strip_prefix("https://")
        .or_else(|| lower.strip_prefix("http://"))
        .or_else(|| lower.strip_prefix("ssh://"))
        .unwrap_or(&lower);
    let rest = rest.split_once('@').map_or(rest, |(_, host)| host);
    let host = rest.split(['/', ':']).next().unwrap_or("");
    let has_path = rest.len() > host.len() + 1;
    has_path && (host == "gitlab.com" || host.starts_with("gitlab."))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_gitlab_urls() {
        assert!(is_gitlab_url("https://gitlab.com/org/avalon.git"));
        assert!(is_gitlab_url("git@gitlab.com:org/avalon.git"));
        assert!(is_gitlab_url("ssh://git@gitlab.company.com:2222/org/avalon.git"));
        assert!(is_gitlab_url("https://GitLab.company.com/group/sub/avalon"));
    }

    #[test]
    fn ignores_other_hosts() {
        assert!(!is_gitlab_url("https://github.com/org/avalon.git"));
        assert!(!is_gitlab_url("https://example.com/gitlab/avalon.git"));
        assert!(!is_gitlab_url("https://gitlab.com"));
        assert!(!is_gitlab_url(""));
    }
}
