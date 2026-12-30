# Changelog

## Unreleased — first macOS preview

- Filter accidental duplicate key presses with a separate 1–250 ms delay for each configured key.
- Select keys on a visual keyboard or search by name. Adjust a delay with the slider or enter a precise value.
- Pause, resume, inspect the session count and reopen settings from the keyboard icon in the menu bar.
- Save rules locally, retry interrupted listeners and optionally launch at login.

### Known limitations

- Labels follow US physical positions. All connected keyboards share the same rules. Modifier keys cannot be configured.
- A long delay can suppress intentional repeats. Begin with one key and test in a disposable document.
- Preview disk images use ad hoc signing. Apple has not notarized these builds and macOS may block them. Real-world testing on Intel and Apple Silicon is still in progress.
