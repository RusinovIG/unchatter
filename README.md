# Unchatter

Unchatter filters accidental double presses on macOS. Pick the keys that chatter and set a separate delay for each one.

**Alpha for macOS.** Filtering starts when you add your first key.

[Installation guide](docs/install.md) · [Privacy](PRIVACY.md) · [Changelog](CHANGELOG.md) · [Development](CONTRIBUTING.md)

| Keyboard view | Searchable list |
| --- | --- |
| ![Space and E configured in the light keyboard view](docs/images/keyboard.png) | ![Searching for Delete in the dark list view](docs/images/search.png) |

*Browser preview with example settings. Only the desktop app filters keyboard input.*

## Using Unchatter

1. Open Unchatter and select **Open Accessibility settings**. Enable the app under Privacy & Security → Accessibility. Some macOS versions may require reopening the app.
2. Click a key on the keyboard or search for it in **List**, then choose **Add key**. Start at 40 ms. Raise the delay if chatter persists, or lower it if deliberate double letters disappear. To edit a saved delay, select the key or its shortcut below the editor. Adjust the slider or enter a value, then choose **Update** or **Remove**.
3. Check that the status says **Active**. Close the window to keep filtering in the background. Use the keyboard icon in the menu bar to reopen settings, pause, resume or quit.

Choose **Launch at login** only from an installed build at a stable path. Login launches run in the background. Pause and the blocked-press counter last until the app quits. Removing every key stops the listener.

## Behavior and privacy

- Each configured physical key has a 1–250 ms window starting at the last accepted release. A new press inside that interval is suppressed along with its matching release. Held-key auto-repeat is preserved for accepted presses.
- Command, Control, Option and Fn shortcuts bypass filtering. Changing Shift state between presses also bypasses the delay.
- Key labels use US keyboard positions. The same rules apply to all connected keyboards. Modifier keys themselves are unsupported.
- macOS delivers system-wide key events to the native listener. It uses key codes, flags and event timestamps locally. Typed text and event histories are never stored. Only configured key codes and delays are written to `~/Library/Application Support/com.rusinovig.unchatter/settings.json`.
- If the listener is interrupted, Unchatter retries automatically. If it remains disconnected, check Accessibility permissions. Pausing always lets input through.

## Run locally

Install the Xcode Command Line Tools, Rust, Node.js 26 and pnpm. From the project directory, run

```sh
pnpm install --frozen-lockfile
pnpm tauri dev
```

If you use nvm, run `nvm use` before installing dependencies to select the Node.js version in `.nvmrc`.

## Development

See the [release checklist](RELEASING.md) for packaging and testing macOS builds.

The [Svelte 5 and TypeScript frontend](src/) uses Vite. [Tauri 2 and Rust](src-tauri/) provide the desktop window and native commands.

| Command | Purpose |
| --- | --- |
| `pnpm dev` | Try key settings in the browser without Rust. Preview changes are temporary. |
| `pnpm check` | Check Svelte components and TypeScript |
| `pnpm tauri build --debug --no-bundle` | Build a debug executable with the frontend included |
| `cargo test --manifest-path src-tauri/Cargo.toml` | Test filtering, pause behavior and local settings without capturing input |

## Acknowledgments

Unchatter is inspired by [Unshaky](https://github.com/aahung/Unshaky), created by [Xinhong Liu (@aahung)](https://github.com/aahung). Thanks to Xinhong and the Unshaky contributors for their work on filtering accidental double presses on MacBook butterfly keyboards.

## License

[MIT](LICENSE) © 2026 Igor Rusinov
