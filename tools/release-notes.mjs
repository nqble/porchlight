// Prints one version's entry of CHANGELOG.md as its release notes: the text on GitHub, and what the app shows for a
// waiting update. Fails when the version has no entry, so nothing is released without notes. The entry's format is in
// docs/RELEASING.md; `npm test` checks it (src-tauri/src/release_notes.rs).
// Usage: `node tools/release-notes.mjs 1.1.0`.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

const version = process.argv[2];
const changelog = readFileSync(fileURLToPath(new URL('../CHANGELOG.md', import.meta.url)), 'utf8').replace(/\r/g, '');
const entry = changelog
  .split(/^## /m)
  .slice(1)
  .find((text) => text.startsWith(`v${version} — `));
if (!entry) {
  console.error(`CHANGELOG.md has no "## v${version} — a short title" entry. Write what changed first.`);
  process.exit(1);
}
const [title, ...body] = entry.split('\n');
const parts = [
  `**${title.trim()}**`,
  body.join('\n').trim(),
  'Your devices, history and settings are kept.',
  // the app stops reading here: someone who has it doesn't need to download anything
  '---',
  `**Download:** \`Porchlight_${version}_x64-setup.exe\` below, for Windows 10 and 11 (64-bit). You don't need the other ` +
    `files: they are for the app's own updates and for developers.`,
];
console.log(parts.join('\n\n'));
