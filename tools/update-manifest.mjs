// Writes latest.json, the file the app's updater reads (tauri.conf.json → plugins.updater.endpoints): the newest
// version, its notes, and the installer's address and signature. The release workflow uploads it next to the installer,
// so `releases/latest/download/latest.json` always describes the newest published release.
// Usage: `node tools/update-manifest.mjs <version> <notes file> <installer .sig file> <output file>`.
import { readFileSync, writeFileSync } from 'node:fs';
import { basename } from 'node:path';

const REPO = 'nqble/porchlight';
const [version, notesFile, signatureFile, output] = process.argv.slice(2);
if (!version || !notesFile || !signatureFile || !output) {
  console.error('Usage: node tools/update-manifest.mjs <version> <notes file> <installer .sig file> <output file>');
  process.exit(1);
}
const installer = basename(signatureFile).replace(/\.sig$/, '');
if (!installer.includes(`_${version}_`)) {
  console.error(`${installer} is not the installer of version ${version}.`);
  process.exit(1);
}
const manifest = {
  version,
  notes: readFileSync(notesFile, 'utf8').trim(),
  pub_date: new Date().toISOString(),
  platforms: {
    'windows-x86_64': {
      signature: readFileSync(signatureFile, 'utf8').trim(),
      url: `https://github.com/${REPO}/releases/download/v${version}/${encodeURIComponent(installer)}`,
    },
  },
};
writeFileSync(output, JSON.stringify(manifest, null, 2) + '\n');
console.log(`${output}: version ${version}, installer ${installer}`);
