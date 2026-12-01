import Markdown from "react-markdown";
import remarkGfm from "remark-gfm";

const PLUGINS = [remarkGfm];

/**
 * Read-only rendering of a markdown text (GitHub flavour: tables, task lists…). Raw HTML
 * in the text is not rendered, so content from repos cannot inject markup.
 */
export function MarkdownView({ text }: { text: string }) {
  return (
    <div className="markdown-view">
      <Markdown remarkPlugins={PLUGINS} skipHtml>
        {text}
      </Markdown>
    </div>
  );
}
