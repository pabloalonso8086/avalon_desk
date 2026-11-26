import IconAccount from "~icons/codicon/account";

/**
 * Avatar of a GitHub account, from GitHub. While it is unknown (not checked yet, or the
 * check failed) it shows the codicon `account`. Decorative: the login is shown next to it.
 */
export function GithubAccountAvatar({ url }: { url: string | null }) {
  if (!url) {
    return (
      <span className="github-account-avatar github-account-avatar--empty" aria-hidden="true">
        <IconAccount className="github-account-avatar__icon" />
      </span>
    );
  }
  return <img className="github-account-avatar" src={url} alt="" aria-hidden="true" />;
}
