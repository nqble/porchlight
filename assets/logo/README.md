# Logo

The drawings every icon of the app is made from. Edit these, then run `npm run icons` (tools/make-icons.mjs), which
writes all the app icon sizes and the three tray icons to `src-tauri/icons/`. Never edit those PNG files by hand.

| File | What it is |
|---|---|
| `logo.svg` | The app icon and logo: a house at night, its door lit. Also drawn inline in the window's header (`ui/src/components/logo.tsx`; change both together). |
| `tray-good.svg` | Tray icon, all good: the house in green. |
| `tray-warn.svg` | Tray icon, something to look at (a new device): the house in amber. |
| `tray-bad.svg` | Tray icon, a security alert is open: the house in red. |

The tray icons use the same house shape so they read as one family at 16 pixels, and the status colors of the window
(`--color-good`, `--color-bad` in `ui/src/style.css`; the tray's amber is a little darker so it reads on a light taskbar). Why the logo looks the way it does: [docs/proposals/brand.md](../../docs/proposals/brand.md).
