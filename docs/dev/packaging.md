# Package a release

A release is a new version of the program. The plugin fetches it by itself, once a day, so nobody has to update anything. The plugin has a version of its own and is not part of a release.

## Publish

Start the **Release** workflow on GitHub, or from a terminal:

```sh
gh workflow run release.yml -f raise=patch
```

It runs all tests, raises the version (`patch`, `minor`, or `major`), builds an archive for each of six targets (macOS, Windows, and Linux, on x86_64 and ARM), installs from them once, and publishes. At the end, the workflow installs the published program on all six systems. With `-f publish=false` it only builds the archives, and you find them in the run.

The archives also hold the licenses of all libraries. The build stops if a license is missing or if the program names the home folder of the computer that built it.

The program is not signed with a developer certificate. The plugin fetches it itself and checks its checksum, so macOS and Windows do not hold it back; an archive downloaded with a browser would be blocked at first.

## Build it yourself

```sh
scripts/raise-version.sh patch
scripts/build.sh aarch64-apple-darwin # once per target
scripts/pin.sh
```

The first raises the version. The second writes an archive to `release-out/`: on a Mac for macOS and Linux, on Windows, in Git Bash, for Windows. The third writes `release-out/release.conf` with their checksums. Do not commit the new version for a release: the workflow raises it itself.

## Change the plugin

Avoid it: everyone who uses Codex has to trust the plugin again (see [The plugin](./architecture#the-plugin)). If it is worth that, raise the version in both `plugin.json` files, so that Claude Code offers the update, and put the new version and hash into the test that fails. A push to `main` publishes it.

## Try the download without publishing

`AGENT_LAMP_RELEASE_URL` points the plugin at another place. The checksums still have to match.

```sh
AGENT_LAMP_RELEASE_URL="file://$PWD/release-out" sh plugins/agent-lamp/scripts/agent-lamp --version
```
