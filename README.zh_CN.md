# BBSViewer

英文版本: [README.md](README.md)

[![CI](https://github.com/leafok/bbsviewer/actions/workflows/ci.yml/badge.svg)](https://github.com/leafok/bbsviewer/actions/workflows/ci.yml)

LeafOK BBS 的跨平台桌面客户端，使用 Tauri 2 + Vue 3 重写旧版 Windows .NET BBSViewer（1.3.x）的业务功能，版本从 2.0 开始。

- 前端：Vue 3 + TypeScript + Vite + Pinia + Naive UI
- 后端：Rust（Tauri 2、reqwest、zip、sha2）
- 默认服务端：`https://www.fenglin.info/bbs`

## 功能

- 登录、验证码、临时密码改密、用户协议确认，登录会话通过 cookie 文件持久化
- 版块分类树，讨论区 / 文摘区切换
- 文章列表：按发表时间、最后回复、人气排序；标题搜索；分页与每页数量；昵称 / 用户名切换；主题 / 普通（含回复）显示模式
- 多标签文章阅读，点击列表中的回复自动定位并高亮对应楼层
- 附件列表与下载链接、外部浏览器打开原文
- 程序内发新帖 / 回帖（LML 正文，支持转载、回复通知；暂不支持附件上传）
- 精华区离线浏览：
  - 点击版块名称打开；未下载时先自动下载
  - 顶部统一“下载/更新”按钮：对比服务端 manifest，缺失则下载、有变化则更新
  - 所有离线包解压到共享树并使用自定义 `bbsviewer://` 协议本地浏览，可跨版块跳转；同步后额外拉取一次全站 `gen_ex/index.html`
- 设置：站点地址、HTTP 代理；关于对话框显示版本与版权信息

## 开发

环境要求：

- Node.js 20+
- Rust stable
- Linux（Debian/Ubuntu）还需：`libwebkit2gtk-4.1-dev libgtk-3-dev librsvg2-dev patchelf build-essential libssl-dev libayatana-appindicator3-dev`
- Windows 需要 MSVC 工具链（Visual Studio Build Tools 的“使用 C++ 的桌面开发”）和 WebView2 Runtime
- macOS 需要 Xcode Command Line Tools

```bash
npm ci
npm run tauri dev
```

如果本机访问 crates.io 较慢，可在 `.cargo/config.toml`（已在 `.gitignore` 中忽略）配置 crates 镜像；仓库和 CI 不包含镜像配置。

## 构建发布

```bash
npm run tauri build
```

产物位于 `src-tauri/target/release/`：

- 可执行文件：`src-tauri/target/release/bbsviewer`
- 安装包：`src-tauri/target/release/bundle/`（各平台对应 deb / AppImage / rpm / msi / nsis / dmg 等）

只构建指定 bundle 或只要可执行文件：

```bash
npm run tauri build -- --bundles deb
npx tauri build --no-bundle
```

发布前保持以下三处版本号一致：

- `package.json` 的 `version`（“关于”对话框从这里读取）
- `src-tauri/tauri.conf.json` 的 `version`
- `src-tauri/Cargo.toml` 的 `version`

推送 `v*` tag 会触发 Release workflow，在 Linux、Windows 和 macOS（universal 二进制）构建并创建 GitHub Release：

```bash
git tag v2.0.0
git push origin v2.0.0
```

## 服务端要求

客户端需要服务端（[leafok_bbs](https://github.com/leafok/leafok_bbs)）提供：

- `tn=bbsviewer` 的 JSON 视图：`section_tree.php`、`list.php`、`view_article.php`
- 发帖接口 `article_service_post.php`
- 精华区离线包：`/gen_ex/pack/<sid>.zip`、`/gen_ex/pack/<sid>.manifest.json`，以及全站索引 `/gen_ex/index.html`

## 配置与数据

应用标识为 `com.leafok.bbsviewer`，按操作系统标准应用配置/数据目录存放：

- 设置：`settings.json`（站点地址、代理）
- 会话：`cookies.json`（按 host 隔离的登录 cookie）
- 离线精华包：`excerption/`（共享目录：`gen_ex/`、`bbs/`、`node_modules/`、`.manifests/`）

Linux 下为：

```text
~/.config/com.leafok.bbsviewer/settings.json
~/.config/com.leafok.bbsviewer/cookies.json
~/.local/share/com.leafok.bbsviewer/excerption/
```

## 许可证

Copyright (C) 2003-2005, 2026 Leaflet <leaflet@leafok.com>

本项目为自由软件，授权条款见 [LICENSE](LICENSE)。
