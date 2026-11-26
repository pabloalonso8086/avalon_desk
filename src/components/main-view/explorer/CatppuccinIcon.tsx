import { icons as catppuccin } from "@iconify-json/catppuccin";

/** Default size of the set (16×16), used when an icon does not declare its own. */
const DEFAULT_SIZE = 16;

/** Body and size of an icon, following aliases (e.g. `maven` → `apache`). Falls back to `file`. */
function iconData(name: string) {
  const parent = catppuccin.aliases?.[name]?.parent;
  const icon = catppuccin.icons[name] ?? (parent ? catppuccin.icons[parent] : undefined) ?? catppuccin.icons.file;
  return {
    body: icon.body,
    width: icon.width ?? catppuccin.width ?? DEFAULT_SIZE,
    height: icon.height ?? catppuccin.height ?? DEFAULT_SIZE,
  };
}

/**
 * One icon of the Catppuccin set (file types and folders), chosen at run time by name.
 * The whole set is bundled (local SVG data, trusted), so any name can be shown.
 */
export function CatppuccinIcon({ name }: { name: string }) {
  const { body, width, height } = iconData(name);
  return (
    <svg
      className="icon icon--catppuccin"
      xmlns="http://www.w3.org/2000/svg"
      width="1em"
      height="1em"
      viewBox={`0 0 ${width} ${height}`}
      aria-hidden="true"
      dangerouslySetInnerHTML={{ __html: body }}
    />
  );
}
