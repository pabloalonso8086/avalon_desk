import { MarkdownView } from "~/components/markdown/MarkdownView";
import { splitFrontmatter } from "~/lib/api/specs";
import type { SpecFile as SpecFileData } from "~/lib/api/specs";

/**
 * One file of a Faro change: its path, its frontmatter (if any) as plain text and its
 * body rendered as markdown.
 */
export function SpecFile({ file }: { file: SpecFileData }) {
  const { frontmatter, body } = splitFrontmatter(file.content);
  return (
    <section className="spec-file">
      <h4 className="spec-file__path">{file.path}</h4>
      {frontmatter !== null && <pre className="spec-file__frontmatter">{frontmatter}</pre>}
      <MarkdownView text={body} />
    </section>
  );
}
