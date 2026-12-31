# Winc Google Translate

English · [简体中文](README.zh-CN.md)

When I used VS Code, I loved being able to select text and see its translation right in the editor with [vsc-google-translate](https://github.com/imlinhanchao/vsc-google-translate). I've now ported this feature to Winc.

See the [plugin guide](plugins/winc-google-translate/README.md) for keyboard shortcuts, word lookup, target languages and proxy settings.

![Winc Google Translate demo](resource/example.gif)

## Project layout

- [plugins/winc-google-translate](plugins/winc-google-translate) contains the manifest, Rust source, English and Simplified Chinese interface text, and plugin documentation.
- [tests/winc-google-translate](tests/winc-google-translate) contains offline tests for translation and word lookup.

## Build and test

From the repository root, run:

```sh
wp build plugins/winc-google-translate
wp check plugins/winc-google-translate
wp lint plugins/winc-google-translate
wp test plugins/winc-google-translate
cargo test --manifest-path plugins/winc-google-translate/Cargo.toml --locked --offline
```

The Rust tests do not make network requests. Running a translation command requires access to Google Translate.

## Install for development

In Winc, open **Settings → Plugins → Add Plugin → Load Development Plugin** and select `plugins/winc-google-translate`. Enable the plugin and review its declared process and file permissions.

## License

The plugin is MIT licensed. See [plugins/winc-google-translate/LICENSE](plugins/winc-google-translate/LICENSE) for the license and third-party notices.
