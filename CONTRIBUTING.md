# Developing Unchatter

Use macOS with Xcode Command Line Tools, Node 26 (see `.nvmrc`), pnpm 12.29.0 and stable Rust with Clippy and rustfmt.

1. Run `pnpm install --frozen-lockfile` and `pnpm run prepare` to enable the repository's pre-commit hook.
2. Run `pnpm tauri dev` for the desktop app or `pnpm dev` for a browser preview.
3. Run `pnpm verify` before pushing. For the same desktop build as CI, also run `pnpm tauri build --debug --no-bundle`.

The hook checks staged frontend and Rust files with lint-staged. Use `pnpm format` and `cargo fmt --manifest-path src-tauri/Cargo.toml` to format manually.

- `pnpm check:web` runs ESLint, Prettier, Svelte diagnostics, Vitest and the Vite build.
- `pnpm check:rust` checks rustfmt, runs Clippy with warnings as errors and runs native tests.
- `pnpm test` runs frontend tests under jsdom. Mock Tauri commands in component tests.

GitHub Actions runs on macOS for every pull request (including stacked branches) and pushes to main. Tests must not require Accessibility permission or real keyboard input.
