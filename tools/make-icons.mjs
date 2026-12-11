// Makes every icon the app uses from the drawings in assets/logo/ (see assets/logo/README.md):
// the app icon in all sizes (src-tauri/icons/), and the three tray icons (green, amber, red for the status).
// Run it after changing a drawing: `node tools/make-icons.mjs`. It uses the Tauri CLI's icon command.
import { execFileSync } from 'node:child_process';
import { copyFileSync, mkdtempSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('..', import.meta.url));
const logo = join(root, 'assets', 'logo');
const icons = join(root, 'src-tauri', 'icons');
const work = mkdtempSync(join(tmpdir(), 'porchlight-icons-'));

/** The icon files the app and installer use (tauri.conf.json lists the ones the installer needs). */
const APP_ICONS = [
  '32x32.png',
  '64x64.png',
  '128x128.png',
  '128x128@2x.png',
  'icon.png',
  'icon.ico',
  'icon.icns',
  'Square30x30Logo.png',
  'Square44x44Logo.png',
  'Square71x71Logo.png',
  'Square89x89Logo.png',
  'Square107x107Logo.png',
  'Square142x142Logo.png',
  'Square150x150Logo.png',
  'Square284x284Logo.png',
  'Square310x310Logo.png',
  'StoreLogo.png',
];
const TRAY_SIZE = 64;

function tauriIcon(source, output, extra = []) {
  const cli = join(root, 'node_modules', '@tauri-apps', 'cli', 'tauri.js');
  execFileSync(process.execPath, [cli, 'icon', source, '-o', output, ...extra], { stdio: 'ignore' });
}

try {
  tauriIcon(join(logo, 'logo.svg'), join(work, 'app'));
  for (const file of APP_ICONS) copyFileSync(join(work, 'app', file), join(icons, file));
  tauriIcon(join(logo, 'logo.svg'), join(work, 'big'), ['--png', '1024']);
  copyFileSync(join(work, 'big', '1024x1024.png'), join(icons, 'app-1024.png'));
  for (const status of ['good', 'warn', 'bad']) {
    tauriIcon(join(logo, `tray-${status}.svg`), join(work, status), ['--png', String(TRAY_SIZE)]);
    copyFileSync(join(work, status, `${TRAY_SIZE}x${TRAY_SIZE}.png`), join(icons, `tray-${status}.png`));
  }
  console.log(`Icons written to ${icons}`);
} finally {
  rmSync(work, { recursive: true, force: true });
}
