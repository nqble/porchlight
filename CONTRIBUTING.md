# Contributing

Thanks for wanting to help. Porchlight is a small project kept up in spare time, so a short issue before a big change
saves everyone work: say what you'd like to change and why, and wait for a yes before spending days on it.
Small fixes (a typo, a clear bug with a clear fix) can go straight to a pull request.

## Ways to help

- **Report a bug or an idea** as an [issue](https://github.com/nqble/porchlight/issues/new/choose). Replace device names,
  addresses and your Wi-Fi's name with made-up ones first.
- **Improve a help page** in [docs/alerts/](docs/alerts/README.md), above all if an alert had a reason the page doesn't
  mention. No code needed.
- **Try it on a different network:** other routers, mesh systems, and Windows in another language are where it is least
  tested.
- **Write code.** Read on.

## Set up

You need Windows 10 or 11, [Rust](https://rustup.rs) (stable, with the Microsoft C++ build tools its installer offers),
and [Node.js](https://nodejs.org) 22.18 or newer.

```
npm ci
npm run dev        # the app, with the window reloading as you edit
npm run vite       # only the window, in a browser, with a made-up network (docs/DEBUGGING.md)
```

## Before every pull request

```
npm test             # Rust tests, window tests and the privacy check
npm run lint         # clippy, with zero warnings
npm run check:types  # TypeScript
npm run check:format # formatting (fix it with: npm run format)
```

If you changed a command or a type the window uses, run `npm run bindings` to regenerate `ui/src/data/bindings.ts`.
If you changed what the window looks like, add a before and after screenshot to the pull request.

## How the code is laid out

[docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) is the map of every folder and file. [docs/decisions/](docs/decisions/)
explains choices already made (why there is no admin mode, why the window is destroyed on close...). The rules in
short:

- **Privacy first.** Only `src-tauri/src/network/` talks to the network, and nothing Porchlight learns leaves the PC
  ([PRIVACY.md](PRIVACY.md)). Anything new that reaches the internet starts off and is listed in PRIVACY.md.
- **Readable by a newcomer.** Plain, obvious code over clever code. Each file starts with a short comment saying what
  it is for. Comments explain why, not what.
- **Small files.** A new feature gets its own module; keep files under about 400 lines.
- **Light.** No timers or polling while nothing is happening, and the window stays fully destroyed when closed.
- **Plain words for users.** Every alert says what happened, why it matters and what to do, without jargon, and has a page
  in [docs/alerts/](docs/alerts/README.md).
- **No sample data from a real network.** The preview's sample home (`ui/src/data/sample-network.ts`) is made up.
  A dump of your own network belongs in `ui/dev/`, which git ignores.

## License

By contributing, you agree that your contribution is shared under the project's [MIT license](LICENSE).
Please follow the [code of conduct](CODE_OF_CONDUCT.md).
