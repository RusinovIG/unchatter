# Testing and releasing Unchatter

The **Package macOS** workflow builds one DMG for Apple Silicon and Intel. It runs the checks, verifies the CPU architectures, signs a temporary copy ad hoc, verifies the disk image and writes SHA256SUMS.txt. This does not provide Apple Developer ID signing or notarization.

## Try a build without publishing

Open **Actions → Package macOS → Run workflow**, select main and run it. Under **Artifacts**, download **Unchatter-macOS**. Unzip the download, then run `shasum -a 256 -c SHA256SUMS.txt` from the extracted directory.

No tag or GitHub Release is created. The artifact expires after one day. To remove it sooner, use the trash icon beside the artifact on the workflow run. People with read access to a public repository can download artifacts while available.

## Exercise the draft release path

A tag is publicly visible immediately, even when the release is a draft. Use a disposable tag that has never been used. For example, from a clean checkout of this repository:

```sh
git fetch origin main
git tag v0.1.0-test.2 origin/main
git push origin refs/tags/v0.1.0-test.2
```

Wait for the workflow, then inspect the draft under **Releases**. Download all assets into one directory and run `shasum -a 256 -c SHA256SUMS.txt`. Leave test drafts unpublished. The workflow never publishes automatically.

### Clean up that test

Delete the test draft or release under **Releases**, then remove its tag under **Tags** if still present. Alternatively, with an authenticated GitHub CLI:

```sh
gh release delete v0.1.0-test.2 --cleanup-tag --repo RusinovIG/unchatter
```

If you created the local tag above, remove it too with `git tag -d v0.1.0-test.2`. If packaging failed before creating a draft, remove just the test tag via **Tags**. The workflow artifact has its own one-day retention. Deleting a release cannot recall copies already downloaded.

## Configure signed updates once

Generate a password-protected key outside the repository on a trusted Mac. Back up the key and password securely. Losing the key prevents updates to installed copies.

```sh
mkdir -p ~/.tauri
pnpm tauri signer generate -w ~/.tauri/unchatter.key
```

Under **Settings → Secrets and variables → Actions**, add the following values. Copy the file contents, without paths or extra quotes.

| Type | Name | Value |
| --- | --- | --- |
| Variable | `UNCHATTER_UPDATE_PUBLIC_KEY` | Contents of `~/.tauri/unchatter.key.pub` |
| Secret | `TAURI_SIGNING_PRIVATE_KEY` | Contents of `~/.tauri/unchatter.key` |
| Secret | `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` | Key password |

Protect release tags and restrict who can push them. The workflow supplies private credentials only to the signing step for non-test tags. A missing or mismatched key stops those releases before drafting. Pull request packaging and test tags use disposable keys. Manual workflow builds omit the updater archive.

The universal archive contains the same signed app as the DMG. The workflow binds the signature to the tag version, verifies it against the public key and creates `latest.json` for both architectures. Tauri checks the signed version and package before installation. This key is independent of Apple code signing.

To test a real upgrade, install an earlier updater-enabled alpha in Applications. Publish a newer approved alpha and choose **Check for updates**. Confirm that installation requires a click, that the app restarts on the new version, and that rules, Accessibility access and launch at login still work. Test offline behavior and a disabled automatic check. Older builds without the updater need a one-time manual installation.

## Prepare a public build

- Review the changelog and test the packaged build on both architectures. Check permissions, intentional repeats, pause, recovery after wake, settings persistence and launch at login.
- Before general distribution, replace ad hoc signing with Developer ID signing and add notarization and stapling. Verify Gatekeeper acceptance on a clean Mac.
- Use a new version tag such as `v0.1.0-beta.1` or `v0.1.0`. Keep source versions consistent for stable releases. The tag overrides the Tauri version for this build only.
- Review generated notes and checksums. Tags with test, alpha, beta or rc suffixes create draft pre-releases. Publish manually only when ready.
