// Prints one version's section of CHANGELOG.md (without its heading): the release notes on GitHub and the "What's new"
// text in the app's update panel. Fails when the version has no section, so nothing is released without notes.
// Usage: `node tools/changelog-section.mjs 1.1.0`.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

const version = process.argv[2];
const changelog = readFileSync(fileURLToPath(new URL('../CHANGELOG.md', import.meta.url)), 'utf8');
const lines = changelog.split('\n');
const start = lines.findIndex((line) => new RegExp(`^## \\[?${version.replace(/\./g, '\\.')}\\]?(\\s|$)`).test(line));
if (start < 0) {
  console.error(`CHANGELOG.md has no "## ${version}" section. Write what changed first.`);
  process.exit(1);
}
const end = lines.findIndex((line, index) => index > start && line.startsWith('## '));
const section = lines
  .slice(start + 1, end < 0 ? undefined : end)
  .join('\n')
  .trim();
if (!section) {
  console.error(`The "## ${version}" section of CHANGELOG.md is empty.`);
  process.exit(1);
}
console.log(section);
