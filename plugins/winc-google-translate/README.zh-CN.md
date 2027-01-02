# Winc Google Translate

[English](README.md) · 简体中文

使用 Google 或 Bing 翻译选区、逐词查询标识符、复制译文或替换选区。

![Winc Google Translate 翻译演示](../../resource/example.gif)

## 命令

| 命令 | 快捷键 | 结果 |
| --- | --- | --- |
| 翻译选区 | macOS：`Ctrl+Shift+T`；Linux/Windows：`Alt+T` | 弹窗显示译文 |
| 逐词查询释义 | macOS：`Ctrl+Shift+L`；Linux/Windows：`Alt+L` | 弹窗逐行显示释义 |
| 翻译并替换 | macOS：`Ctrl+Shift+R`；Linux/Windows：`Ctrl+Alt+T` | 用译文替换选区 |
| 翻译并复制 | macOS：`Ctrl+Shift+C`；Linux/Windows：`Alt+Shift+T` | 复制译文 |

翻译和逐词查询的快捷键、选区菜单项由长期运行的插件主进程处理，并在“翻译结果”页显示结果。命令面板、复制和替换命令仍由独立进程直接处理。

逐词查词会拆分 `send_message`、`sendMessage`、`HTTPServer` 和 `user.name=sha256`，丢弃数字和忽略大小写后的重复项，保留首次出现的拼写，最多处理 16 个单词。

## 设置

点击状态栏中的 **翻译设置**。

| 设置 | 默认值 | 说明 |
| --- | --- | --- |
| 翻译服务 | Google | 选择 Google 或 Bing。 |
| 源语言 | 自动检测 | 自动检测选区语言，也可以手动指定。 |
| 首选目标语言 | 简体中文（`zh-CN`） | 第一次请求使用的语言。 |
| 第二目标语言 | 英语（`en`） | 首次结果为空，或去除空白后与原文相同，则使用此语言重试。将两个目标语言设为相同值可跳过重试。 |
| Google 翻译域名 | `https://translate.google.com` | Google 翻译网页接口使用的 HTTPS 域名。选择 Bing 时不使用此项。 |
| HTTP 代理 | 留空 | HTTPS 代理地址。留空时 reqwest 使用环境变量和系统代理设置。 |

## 限制与网络访问

- 选区必须包含非空白文本，且不超过 16 MiB。
- 单次请求超时为 10 秒。超过 8 MiB 的响应会被拒绝。
- 逐词查词最多处理 16 个不同单词。
- Bing 网页接口单次最多处理 1,000 个字符；重定向至中国站点时最多 5,000 个字符。Bing 不支持的语言会报错。
- 翻译时先请求所配置的 Google 翻译首页，再通过 HTTPS 向 `/_/TranslateWebserverUi/data/batchexecute` 发送选中文本和语言代码。
- Bing 翻译会先请求 `https://www.bing.com/translator` 获取 `IG`、`IID` 和防滥用参数，再向 `https://www.bing.com/ttranslatev3` 发送选中文本。主进程会在内存中缓存这些参数直到过期；独立命令进程之间不共享缓存。Bing 网页接口并非正式 API，可能变更或限流。
- 支持的域名为 `translate.google.com`、`translate.google.cn`、`translate.google.co.jp`、`translate.google.co.kr`、`translate.google.co.uk`、`translate.google.ca`、`translate.google.de`、`translate.google.fr`、`translate.google.it`、`translate.google.es`、`translate.google.ru`、`translate.google.com.au`、`translate.google.com.hk`、`translate.google.com.tw`、`translate.google.com.sg`、`translate.google.com.br` 和 `translate.google.co.in`。
- Google 返回异常 HTTP 响应时，命令会显示状态码，包括 HTTP 429。
- 主进程中的翻译和查词动作通过 Winc 读取当前编辑器缓冲区，使用工作区范围的文件权限，并只向所选翻译服务发送选中文本。命令行命令通过标准输入接收选区。

## 开发

在仓库根目录运行：

```sh
wp build plugins/winc-google-translate
wp check plugins/winc-google-translate
wp lint plugins/winc-google-translate
wp test plugins/winc-google-translate
cargo test --manifest-path plugins/winc-google-translate/Cargo.toml --locked
```

跨平台构建和发布步骤见 [DEVELOPMENT.md](DEVELOPMENT.md)。

## 许可证

MIT。许可证和第三方版权声明见 [LICENSE](LICENSE)。
