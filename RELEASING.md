# Testing and releasing Unchatter

The **Package macOS** workflow builds one DMG for Apple Silicon and Intel. It runs the checks, verifies the CPU architectures, signs a temporary copy ad hoc, verifies the disk image and writes SHA256SUMS.txt. This does not provide Apple Developer ID signing or notarization.

## Try a build without publishing

Once the workflow is on main, open **Actions → Package macOS → Run workflow**, select main and run it. Under **Artifacts**, download **Unchatter-macOS**. Unzip the download, then run `shasum -a 256 -c SHA256SUMS.txt` from the extracted directory.

No tag or GitHub Release is created. The artifact expires after one day. To remove it sooner, use the trash icon beside the artifact on the workflow run. People with read access to a public repository can download artifacts while available.

## Exercise the draft release path

A tag is publicly visible immediately, even when the release is a draft. Use a disposable tag that has never been used. For example, from a clean checkout of this repository:

```sh
git fetch origin main
git tag v0.1.0-test.1 origin/main
git push origin refs/tags/v0.1.0-test.1
```

Wait for the workflow, then inspect the draft under **Releases**. Download and verify both assets before deciding whether to publish. The workflow never publishes automatically.

### Clean up that test

Delete the test draft or release under **Releases**, then remove its tag under **Tags** if still present. Alternatively, with an authenticated GitHub CLI:

```sh
gh release delete v0.1.0-test.1 --cleanup-tag --repo RusinovIG/unchatter
```

If you created the local tag above, remove it too with `git tag -d v0.1.0-test.1`. If packaging failed before creating a draft, remove just the test tag via **Tags**. The workflow artifact has its own one-day retention. Deleting a release cannot recall copies already downloaded.

## Prepare a public build

- Review the changelog and test the packaged build on both architectures. Check permissions, intentional repeats, pause, recovery after wake, settings persistence and launch at login.
- Before general distribution, replace ad hoc signing with Developer ID signing and add notarization and stapling. Verify Gatekeeper acceptance on a clean Mac.
- Use a new version tag such as `v0.1.0-beta.1` or `v0.1.0`. Keep source versions consistent for stable releases. The tag overrides the Tauri version for this build only.
- Review generated notes and checksums. Tags with test, alpha, beta or rc suffixes create draft pre-releases. Publish manually only when ready.
