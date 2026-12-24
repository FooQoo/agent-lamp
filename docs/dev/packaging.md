# Package a release

The plugin and the program are released together. The plugin names one exact version and its checksums, and downloads nothing else.

## Build the archives

1. Set the same version in `Cargo.toml`, `plugins/agent-lamp/.claude-plugin/plugin.json`, and `plugins/agent-lamp/.codex-plugin/plugin.json`.
2. Run the tests, which also bring `Cargo.lock` up to date.
3. Build both archives:

   ```sh
   scripts/package.sh
   ```

This writes one archive for Apple silicon and one for Intel to `release-out/`, and their checksums to `plugins/agent-lamp/release.conf`. Commit that file with the version.

## Publish

The archives have to be at the address in `url` in `release.conf` before anyone gets the new plugin. `url` is empty now, because there is no public release yet.

::: tip Before the first release
Decide where the archives are published, whether the program is signed and notarized, and collect the license notices of the libraries it contains.
:::

## Try the download without publishing

`AGENT_LAMP_RELEASE_URL` points the plugin at another place. The checksums still have to match.

```sh
AGENT_LAMP_RELEASE_URL="file://$PWD/release-out" sh plugins/agent-lamp/scripts/agent-lamp --version
```
