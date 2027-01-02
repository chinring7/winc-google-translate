# Changelog

## 1.5.0

**简体中文**

- feat: 新增 Bing 翻译服务，可在设置中选择 Google 或 Bing，默认仍使用 Google。
- feat: 添加 Bing 请求错误提示，并在单次命令运行中复用有效会话、过期后自动重新获取。
- fix: 翻译和逐词查询继续使用原有 popup 卡片显示，不新增结果页面。
- docs: 更新中英文 README 和设置说明，注明 Bing 的适用场景及 Google 域名设置不影响 Bing。

**English**

- feat: Add Bing as a configurable translation provider; Google remains the default.
- feat: Add Bing request error messages and reuse its session during a command, refreshing it when expired.
- fix: Keep translation and word lookup results in the existing popup card without adding a result page.
- docs: Update the English and Chinese READMEs and settings descriptions with Bing usage guidance and clarify that the Google domain setting does not affect Bing.

## 1.4.0

**简体中文**

- fix: 移除逐词查询中的音标解析与显示，结果统一为“单词: 释义”。
- perf: 删除为大写单词补查小写形式以获取音标的逻辑，避免额外请求 Google 翻译。
- docs: 更新中英文 README，说明逐词查询仅显示释义。

**English**

- fix: Remove phonetic parsing and display from word lookup; results now show `word: meaning`.
- perf: Remove the lowercase retry used to fetch pronunciations for capitalized words, avoiding extra Google Translate requests.
- docs: Update the English and Chinese READMEs to describe the word-lookup output.

## 1.3.8

**简体中文**

- ci: 跳过仅修改插件 manifest 的原生构建，避免发布收尾提交触发重复构建。

**English**

- ci: Skip native builds for commits that only update the plugin manifest, avoiding redundant builds during release finalization.

## 1.3.7

**简体中文**

- ci: 为 Windows MSVC 构建启用可复现链接，确保相同提交的构建产物一致。
- ci: 移除全平台汇总 artifact 和 `all.zip`，改为分别提供各平台程序及 SHA-256 校验文件。
- ci: 添加脚本，核对发布包与生成它的 GitHub Actions 构建产物是否一致。

**English**

- ci: Enable reproducible linking for Windows MSVC builds to keep artifacts consistent across builds of the same commit.
- ci: Remove the combined artifact and `all.zip`; provide each platform executable and its SHA-256 checksum separately.
- ci: Add a script to verify release packages against the GitHub Actions artifacts used to build them.

## 1.3.6

**简体中文**

- ci: 移除原生构建工作流的 Release 触发和 Release 资产发布任务，构建产物仍可从 GitHub Actions 下载。

**English**

- ci: Remove the Release trigger and asset-publishing job from the native build workflow; build artifacts remain available from GitHub Actions.

## 1.3.5

**简体中文**

- fix: 使用 GitHub Actions 构建的六个平台程序生成发布包，确保 `main.binaries` 与 CI 产物一致，并让压缩包内的程序名符合 manifest 声明。

**English**

- fix: Generate release packages from the six platform binaries built by GitHub Actions, ensuring `main.binaries` matches the CI artifacts and each packaged executable uses the name declared in the manifest.

## 1.3.4

**简体中文**

- ci: 除 macOS ARM64 外，将原生构建及产物收集、发布任务切换到标准 GitHub Actions runners；macOS ARM64 继续使用现有 runner。

**English**

- ci: Switch native builds, artifact collection and release publishing to standard GitHub Actions runners, while keeping the existing runner for macOS ARM64.

## 1.3.3

**简体中文**

- ci: 调整多平台构建产物布局，分别提供六个平台的程序和 SHA-256 校验文件，并生成包含全部文件的 `all.zip`。
- ci: 将 macOS ARM64 构建 runner 固定为 macOS 15。

**English**

- ci: Provide each platform executable and its SHA-256 checksum separately, plus an `all.zip` containing all six platforms.
- ci: Pin the macOS ARM64 build runner to macOS 15.

## 1.3.2

**简体中文**

- fix: 更换 macOS 快捷键，避免与 Winc 内置快捷键冲突。
- ci: 修正多平台发布压缩包中的可执行文件名，使其与 manifest 声明一致。

**English**

- fix: Change macOS shortcuts to avoid conflicts with Winc built-in shortcuts.
- ci: Use the executable names declared in the manifest in multi-platform release archives.

## 1.3.1

**简体中文**

- fix: 补全字段 main.binaries

**English**

- fix: Complete the field main.binaries

## 1.3.0

**简体中文**

- ci: 为六个平台分别生成包含可执行文件和 SHA-256 校验文件的产物，并额外提供 `all.zip` 整合包。

**English**

- ci: Provide separate artifacts containing the executable and SHA-256 checksum for each of the six platforms, plus an `all.zip` bundle.

## 1.2.0

**简体中文**

- fix: 为 macOS 设置不含 Option 的快捷键，并保留 Linux/Windows 原快捷键。

**English**

- fix: Use macOS shortcuts without Option while preserving the existing shortcuts on Linux and Windows.

## 1.1.2

- ci: 自动发布多平台原生程序并校验完整性
- feat: 切换 Google 翻译网页接口并支持配置域名
- fix: 改善 Google 翻译限流处理

**English**

- ci: Automatically publish native applications for multiple platforms and verify their integrity
- feat: Switch Google Webpage translation API also supports configuring domains
- fix: Improve Google Translate rate limiting handling

## 1.1.1

**简体中文**

- ci: 添加多平台原生构建产物工作流

**English**

- ci: Add a workflow for multi-platform native build artifacts

## 1.1.0

**简体中文**

- fix: 修复 Google 翻译 RPC 请求格式，并兼容首页未提供可选 `at` 令牌的情况。
- fix: 兼容不同格式的 Google 翻译批处理响应，修复译文解析失败。
- fix: 显示异常 HTTP 响应的具体状态码，并移除对 HTTP 429 的特殊处理。

**English**

- fix: Correct the Google Translate RPC request format and support homepage responses without the optional `at` token.
- fix: Support different Google Translate batch-response formats and fix translation parsing failures.
- fix: Display the exact status code for unsuccessful HTTP responses and remove special handling for HTTP 429.

## 1.0.6

**简体中文**

- fix: 修复 1.0.5 发版失败, sha256 校验失败问题

**English**

- fix: Resolve the release and SHA-256 validation failures in version 1.0.5.

## 1.0.5

**简体中文**

- fix: 改善 Google 翻译限流处理并升级至 1.0.4
- ci: 自动发布多平台原生程序并校验完整性
- init: 添加 Winc Google 翻译插件

**English**

- fix: Improve handling of Google Translate rate limits and bump the plugin version to 1.0.4.
- ci: Automate the publication of native binaries for multiple platforms and verify their integrity.
- init: Add the Winc Google Translate plugin.

## 1.0.4

**简体中文**

- 修复部分用户首次翻译选区或逐词查询时收到 HTTP 429 的问题。请求现支持 HTTP/2 协商，并通过 `User-Agent` 标明插件名称和版本。
- 收到 HTTP 429 时，插件会用中英文提示限流原因和剩余等待秒数。四个翻译命令共享冷却时间，优先遵循服务端的 `Retry-After`，缺失或无效时默认等待 60 秒。
- 六个平台的预编译改为手动触发，正式发布由 `wp release` 统一处理，停止自动上传到 GitHub Packages。

**English**

- Fixed an HTTP 429 error some users encountered on their first selection translation or word lookup. Requests now negotiate HTTP/2 and identify the plugin by name and version in the `User-Agent` header.
- On HTTP 429, the plugin explains the rate limit in English and Simplified Chinese and shows how many seconds to wait. All four commands share a cooldown based on the server’s `Retry-After` header. If the header is missing or invalid, the cooldown defaults to 60 seconds.
- Builds for all six platforms now run manually. `wp release` handles releases, and the workflow no longer uploads files to GitHub Packages automatically.

## 1.0.3

**简体中文**

- ci: 自动发布多平台原生程序并校验完整性
- init: 添加 Winc Google 翻译插件

**English**

- ci: Automate the publication of native binaries for multiple platforms and verify their integrity.
- init: Add the Winc Google Translate plugin.

## 1.0.2

**简体中文**

- 将插件检查和跨平台预编译工作流中的 `actions/checkout` 从 `v4` 升级到 `v7.0.1`，修复 GitHub Actions 拉取 SHA-256 仓库提交时出现的错误（提交 `d776c8d`）。

**English**

- Upgraded `actions/checkout` from `v4` to `v7.0.1` in the plugin checks and cross-platform build workflows. This fixed a GitHub Actions error when fetching commits from SHA-256 repositories (commit `d776c8d`).

## 1.0.1

**简体中文**

- 创建 `v1.0.1` 标签，与 `v1.0.0` 指向同一提交 `59b31e9`，两个版本的内容相同。

**English**

- Created the `v1.0.1` tag at the same commit as `v1.0.0` (`59b31e9`). Both versions have identical contents.

## 1.0.0

**简体中文**

- 新增 Rust 插件进程，支持为 macOS、Linux 和 Windows 打包原生可执行文件。
- 新增翻译选区、逐词查询、复制译文和替换选区命令，并提供设置、快捷键和右键菜单入口。
- 新增英文和简体中文界面文案及离线测试。

**English**

- Add the Rust plugin process and native executable packaging for macOS, Linux and Windows.
- Add selection translation, word lookup, copy and replace commands with settings, shortcuts and context-menu entries.
- Add English and Simplified Chinese interface text and offline tests.
