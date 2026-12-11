import type { ReactNode } from "react";

/** Line of the dashboard: lays its cards out horizontally, one next to the other. */
export function CardRow({ children }: { children: ReactNode }) {
  return <div className="card-row">{children}</div>;
}
