# Developing winc-google-translate

Winc starts the Rust plugin process when the plugin is needed. The executable also handles the declarative selection commands when Winc invokes it with their fixed arguments.

## Files

- `plugin.json` declares the plugin process, the four selection commands, menus, shortcuts, settings, dialogs and settings button.
- `src/main.rs` routes `translate` and `lookup` command arguments. With no argument, it serves the Winc process protocol.
- `src/winc.rs` handles the Winc process lifecycle and protocol requests without tracking documents or writing informational run logs.
- `src/config.rs`, `src/google.rs`, `src/translate.rs` and `src/lookup.rs` implement settings, requests, fallback and word lookup.
- `locales/en-US.json` and `locales/zh-CN.json` provide the interface text and bilingual process errors.
- `tests/winc-google-translate/translation.rs` contains offline tests.

## Check locally

Run these commands from the repository root:

```sh
wp build plugins/winc-google-translate
wp check plugins/winc-google-translate
wp lint plugins/winc-google-translate
cargo test --manifest-path plugins/winc-google-translate/Cargo.toml --locked
wp test plugins/winc-google-translate
```

`wp check` reports the permissions and network access declared by the plugin. Translation commands send selected text to Google Translate at the URL named in the plugin README.

## Build six native programs

Run **Actions → Native programs → Run workflow**. The workflow builds `macos-arm64`, `macos-x64`, `linux-arm64`, `linux-x64`, `windows-arm64.exe` and `windows-x64.exe`, then uploads them together as `winc-google-translate-release-targets`.

Download that artifact and place its six files in `plugins/winc-google-translate/.winc-bin/targets/` without renaming them.

## Release

`plugin.json` currently has no `main.binaries` because valid URLs, archive checksums and sizes require release archives. Run `wp release plugins/winc-google-translate` after the six target files are in `.winc-bin/targets/`. `wp release` packages each target, fills `main.binaries` with the release URLs, SHA-256 checksums and byte sizes, runs checks and tests, then asks before committing, tagging, pushing or creating the GitHub release.

After the release is published, register `chinring7.winc-google-translate` in Winc Registry from the release commit. Registry registration uses `plugins/chinring7.winc-google-translate.toml`.
