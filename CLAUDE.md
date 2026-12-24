# Porchlight: how we build it

Read this before changing anything. It is the standing brief for every contributor, human or Claude. When this file
and your habits disagree, this file wins. When it is unclear, ask (an issue, before anything big) instead of guessing.

**Where to look:** `docs/ARCHITECTURE.md` (how it works, map of every file), `docs/DEBUGGING.md`, `docs/decisions/`
(choices already made), `PRIVACY.md`, `CONTRIBUTING.md`.

## Commands

```
npm ci                 # once
npm run dev            # the app, with the window reloading as you edit
npm run vite           # only the window, in a browser, with a made-up network (http://localhost:1420)
npm test               # Rust tests, window tests (ui/tests/) and the privacy check
npm run lint           # clippy, warnings are errors
npm run check:types    # TypeScript
npm run check:format   # Prettier and rustfmt (fix with npm run format)
npm run bindings       # after changing a command or a shared type: regenerates ui/src/data/bindings.ts
npm run icons          # after changing a drawing in assets/logo/
npm run makers         # refreshes the device-maker list from the IEEE registry
npm run build          # the installer
npm run version:set -- 1.1.0   # before a release: the version everywhere (docs/RELEASING.md)
```

## 1. Principles, in priority order

1. **Privacy.** Nothing the app learns leaves the PC. Only `src-tauri/src/network/` talks to the network (`npm test`
   checks it). Anything new that reaches the internet starts off, says who it contacts, and is listed in PRIVACY.md.
2. **The connected network, never a particular one.** The app shows whatever network the PC is on, learned at run time.
   No real home's details (device names, hardware addresses, Wi-Fi names, public addresses) in code, tests, docs or
   screenshots: sample data is made up (decision 0006).
3. **Calm and correct alerts.** Each check learns what is normal before it alerts (decision 0005). A false alarm costs
   more trust than a missed oddity.
4. **Light.** No timers or polling while nothing is happening; the window is destroyed when closed (decision 0004);
   no admin rights and no extra tools (decision 0002).
5. **Plain words.** Every message says what happened, why it matters and what to do, for someone who is not a network
   expert.
6. **Home network only** (decision 0001): no checks of the PC itself beyond where its traffic goes (DNS, hosts file).

## 2. Wording in the window

The window should read lean: the data speaks, text only fills a gap. Before adding a line, check that it says
something nobody can see already.

- **No hint that repeats its title or value.** "Theme" needs no "Choose light or dark"; "Unchanged · Quad9" needs no
  "This is normal". A heading gets a note only when it adds a fact (a time, a count), never a description.
- **Say a thing once per screen.** "Everything stays on this PC", how often scans run, and what a check does live in
  one place (Settings or PRIVACY.md), not under every card.
- **No explainer paragraphs under cards.** If a result needs explaining, the result's own line says it; background
  belongs in the README.
- **Short:** a setting's description is one line (under about 60 characters, no full stop); an empty state is one
  sentence; a button is a verb and its object ("Test now", "Check now").
- **Alerts and notifications** keep the three parts from principle 5 (what happened, why it matters, what to do), each
  once and in one sentence where possible. Give one concrete action; "ask someone who knows networks" only when there
  is no action the reader can take.
- **Every alert has a help page:** `docs/alerts/<kind>.md`, opened by the "?" beside it (`npm test` fails without one).
  The window says it in a sentence; the page has the likely reasons, harmless first, and the steps.
- **Plain words over terms.** If a technical word is needed (DNS, UPnP), the title says what it means in practice.

## 3. Code shape

- **Formatting is automatic:** `npm run format` before every commit; CI rejects unformatted code.
- **Small files with one job.** Keep files under about 400 lines. Rust: `commands/` (what the window can ask),
  `checks/` (when to run a check and what its result means), `network/` (talking to the network), `store/` (the
  database). Window: `sections/` (one part of the window each), `components/` (shared pieces), `data/` (queries,
  types, formatting).
- **Short functions, early returns, descriptive names.** Name magic numbers as constants.
- **No dead code, no commented-out code, no duplicate helpers.** Search for an existing helper first.

## 4. Comments and docs

- **Each file starts with a short header:** what it is for, and where related code lives.
- **Explain why, not what.** Keep comments true when the code changes.
- **Written for everyone.** The repository speaks to users and contributors, never to one person or one setup. Working
  notes stay outside the repository.
- **Where a document goes:** reference docs in `docs/` (listed in `docs/README.md`), choices made in `docs/decisions/`,
  unsettled plans in `docs/proposals/` (with a Status line). No new markdown files elsewhere.
- **Keep docs true:** a change that makes README, `docs/`, PRIVACY.md or CHANGELOG.md wrong fixes them in the same
  commit.

## 5. Commits

- **Small, focused commits** in [Conventional Commits](https://www.conventionalcommits.org) style: `type(scope): summary`,
  lower case, under ~72 characters (`fix(scan): ...`, `feat(wifi): ...`, `docs: ...`).
- **No AI co-author or "Generated with" lines** in commits, pull requests or code.
- **Ask the maintainer before:** pushing to `main`, rewriting history, tags and releases (docs/RELEASING.md), changing repository settings,
  adding a dependency, or a big refactor.
