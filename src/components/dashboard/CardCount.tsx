import type { ComponentType, CSSProperties, SVGProps } from "react";

/**
 * Card with a count: the icon and the name on the first line and, on the second, the value
 * aligned to the right. Thin border and a light inner padding, no outer margin. Sizes and
 * colors come from CSS variables (`.card-count` in the global styles); `color` (icon and
 * name) and `valueColor`, if given, override the theme colors. Receives already-translated
 * text.
 */
export function CardCount({
  icon: Icon,
  name,
  color,
  value,
  valueColor,
}: {
  icon: ComponentType<SVGProps<SVGSVGElement>>;
  name: string;
  /** Any CSS color, e.g. `var(--theme-color-item-epic)`. */
  color?: string;
  value: number | string;
  valueColor?: string;
}) {
  const style = {
    ...(color ? { "--card-count-label-color": color } : {}),
    ...(valueColor ? { "--card-count-value-color": valueColor } : {}),
  } as CSSProperties;

  return (
    <div className="card-count" style={style}>
      <div className="card-count__label">
        <Icon className="card-count__icon" aria-hidden="true" />
        <span className="card-count__name">{name}</span>
      </div>
      <div className="card-count__value">{value}</div>
    </div>
  );
}
