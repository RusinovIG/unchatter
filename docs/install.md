# Install the macOS preview

Unchatter is an early preview. Test it with one key and a document that contains no sensitive information.

## Download and verify

1. Open [Unchatter releases](https://github.com/RusinovIG/unchatter/releases). If there is no published DMG yet, [build from source](../README.md#run-locally).
2. Download the universal DMG and `SHA256SUMS.txt` from the same release into one folder. For a test build from GitHub Actions, extract both files from the downloaded archive.
3. In Terminal, open that folder and run `shasum -a 256 -c SHA256SUMS.txt`. Only continue if the DMG reports **OK**. A checksum checks file integrity and cannot establish the publisher's identity.

## Install

1. Quit any running copy of Unchatter. Open the DMG and drag **Unchatter** into **Applications**. Eject the disk image.
2. Open **Applications → Unchatter**. The first builds are ad hoc signed and lack Apple notarization. If macOS blocks launch, leave system security settings in place and use a local source build or wait for a notarized release.
3. Select **Open Accessibility settings**. Enable Unchatter under **Privacy & Security → Accessibility** only if you are comfortable with [system-wide keyboard access](../PRIVACY.md). Reopen the app if needed.
4. Choose one problem key and select **Add key**. Start at 40 ms. Confirm **Active** and compare typing while active and paused. Increase the delay if accidental repeats persist. Decrease it if intentional double letters disappear.

## Using the menu bar

Closing the window keeps the app running. Use the keyboard icon to open settings, pause or quit. Opening Unchatter again also brings back settings. Enable **Launch at login** only after installing in a permanent location.

If the counter stays at zero, check that a key is configured, filtering is active and the correct app has permission. Avoid running multiple keyboard filters at once.

## Uninstall

Disable **Launch at login**, quit via the menu bar, revoke Accessibility access and move the application to the Trash. To clear saved delays, use Finder’s **Go → Go to Folder** to open `~/Library/Application Support/com.rusinovig.unchatter/` and remove `settings.json`.
