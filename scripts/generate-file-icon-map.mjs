// Generates src/lib/file-icons/catppuccin-map.json: which Catppuccin icon goes with each
// file name, file extension and folder name. The associations come from the official repo
// (https://github.com/catppuccin/vscode-icons, MIT); the icons from @iconify-json/catppuccin.
// Only icons present in the installed icon set are kept.
// Run again after updating @iconify-json/catppuccin: `node scripts/generate-file-icon-map.mjs`.
//
// The downloaded files are TypeScript; their object literal is converted to JSON and parsed
// as data (nothing downloaded is executed).

import fs from "node:fs";

const SOURCE = "https://raw.githubusercontent.com/catppuccin/vscode-icons/main/src/defaults";
const ICONS = new URL("../node_modules/@iconify-json/catppuccin/icons.json", import.meta.url);
const OUT = new URL("../src/lib/file-icons/catppuccin-map.json", import.meta.url);

/** Downloads a defaults file and parses the object literal assigned to `variable`. */
async function loadDefaults(file, variable) {
  const response = await fetch(`${SOURCE}/${file}`);
  if (!response.ok) throw new Error(`${file}: HTTP ${response.status}`);
  const source = await response.text();
  const start = source.indexOf(`const ${variable}`);
  const end = source.indexOf("\nconst {", start);
  if (start < 0 || end < 0) throw new Error(`${file}: unexpected format`);
  const json = source
    .slice(source.indexOf("{", start), end)
    .replace(/^\s*\/\/.*$/gm, "") // line comments
    .replace(/'((?:[^'\\]|\\.)*)'/g, (_, text) => JSON.stringify(text.replace(/\\'/g, "'"))) // quotes
    .replace(/^(\s*)([A-Za-z_$][\w$]*):/gm, '$1"$2":') // unquoted keys
    .replace(/,(\s*[}\]])/g, "$1"); // trailing commas
  return JSON.parse(json);
}

const icons = JSON.parse(fs.readFileSync(ICONS, "utf8"));
/** Name of the icon in the set (some use `_` in the repo and `-` in Iconify), or null. */
function iconName(name) {
  for (const candidate of [name, name.replaceAll("_", "-")]) {
    if (candidate in icons.icons || candidate in (icons.aliases ?? {})) return candidate;
  }
  return null;
}

const fileIcons = await loadDefaults("fileIcons.ts", "fileIcons");
const folderIcons = await loadDefaults("folderIcons.ts", "folderIcons");

const fileNames = {};
const fileExtensions = {};
const folderNames = {};
const skipped = [];

for (const [name, association] of Object.entries(fileIcons)) {
  const icon = iconName(name);
  if (!icon) {
    skipped.push(name);
    continue;
  }
  for (const fileName of association.fileNames ?? []) fileNames[fileName.toLowerCase()] = icon;
  for (const extension of association.fileExtensions ?? []) fileExtensions[extension.toLowerCase()] = icon;
}
// Associated only by VS Code language id in the repo.
fileExtensions.diff ??= "diff";
fileExtensions.patch ??= "diff";

for (const [name, association] of Object.entries(folderIcons)) {
  const icon = iconName(`folder-${name}`);
  if (!icon || !iconName(`${icon}-open`)) {
    skipped.push(`folder-${name}`);
    continue;
  }
  for (const folderName of association.folderNames ?? []) folderNames[folderName.toLowerCase()] = icon;
}

fs.writeFileSync(OUT, `${JSON.stringify({ fileNames, fileExtensions, folderNames }, null, 2)}\n`);
console.log(
  `fileNames: ${Object.keys(fileNames).length}, fileExtensions: ${Object.keys(fileExtensions).length}, ` +
    `folderNames: ${Object.keys(folderNames).length}, skipped: ${skipped.join(", ") || "none"}`,
);
