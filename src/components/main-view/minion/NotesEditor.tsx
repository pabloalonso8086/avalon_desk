import { useCallback, useEffect, useRef, useState } from "react";
import type { ChangeEvent } from "react";
import { useTranslation } from "~/i18n";
import type { ItemRef } from "~/lib/api/items";
import { openNote, saveNote } from "~/lib/api/notes";

/** Time without typing before the notes are saved (ms). */
const SAVE_DELAY = 600;

type LoadState = "loading" | "ready" | "error";

/**
 * Plain text editor of an item's notes file (Markdown, no preview). Opening it creates
 * the file if missing. It saves by itself when typing stops, when it loses the focus
 * and when it is closed. Mount it with `key` per item.
 */
export function NotesEditor({ item }: { item: ItemRef }) {
  const t = useTranslation("notesEditor");
  const [state, setState] = useState<LoadState>("loading");
  const [content, setContent] = useState("");
  const [saveError, setSaveError] = useState(false);
  const pending = useRef<string | null>(null);
  const timer = useRef<number | undefined>(undefined);
  const { kind, id } = item;

  useEffect(() => {
    let cancelled = false;
    openNote({ kind, id })
      .then((text) => {
        if (cancelled) return;
        setContent(text);
        setState("ready");
      })
      .catch(() => {
        if (!cancelled) setState("error");
      });
    return () => {
      cancelled = true;
    };
  }, [kind, id]);

  const flush = useCallback(() => {
    window.clearTimeout(timer.current);
    const text = pending.current;
    if (text === null) return;
    pending.current = null;
    saveNote({ kind, id }, text)
      .then(() => setSaveError(false))
      .catch(() => setSaveError(true));
  }, [kind, id]);

  // Saves what is left when the item changes or the view is destroyed.
  useEffect(() => flush, [flush]);

  function change(event: ChangeEvent<HTMLTextAreaElement>) {
    const text = event.target.value;
    setContent(text);
    pending.current = text;
    window.clearTimeout(timer.current);
    timer.current = window.setTimeout(flush, SAVE_DELAY);
  }

  if (state === "loading") return <p className="notes-editor__message">{t("loading")}</p>;
  if (state === "error") return <p className="notes-editor__message notes-editor__message--error">{t("loadError")}</p>;

  return (
    <div className="notes-editor">
      {saveError && <p className="notes-editor__message notes-editor__message--error">{t("saveError")}</p>}
      <textarea
        className="notes-editor__text"
        aria-label={t("label")}
        placeholder={t("placeholder")}
        spellCheck={false}
        value={content}
        onChange={change}
        onBlur={flush}
      />
    </div>
  );
}
