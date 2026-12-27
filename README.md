# Unchatter

Minimal Tauri 2 desktop shell with Svelte 5, TypeScript, Vite and Rust.
The desktop window reads its version from Rust. No keyboard events are captured.

Install Node.js, pnpm, Rust and macOS Command Line Tools, then run:

    pnpm install
    pnpm tauri dev

Use `pnpm dev` for the browser preview without Rust. Run `pnpm check` for
frontend type checks and `pnpm tauri build --debug --no-bundle` to compile
the desktop executable with the built frontend.
