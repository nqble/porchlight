// Sets the app's version in the three places that hold it (package.json, src-tauri/Cargo.toml,
// src-tauri/tauri.conf.json), which must always agree: the updater offers a release when its version is higher than
// the installed one. Usage: `npm run version:set -- 1.1.0`. The release steps are in docs/RELEASING.md.
import { readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('..', import.meta.url));
const version = process.argv[2];
if (!/^\d+\.\d+\.\d+$/.test(version ?? '')) {
  console.error('Give the new version as three numbers, for example: npm run version:set -- 1.1.0');
  process.exit(1);
}

function edit(file, change) {
  const path = join(root, file);
  const before = readFileSync(path, 'utf8');
  const after = change(before);
  if (after === before) throw new Error(`The version in ${file} was not found or is already ${version}`);
  writeFileSync(path, after);
}

const jsonVersion = (text) => text.replace(/("version":\s*")[^"]+(")/, `$1${version}$2`);
edit('package.json', jsonVersion);
edit('src-tauri/tauri.conf.json', jsonVersion);
edit('src-tauri/Cargo.toml', (text) => text.replace(/^(version = ")[^"]+(")/m, `$1${version}$2`));
console.log(`Version set to ${version}. Add a "## v${version} — a short title" entry to CHANGELOG.md, then commit.`);
