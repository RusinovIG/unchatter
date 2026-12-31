# Unchatter privacy

This notice covers the macOS preview in this repository.

## Keyboard access

Unchatter uses Accessibility permission to intercept and suppress duplicate presses across applications. The listener starts only when permission is available, at least one key is configured and filtering is unpaused.

The native code reads physical key codes, press and release times, modifier flags and auto-repeat status. It keeps short-lived timing and press state for configured keys in memory. It does not record typed text, store a keystroke history, or send keyboard events to the settings window. The window receives an aggregate count of blocked presses for the current session.

Calibration measures only the selected physical key in the focused test field. The timing summary is discarded when you leave calibration. A suggested delay is saved only when you add or update the key.

## What stays on your Mac

- The app stores configured key codes and delays in `~/Library/Application Support/com.rusinovig.unchatter/settings.json`. These settings can reveal which keys you protect.
- The blocked count and pause state reset on quit. Optional key statistics show aggregate press and block counts per configured key in settings. They stay in memory and clear on reset, disabling tracking or quitting. Removing a key clears its row.
- If you enable **Launch at login**, the app registers a local login item. Disable it in settings before uninstalling.

The desktop app has no analytics, account, cloud sync or automatic crash reporting. It does not transmit your keyboard data or settings. GitHub hosts the source, downloads and issue tracker. Anything you post to a public issue is public. Omit private text and identifying details from reports and screenshots.

## Software updates

Updater-enabled builds contact GitHub at launch and every 24 hours while running. GitHub receives normal network request information such as your IP address. Version selection happens on your Mac. Checks do not send keys, statistics or typed text. Downloads require your approval. Turn off automatic checks in settings to check manually. The app remembers that choice with an `automatic-updates-off` file next to the key settings.

## Stop filtering and remove data

Pause from the keyboard menu to let all keys through. Quit Unchatter to end the process. Revoke its permission under **System Settings → Privacy & Security → Accessibility**. To erase saved key rules, remove each key in the app or delete the settings file above while Unchatter is closed.
