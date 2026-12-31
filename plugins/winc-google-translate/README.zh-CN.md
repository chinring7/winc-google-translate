# Winc Google Translate

[English](README.md) · 简体中文

使用 Google 翻译处理选区、逐词查询标识符、复制译文或替换选区。

![Winc Google Translate 翻译演示](../../resource/example.gif)

## 命令

| 命令 | 快捷键 | 结果 |
| --- | --- | --- |
| 翻译选区 | `Alt+T` | 弹窗显示译文 |
| 逐词查询释义 | `Alt+L` | 弹窗逐行显示释义 |
| 翻译并替换 | `Ctrl+Alt+T` | 用译文替换选区 |
| 翻译并复制 | `Alt+Shift+T` | 复制译文 |

弹窗命令显示在选区右键菜单顶部。等待弹窗期间请保持编辑器焦点和原有选区。Winc 弹窗最多显示输出末尾 4 KiB。

逐词查词会拆分 `send_message`、`sendMessage`、`HTTPServer` 和 `user.name=sha256`，丢弃数字和忽略大小写后的重复项，保留首次出现的拼写，最多处理 16 个单词。Google 提供音标时，结果会附带音标。

## 设置

点击状态栏中的 **翻译设置**。

| 设置 | 默认值 | 说明 |
| --- | --- | --- |
| 源语言 | 自动检测 | 自动检测选区语言，也可以手动指定。 |
| 首选目标语言 | 简体中文（`zh-CN`） | 第一次请求使用的语言。 |
| 第二目标语言 | 英语（`en`） | 首次结果为空，或去除空白后与原文相同，则使用此语言重试。将两个目标语言设为相同值可跳过重试。 |
| HTTP 代理 | 留空 | HTTPS 代理地址。留空时 reqwest 使用环境变量和系统代理设置。 |

## 限制与网络访问

- 选区必须包含非空白文本，且不超过 16 MiB。
- 单次请求超时为 15 秒。超过 8 MiB 的响应会被拒绝。
- Google 返回 HTTP 429 时，四个命令按 `Retry-After` 共同暂停请求。服务端未指定时间时默认暂停 60 秒。插件用 `.winc-bin/.retry-after` 空文件的修改时间记录冷却截止时间。
- 逐词查词最多处理 16 个不同单词。
- 执行翻译命令时，插件会通过 HTTPS 向 `https://translate.google.com/translate_a/single` 发送选中文本和语言代码。
- 插件不读取或写入工作区文件。Winc 通过标准输入提供选中文本。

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
