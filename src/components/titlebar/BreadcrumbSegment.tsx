import { ItemTypeIcon } from "~/components/items/ItemTypeIcon";
import type { ItemType } from "~/lib/api/items";

/** One part of the title bar location. The project has no type icon. Names are not translated. */
export function BreadcrumbSegment({
  name,
  type,
  current,
  onClick,
}: {
  name: string;
  type?: ItemType;
  current: boolean;
  onClick: () => void;
}) {
  return (
    <li className="location-breadcrumb__item">
      <button
        type="button"
        className="location-breadcrumb__segment"
        title={name}
        aria-current={current ? "location" : undefined}
        onClick={onClick}
      >
        {type && <ItemTypeIcon type={type} />}
        <span className="location-breadcrumb__name">{name}</span>
      </button>
    </li>
  );
}
