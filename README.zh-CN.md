# Winc Google Translate

[English](README.md) · 简体中文

以前用 VS Code 时，我很喜欢 [vsc-google-translate](https://github.com/imlinhanchao/vsc-google-translate) 的选区翻译功能。读代码时，选中文字就能直接看译文。现在我把这个功能移植到了 Winc。

快捷键、逐词查词用法、目标语言和代理设置详见[插件使用说明](plugins/winc-google-translate/README.zh-CN.md)。

![Winc Google Translate 翻译演示](resource/example.gif)

## 项目结构

- [plugins/winc-google-translate](plugins/winc-google-translate) 包含插件清单、Rust 源码、中英文文案和使用文档。
- [tests/winc-google-translate](tests/winc-google-translate) 包含翻译和逐词查词的离线测试。

## 构建和测试

在仓库根目录运行：

```sh
wp build plugins/winc-google-translate
wp check plugins/winc-google-translate
wp lint plugins/winc-google-translate
wp test plugins/winc-google-translate
cargo test --manifest-path plugins/winc-google-translate/Cargo.toml --locked --offline
```

Rust 离线测试不会请求网络。执行翻译命令时需要能够访问 Google 翻译服务。

## 开发环境安装

在 Winc 中打开 **Settings → Plugins → Add Plugin → Load Development Plugin**（设置 → 插件 → 添加插件 → 加载开发插件），选择 `plugins/winc-google-translate`。启用插件并查看其声明的进程和文件权限。

## 许可证

插件使用 MIT 许可证。许可证和第三方版权声明见 [plugins/winc-google-translate/LICENSE](plugins/winc-google-translate/LICENSE)。
