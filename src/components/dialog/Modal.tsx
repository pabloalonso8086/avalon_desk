import { useEffect, useId, useRef } from "react";
import type { ReactNode } from "react";

/**
 * Modal popup (native `<dialog>`): it is open while mounted. Escape calls `onClose`.
 * Clicking outside does not close it, so typed data is not lost by accident.
 * Receives already-translated texts.
 */
export function Modal({ title, onClose, children }: { title: string; onClose: () => void; children: ReactNode }) {
  const ref = useRef<HTMLDialogElement>(null);
  const titleId = useId();

  useEffect(() => {
    const dialog = ref.current;
    if (dialog && !dialog.open) dialog.showModal();
    return () => dialog?.close();
  }, []);

  return (
    <dialog
      ref={ref}
      className="modal"
      aria-labelledby={titleId}
      onCancel={(event) => {
        // A nested modal (rendered through a portal) propagates its cancel through the React tree.
        if (event.target !== event.currentTarget) return;
        event.preventDefault();
        onClose();
      }}
    >
      <h2 id={titleId} className="modal__title">
        {title}
      </h2>
      {children}
    </dialog>
  );
}
