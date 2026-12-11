// Rebuilds src-tauri/resources/mac-prefixes.txt, the list that turns a device's hardware address into its maker
// ("Apple", "Sonos"...). The source is the IEEE's public registry of maker prefixes (MA-L, the 6-hex-digit ones),
// so the list can be shared under this project's license. Run it now and then: `node tools/update-makers.mjs`,
// or give it a copy of oui.csv you downloaded yourself: `node tools/update-makers.mjs path/to/oui.csv`.
import { readFile, writeFile } from 'node:fs/promises';
import { fileURLToPath } from 'node:url';

const SOURCE = 'https://standards-oui.ieee.org/oui/oui.csv';
const OUT = fileURLToPath(new URL('../src-tauri/resources/mac-prefixes.txt', import.meta.url));

/** Splits one CSV line, honoring quoted fields that contain commas or doubled quotes. */
function csvFields(line) {
  const fields = [];
  let field = '';
  let quoted = false;
  for (let i = 0; i < line.length; i++) {
    const c = line[i];
    if (quoted && c === '"' && line[i + 1] === '"') {
      field += '"';
      i++;
    } else if (c === '"') {
      quoted = !quoted;
    } else if (c === ',' && !quoted) {
      fields.push(field);
      field = '';
    } else {
      field += c;
    }
  }
  fields.push(field);
  return fields;
}

// Legal-form endings that only make the list longer: "Apple, Inc." becomes "Apple".
const LEGAL_FORM =
  /[,.]?\s+(inc|incorporated|corp|corporation|co|company|ltd|limited|llc|gmbh|ag|s\.?a|b\.?v|oy|ab|plc|pty|pte|kg|srl|s\.?r\.?l)\.?$/i;

/** One maker's name without repeated spaces and legal-form endings ("TP-LINK TECHNOLOGIES CO.,LTD." -> "TP-LINK TECHNOLOGIES"). */
function shortName(name) {
  let short = name.replace(/\s+/g, ' ').trim();
  for (let previous = ''; previous !== short;) {
    previous = short;
    short = short
      .replace(/[,.]?\s*co\.?,?\s*ltd\.?$/i, '')
      .replace(LEGAL_FORM, '')
      .trim();
  }
  return short || name.trim();
}

async function readSource(path) {
  if (path) return readFile(path, 'utf8');
  const response = await fetch(SOURCE, { headers: { 'User-Agent': 'porchlight-update-makers' } });
  if (!response.ok)
    throw new Error(`The IEEE registry answered ${response.status}; try again later or pass a saved oui.csv.`);
  return response.text();
}

const text = await readSource(process.argv[2]);
const makers = new Map();
for (const line of text.split(/\r?\n/).slice(1)) {
  const [registry, prefix, name] = csvFields(line);
  if (registry !== 'MA-L' || !/^[0-9A-F]{6}$/i.test(prefix ?? '')) continue;
  const clean = shortName(name);
  if (clean) makers.set(prefix.toUpperCase(), clean);
}
const lines = [...makers].sort(([a], [b]) => a.localeCompare(b)).map(([prefix, name]) => `${prefix} ${name}`);
const header = [
  '# Maker of each 6-hex-digit hardware address prefix (MA-L), from the IEEE registry:',
  `# ${SOURCE}`,
  '# Rebuilt by tools/update-makers.mjs. Format: PREFIX Maker name',
];
await writeFile(OUT, `${header.join('\n')}\n${lines.join('\n')}\n`);
console.log(`Wrote ${lines.length} makers to ${OUT}`);
