# Brand

**Status: proposal, awaiting the maintainer's review.** The name, the logo and the colors below are a first choice,
made so the app has one look from the start. Anything here can change before the first public release; if it does,
`assets/logo/`, `npm run icons`, `ui/src/components/logo.tsx` and the brand tokens in `ui/src/style.css` change with it.

## Name

**Porchlight.** A porch light is the small, steady light by the front door that shows who is coming and going, and
stays on without anyone thinking about it. That is the app: it sits in the tray, notices who arrives on the home
network, and only asks for attention when something is off. The name is plain English, easy to say and spell, and says
"home" without saying "security", which keeps the tone calm instead of alarming.

Checked before choosing it: no home-network monitoring project on GitHub was found under this name. Check again
(GitHub, the Microsoft Store, trademarks) before the first public release.

## Logo

![Porchlight logo](../../assets/logo/logo.svg)

A house outline at night, its door lit warm amber, with a soft glow spreading from the door. Built for small sizes
first: a 16-pixel tray icon and a 32-pixel taskbar icon must still read as "a house with a light on".

- **Shape:** a rounded square (the Windows 11 app icon shape), a simple house in a thick, round-cornered line, an arched
  door. No small detail (windows, chimney, Wi-Fi waves) that would disappear at 16 pixels.
- **Tray icons:** the same house, filled with the status color (green, amber, red) and outlined in white so it shows on
  light and dark taskbars. The door stays lit white: the color carries the status, the shape stays the same.

## Colors

| Role | Color | Where |
|---|---|---|
| Night (brand) | indigo, `#312e81` → `#1e1b4b` | the logo's background; in the window, the one accent color (`--color-brand-*`, the Tailwind indigo scale): buttons, selected tabs, links, the device bars |
| Porch light | amber `#fbbf24` | the logo's door and glow only, never in the window, where amber means "warning" |
| House | `#e0e7ff` (indigo-100) | the logo's outline |
| Status | green `#0aac23`, amber `#fbb315`, red `#dc3c3d` | alerts, dots and the tray; always with an icon and a word, never color alone |

Indigo instead of the usual blue: it reads as "night" next to the amber light, keeps the calm of blue, and sets the app
apart from the many blue network tools. The busy-hours heatmap keeps its own blue ramp (`--color-seq-*`), picked for
being readable by people with color blindness.

## Type

The Windows system fonts: Segoe UI Variable (Display for headings, Text for everything else). The app should feel
like part of Windows, and there is nothing to download.

## Open questions for the review

- Keep the name, or pick another (the identifier `io.github.nqble.porchlight` and the data folder follow the name).
- Keep indigo as the accent, or go back to blue.
- The logo: the glow behind the door is soft at large sizes and disappears at small ones; keep it, or drop it for a
  flatter look.
