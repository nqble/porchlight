# Releasing

How a new version gets from `main` to the people using Porchlight. The app updates itself: once a day (Settings →
Updates) it reads `latest.json` from the newest **published** GitHub release, and when that names a higher version it
shows "Update ready" and sends one notification. Nothing installs until the user clicks **Update now**; then the
app downloads the installer (showing how many MB are done), checks its signature, installs it with no window or
prompt and opens again with the release notes.

## How updates stay genuine

Every installer is signed in the release workflow with the project's private update key (GitHub secret
`TAURI_SIGNING_PRIVATE_KEY`). The matching public key is built into the app (`plugins.updater.pubkey` in
`src-tauri/tauri.conf.json`), and the app refuses any download whose signature doesn't match. Someone who could change
the files on a release still couldn't push an update without the private key.

- The private key never goes in the repository. The maintainer keeps a copy offline (a password manager or backup).
- **If the key is lost,** installed copies can never update again: people would have to download the next version
  by hand. **If it leaks,** make a new key pair (`npx tauri signer generate`), put the new public key in
  tauri.conf.json and the new private key in the secret, and release; then tell users to install that version by hand.
- Normal builds (`npm run build`, CI) don't sign anything, so contributors need no key. Only `npm run build:release`
  (which adds `src-tauri/tauri.release.conf.json`) makes the signed update files.

## Steps

1. **Version and notes.** On a branch: `npm run version:set -- 1.1.0` (changes package.json, Cargo.toml and
   tauri.conf.json together), then write the version's entry in CHANGELOG.md, as described under
   [Release notes](#release-notes). `npm test` fails without one. Merge into `main`.
2. **Build.** GitHub → Actions → **Release** → Run workflow, and type the version to confirm. The workflow checks the
   version matches and has notes, runs the tests, builds and signs the installer, writes `latest.json`
   (`tools/update-manifest.mjs`) and creates a **draft** release with both files.
3. **Check the draft.** Download the installer from the draft and try it on a PC: installed over the previous version, it
   opens with the release notes. To change the notes, change CHANGELOG.md and run the workflow again (delete the draft
   first): they are also built into the app and written in `latest.json`.
4. **Publish.** Click Publish release. From then on, every running copy with "Check for updates" on finds it within a
   day; "Check now" in Settings finds it at once.

A bad release: publish a fixed, higher version. Users who already installed the bad one get the fix the same way.

## Release notes

Every release has its own entry in [CHANGELOG.md](../CHANGELOG.md), always in this shape. The app shows it once after an
update, and again from Settings, so write it for users: what changed for them, in plain words.

```markdown
## v1.1.0 — a short title

An optional sentence or two for a big release.

### ✨ New

- **What it is.** What someone can do with it now.
```

Use only these sections, in this order, and leave out the empty ones:

| Heading | For |
|---|---|
| `### ✨ New` | things you couldn't do before |
| `### 🛠 Improved` | things that work better |
| `### 🐛 Fixed` | bugs that are gone |
| `### ⚡ Performance — vX.Y.Z vs vA.B.C` | speed and memory, measured (the part after " — " is optional) |
| `### 🧰 Under the hood` | changes for developers |

- Each item is one line and starts with a bold summary. The app also understands `code`, nothing else.
- `tools/release-notes.mjs` adds the title, "Your devices, history and settings are kept" and which file to download, so
  leave those out. `node tools/release-notes.mjs 1.1.0` prints the text for GitHub.
- The list of sections is in `src-tauri/src/release_notes.rs`; a test there checks every entry of the changelog.

## Testing an update before a release

`npm run build:release` with the key in `TAURI_SIGNING_PRIVATE_KEY` builds the signed installer and its `.sig` file
locally, and `node tools/update-manifest.mjs <version> <notes file> <installer.sig> latest.json` writes the update file,
so both can be checked before anything is uploaded. Until a release is published (or while the repository is private),
GitHub answers the update check with "not found", and the app says no published version was found.
