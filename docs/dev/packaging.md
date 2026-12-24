# Package a release

The plugin and the program are released together. The plugin names one exact version and its checksums, and downloads nothing else.

## Publish

Start the **Release** workflow on GitHub, or from a terminal:

```sh
gh workflow run release.yml -f raise=patch
```

It runs all tests, raises the version (`patch`, `minor`, or `major`), builds an archive for each of six targets (macOS, Windows, and Linux, on x86_64 and ARM), installs from them once, and publishes. The archives go first and `main` last, because people get the new plugin from `main` and it looks for its archives at once. At the end, the workflow installs the published plugin on all six systems. With `-f publish=false` it only builds the archives, and you find them in the run.

Codex asks every user to trust the hooks again after a release, because the plugin's files have changed. Release several changes together.

The archives also hold the licenses of all libraries. The build stops if a license is missing or if the program names the home folder of the computer that built it.

The program is not signed with a developer certificate. The plugin fetches it itself and checks its checksum, so macOS and Windows do not hold it back; an archive downloaded with a browser would be blocked at first.

## Build it yourself

```sh
scripts/raise-version.sh patch
scripts/build.sh aarch64-apple-darwin # once per target
scripts/pin.sh
```

The first raises the version in all files. The second writes an archive to `release-out/`: on a Mac for macOS and Linux, on Windows, in Git Bash, for Windows. The third writes their address and checksums to `plugins/agent-lamp/release.conf`. Do not commit these for a release: the workflow does the same again.

## Try the download without publishing

`AGENT_LAMP_RELEASE_URL` points the plugin at another place. The checksums still have to match.

```sh
AGENT_LAMP_RELEASE_URL="file://$PWD/release-out" sh plugins/agent-lamp/scripts/agent-lamp --version
```
