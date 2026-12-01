import { useEffect, useLayoutEffect, useRef, useState } from "react";
import type { KeyboardEvent, ReactNode } from "react";
import { createPortal } from "react-dom";

/** Viewport point where a context menu opens. */
export type ContextMenuPoint = { x: number; y: number };

/**
 * Own context menu, replacing the native one. Floats at `at` (moved inside the window if
 * it does not fit) and closes with Escape, a click outside, scrolling, resizing or when
 * the window loses the focus. `label` is its accessible name, already translated;
 * `children` are `ContextMenuItem`s. Up/Down move between them.
 */
export function ContextMenu({
  at,
  label,
  onClose,
  children,
}: {
  at: ContextMenuPoint;
  label: string;
  onClose: () => void;
  children: ReactNode;
}) {
  const ref = useRef<HTMLUListElement>(null);
  const [position, setPosition] = useState(at);

  useLayoutEffect(() => {
    const menu = ref.current;
    if (!menu) return;
    const { width, height } = menu.getBoundingClientRect();
    setPosition({
      x: Math.max(0, Math.min(at.x, window.innerWidth - width)),
      y: Math.max(0, Math.min(at.y, window.innerHeight - height)),
    });
    menu.querySelector<HTMLButtonElement>("button:not(:disabled)")?.focus();
  }, [at]);

  useEffect(() => {
    const outside = (event: Event) => {
      if (!ref.current?.contains(event.target as Node)) onClose();
    };
    const close = () => onClose();
    window.addEventListener("mousedown", outside, true);
    window.addEventListener("contextmenu", outside, true);
    window.addEventListener("scroll", close, true);
    window.addEventListener("resize", close);
    window.addEventListener("blur", close);
    return () => {
      window.removeEventListener("mousedown", outside, true);
      window.removeEventListener("contextmenu", outside, true);
      window.removeEventListener("scroll", close, true);
      window.removeEventListener("resize", close);
      window.removeEventListener("blur", close);
    };
  }, [onClose]);

  function keyDown(event: KeyboardEvent<HTMLUListElement>) {
    if (event.key === "Escape" || event.key === "Tab") {
      event.preventDefault();
      onClose();
      return;
    }
    if (event.key !== "ArrowDown" && event.key !== "ArrowUp") return;
    event.preventDefault();
    const items = [...(ref.current?.querySelectorAll<HTMLButtonElement>("button:not(:disabled)") ?? [])];
    if (items.length === 0) return;
    const current = items.indexOf(document.activeElement as HTMLButtonElement);
    const step = event.key === "ArrowDown" ? 1 : -1;
    items[(current + step + items.length) % items.length]?.focus();
  }

  return createPortal(
    <ul
      ref={ref}
      className="context-menu"
      role="menu"
      aria-label={label}
      style={{ left: position.x, top: position.y }}
      onKeyDown={keyDown}
      onContextMenu={(event) => event.preventDefault()}
    >
      {children}
    </ul>,
    document.body,
  );
}
