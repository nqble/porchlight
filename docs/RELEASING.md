# Releasing

How a new version gets from `main` to the people using Porchlight. The app updates itself: once a day (Settings →
Updates) it reads `latest.json` from the newest **published** GitHub release, and when that names a higher version it
shows "Update ready" and sends one notification. Nothing installs until the user clicks **Update now**; then the
app downloads the installer, checks its signature, installs it quietly and restarts.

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
   tauri.conf.json together), then rename the `## Unreleased` section of CHANGELOG.md to `## 1.1.0` (or write one).
   The notes become the GitHub release text and the "What's new" text in the app. Merge into `main`.
2. **Build.** GitHub → Actions → **Release** → Run workflow, and type the version to confirm. The workflow checks the
   version matches and has notes, runs the tests, builds and signs the installer, writes `latest.json`
   (`tools/update-manifest.mjs`) and creates a **draft** release with both files.
3. **Check the draft.** Download the installer from the draft and try it on a PC (an update over the previous version
   is the real test). Edit the notes if needed (also edit them in `latest.json` if you change what users should read).
4. **Publish.** Click Publish release. From then on, every running copy with "Check for updates" on finds it within a
   day; "Check now" in Settings finds it at once.

A bad release: publish a fixed, higher version. Users who already installed the bad one get the fix the same way.

## Testing an update before a release

`npm run build:release` with the key in `TAURI_SIGNING_PRIVATE_KEY` builds the signed installer and its `.sig` file
locally, and `node tools/update-manifest.mjs <version> <notes file> <installer.sig> latest.json` writes the update file,
so both can be checked before anything is uploaded. Until a release is published (or while the repository is private),
GitHub answers the update check with "not found", and the app says no published version was found.
