# Package a release

The plugin and the program are released together. The plugin names one exact version and its checksums, and downloads nothing else.

## Build the archives

1. Set the same version in `Cargo.toml`, `plugins/agent-lamp/.claude-plugin/plugin.json`, and `plugins/agent-lamp/.codex-plugin/plugin.json`.
2. Run the tests, which also bring `Cargo.lock` up to date.
3. Build both archives:

   ```sh
   scripts/package.sh
   ```

This writes one archive for Apple silicon and one for Intel to `release-out/`, and their address and checksums to `plugins/agent-lamp/release.conf`. The archives also hold the licenses of all libraries. The script stops if a license is missing or if the program names your home folder. Commit that file with the version.

## Publish

Publish the archives before `main`: people get the new plugin from `main`, and it looks for its archives at once.

```sh
git commit -am "chore: release 0.9.3" && git tag v0.9.3 && git push origin v0.9.3
gh release create v0.9.3 --verify-tag release-out/*
git push origin main
```

The program is not signed with a developer certificate. The plugin fetches it with `curl` and checks its checksum, so macOS does not hold it back; an archive downloaded with a browser would be blocked at first.

## Try the download without publishing

`AGENT_LAMP_RELEASE_URL` points the plugin at another place. The checksums still have to match.

```sh
AGENT_LAMP_RELEASE_URL="file://$PWD/release-out" sh plugins/agent-lamp/scripts/agent-lamp --version
```
