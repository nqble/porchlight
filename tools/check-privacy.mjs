// Keeps the privacy promise checkable (PRIVACY.md): everything Porchlight learns stays on this PC, and only the code in
// src-tauri/src/network/ talks to the network. Fails when network code shows up anywhere else, or when the window's
// code reaches the network itself instead of asking the Rust side. Runs as part of `npm test`.
import { readdirSync, readFileSync, statSync } from 'node:fs';
import { join, relative, sep } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('..', import.meta.url));
const NETWORK_DIR = join(root, 'src-tauri', 'src', 'network') + sep;

/** Rust: what talking to the network looks like. Only files in src-tauri/src/network/ may do it. */
const RUST_NETWORK = [/\bureq\b/, /\breqwest\b/, /\bTcpStream\b/, /\bUdpSocket\b/, /\bsocket2\b/, /https?:\/\//];
/** The window: it gets everything through Tauri commands, never from the network directly. */
const UI_NETWORK = [
  /\bfetch\s*\(/,
  /\bXMLHttpRequest\b/,
  /\bWebSocket\b/,
  /\bsendBeacon\b/,
  /https?:\/\/(?!www\.w3\.org)/,
];

function* files(dir, extensions) {
  for (const name of readdirSync(dir)) {
    const path = join(dir, name);
    if (statSync(path).isDirectory()) yield* files(path, extensions);
    else if (extensions.some((ext) => name.endsWith(ext))) yield path;
  }
}

/** Lines that match a pattern, ignoring comments (a comment may name a website without visiting it). */
function offendingLines(path, patterns) {
  const found = [];
  readFileSync(path, 'utf8')
    .split('\n')
    .forEach((line, index) => {
      const code = line.replace(/\/\/.*$/, '');
      if (patterns.some((pattern) => pattern.test(code)))
        found.push(`${relative(root, path)}:${index + 1}: ${line.trim()}`);
    });
  return found;
}

const problems = [];
for (const path of files(join(root, 'src-tauri', 'src'), ['.rs'])) {
  if (!path.startsWith(NETWORK_DIR)) problems.push(...offendingLines(path, RUST_NETWORK));
}
for (const path of files(join(root, 'ui', 'src'), ['.ts', '.tsx'])) {
  problems.push(...offendingLines(path, UI_NETWORK));
}

if (problems.length) {
  console.error('Network code outside src-tauri/src/network/ (see PRIVACY.md):');
  for (const problem of problems) console.error(`  ${problem}`);
  process.exit(1);
}
console.log('Privacy check passed: only src-tauri/src/network/ talks to the network.');
