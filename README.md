# Unchatter

Unchatter is a macOS utility in development for reducing keyboard chatter, where a single press registers as two or more keystrokes.

**Project status:** The desktop window displays the app version reported by Rust. Unchatter does not yet capture or filter keyboard events.

## Run locally

Install the Xcode Command Line Tools, Rust, Node.js 26 and pnpm. From the project directory, run

```sh
pnpm install
pnpm tauri dev
```

If you use nvm, run `nvm use` before installing dependencies to select the Node.js version in `.nvmrc`.

## Development

The [Svelte 5 and TypeScript frontend](src/) uses Vite. [Tauri 2 and Rust](src-tauri/) provide the desktop window and native commands.

| Command | Purpose |
| --- | --- |
| `pnpm dev` | Preview the interface in a browser without Rust |
| `pnpm check` | Check Svelte components and TypeScript |
| `pnpm tauri build --debug --no-bundle` | Build a debug executable with the frontend included |

## Acknowledgments

Unchatter is inspired by [Unshaky](https://github.com/aahung/Unshaky), created by [Xinhong Liu (@aahung)](https://github.com/aahung). Thanks to Xinhong and the Unshaky contributors for their work on filtering accidental double presses on MacBook butterfly keyboards.

## License

[MIT](LICENSE) © 2026 Igor Rusinov
