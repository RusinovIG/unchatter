# Install Unchatter on macOS

1. Download the **.dmg** file from [Unchatter releases](https://github.com/RusinovIG/unchatter/releases). The same file works on Apple Silicon and Intel Macs.
2. Open the disk image and drag **Unchatter** into **Applications**.
3. Eject the disk image and open **Unchatter** from **Applications**.

## Enable filtering

Unchatter needs Accessibility access to detect and block accidental repeats while you type in other apps. It processes key presses [locally on your Mac](../PRIVACY.md).

1. In Unchatter, select **Open Accessibility settings**.
2. Under **Privacy & Security → Accessibility**, turn on **Unchatter**. Reopen the app if prompted.
3. Select the key that repeats, set the delay to **40 ms**, then choose **Add key**. Check that the status says **Active**.

If accidental repeats still get through, increase the delay. If double letters disappear from words like “coffee”, decrease it.

## Find a delay with calibration

Select a key and choose **Calibrate**. For a key already being filtered, pause filtering first. Click the test field, tap once per second at least 12 times, then choose **Test double taps** and type five quick pairs. Leave a second between pairs. If a suggestion appears, select it and review the delay before clicking **Add key** or **Update**. Resume filtering if you paused it.

## Using the menu bar

Pause for 5, 15 or 60 minutes from settings or the menu bar, or pause until you resume. Sleep counts toward the timer. Quitting clears any pause.

Closing the window keeps the app running. Use the keyboard icon to open settings, pause or quit. Opening Unchatter again also brings back settings. Enable **Launch at login** only after installing in a permanent location.

If the counter stays at zero, check that a key is configured, filtering is active and the correct app has permission. Avoid running multiple keyboard filters at once.

## Update Unchatter

In builds with updates enabled, open settings and choose **Check for updates**. You can turn off automatic checks and still check manually. Choose **Install and restart** when you are ready. Stable versions receive stable updates. Preview versions can also receive newer releases at the same or a more stable stage.

If your copy has no updater, download a newer DMG, quit Unchatter and replace the app in Applications. Your key settings are stored separately.

## Uninstall

Disable **Launch at login**, quit via the menu bar, revoke Accessibility access and move the application to the Trash. To clear saved delays, use Finder’s **Go → Go to Folder** to open `~/Library/Application Support/com.rusinovig.unchatter/` and remove `settings.json`.
