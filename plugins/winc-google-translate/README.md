# Winc Google Translate

English · [简体中文](README.zh-CN.md)

Translate a selection with Google Translate or Bing Translator, look up words in an identifier, copy the translation or replace the selection.

![Winc Google Translate demo](../../resource/example.gif)

## Commands

| Command | Shortcut | Result |
| --- | --- | --- |
| Translate Selection | macOS: `Ctrl+Shift+T`; Linux/Windows: `Alt+T` | Translation in a popup |
| Look Up Each Word | macOS: `Ctrl+Shift+L`; Linux/Windows: `Alt+L` | One meaning per word in a popup |
| Translate and Replace | macOS: `Ctrl+Shift+R`; Linux/Windows: `Ctrl+Alt+T` | Replace the selection |
| Translate and Copy | macOS: `Ctrl+Shift+C`; Linux/Windows: `Alt+Shift+T` | Copy the translation |

The translate and lookup shortcuts and selection-menu entries use the long-running plugin process and show results in its Translation Result page. The command palette, copy and replace commands remain direct process commands.

Word lookup splits `send_message`, `sendMessage`, `HTTPServer` and `user.name=sha256`. It drops numbers and case-insensitive duplicates, preserves the first spelling and returns at most 16 words.

## Settings

Open **Translation Settings** in the status bar.

| Setting | Default | Description |
| --- | --- | --- |
| Translation provider | Google | Choose Google or Bing. |
| Source language | Automatic | Detect the selected text language or choose one. |
| First target language | Simplified Chinese (`zh-CN`) | Language used for the first request. |
| Second target language | English (`en`) | Retry when the first result is empty or matches the input after whitespace is removed. Set both target languages to the same value to skip the retry. |
| Google Translate domain | `https://translate.google.com` | HTTPS host used by the Google Translate web interface. Ignored when Bing is selected. |
| HTTP proxy | Empty | An HTTPS proxy URL. When empty, reqwest uses environment and system proxy settings. |

## Limits and network use

- A selection must contain non-whitespace text and be no larger than 16 MiB.
- Each request times out after 10 seconds. Responses larger than 8 MiB are rejected.
- Word lookup accepts up to 16 distinct words.
- Bing's web interface accepts up to 1,000 characters per request, or 5,000 when it redirects to its China host. Languages not supported by Bing are rejected.
- Translation first loads the configured Google Translate homepage, then sends the selected text and language codes over HTTPS to its `/_/TranslateWebserverUi/data/batchexecute` endpoint.
- Bing translation loads `https://www.bing.com/translator` to obtain `IG`, `IID` and abuse-prevention parameters, then posts the selected text to `https://www.bing.com/ttranslatev3`. The main plugin process caches these parameters in memory until they expire; separate command-line invocations do not share this cache. Bing's web interface is unofficial and may change or apply rate limits.
- Supported domain hosts are `translate.google.com`, `translate.google.cn`, `translate.google.co.jp`, `translate.google.co.kr`, `translate.google.co.uk`, `translate.google.ca`, `translate.google.de`, `translate.google.fr`, `translate.google.it`, `translate.google.es`, `translate.google.ru`, `translate.google.com.au`, `translate.google.com.hk`, `translate.google.com.tw`, `translate.google.com.sg`, `translate.google.com.br` and `translate.google.co.in`.
- When Google returns an unsuccessful HTTP response, the command displays its status code, including HTTP 429.
- Main-process translate and lookup actions read the active editor buffer through Winc, using workspace-scoped file permission, and send only the selected text to the chosen translation provider. Command-line commands receive the selection through standard input.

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
