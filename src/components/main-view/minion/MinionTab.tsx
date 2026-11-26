/** One tab of the minion. Receives already-translated text; it has no texts of its own. */
export function MinionTab({ label, active, onClick }: { label: string; active: boolean; onClick?: () => void }) {
  return (
    <button
      type="button"
      role="tab"
      aria-selected={active}
      className={active ? "minion-tab minion-tab--active" : "minion-tab"}
      onClick={onClick}
    >
      {label}
    </button>
  );
}
