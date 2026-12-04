import type { MouseEvent } from "react";
import type { ContextMenuPoint } from "~/components/context-menu/ContextMenu";

/**
 * Where a context menu opens: at the pointer or, when opened from the keyboard (there is
 * no pointer), below the element.
 */
export function menuPoint(event: MouseEvent<HTMLElement>): ContextMenuPoint {
  if (event.clientX === 0 && event.clientY === 0) {
    const box = event.currentTarget.getBoundingClientRect();
    return { x: box.left, y: box.bottom };
  }
  return { x: event.clientX, y: event.clientY };
}
