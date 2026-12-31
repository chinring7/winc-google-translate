# Winc Google Translate

English · [简体中文](README.zh-CN.md)

Translate a selection with Google Translate, look up words in an identifier, copy the translation or replace the selection.

![Winc Google Translate demo](../../resource/example.gif)

## Commands

| Command | Shortcut | Result |
| --- | --- | --- |
| Translate Selection | `Alt+T` | Translation in a popup |
| Look Up Each Word | `Alt+L` | One meaning per word in a popup |
| Translate and Replace | `Ctrl+Alt+T` | Replace the selection |
| Translate and Copy | `Alt+Shift+T` | Copy the translation |

The popup commands appear at the start of the selection context menu. Keep the editor focused and the selection in place until the popup appears. Winc displays the last 4 KiB of popup output.

Word lookup splits `send_message`, `sendMessage`, `HTTPServer` and `user.name=sha256`. It drops numbers and case-insensitive duplicates, preserves the first spelling and returns at most 16 words. A pronunciation is included when Google provides one.

## Settings

Open **Translation Settings** in the status bar.

| Setting | Default | Description |
| --- | --- | --- |
| Source language | Automatic | Detect the selected text language or choose one. |
| First target language | Simplified Chinese (`zh-CN`) | Language used for the first request. |
| Second target language | English (`en`) | Retry when the first result is empty or matches the input after whitespace is removed. Set both target languages to the same value to skip the retry. |
| HTTP proxy | Empty | An HTTPS proxy URL. When empty, reqwest uses environment and system proxy settings. |

## Limits and network use

- A selection must contain non-whitespace text and be no larger than 16 MiB.
- Each request times out after 15 seconds. Responses larger than 8 MiB are rejected.
- On HTTP 429, all four commands pause requests for the duration specified by `Retry-After`, or 60 seconds by default. The modification time of the empty `.winc-bin/.retry-after` file records when the cooldown ends.
- Word lookup accepts up to 16 distinct words.
- A translation command sends the selected text and language codes over HTTPS to `https://translate.google.com/translate_a/single`.
- The plugin does not read or write workspace files. Winc provides the selected text through standard input.

## Development

From the repository root, run:

```sh
wp build plugins/winc-google-translate
wp check plugins/winc-google-translate
wp lint plugins/winc-google-translate
wp test plugins/winc-google-translate
cargo test --manifest-path plugins/winc-google-translate/Cargo.toml --locked
```

See [DEVELOPMENT.md](DEVELOPMENT.md) for native builds and release steps.

## License

MIT. See [LICENSE](LICENSE) for the license and third-party notices.
