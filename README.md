# TRPG Chat 桌面端

营火桌面端使用 Tauri 2。桌面窗口加载指定服务器上的 React 聊天页面，因此使用同一套账户、频道、消息和 WebSocket 接口。应用启动前需要有一个运行中的 [TRPG Chat 部署](https://github.com/guyuemochen/trpg-chat-deploy)。

## 使用

1. 从 [GitHub Releases](https://github.com/guyuemochen/trpg-chat-desktop/releases) 下载适用于本机的构建，解压后打开 `TRPG Chat.app`。
2. 在服务器设置中输入聊天网页的首页地址。本机 Compose 默认使用 `http://localhost:4173`，远程部署填写其 HTTPS 地址。
3. 连接成功后，在聊天窗口登录。桌面端会记住服务器地址，并在下一次启动时检查连接。可以从「营火」菜单重新打开服务器设置或重新加载聊天页面。

首个预发行版提供 Apple Silicon macOS 构建，使用本地临时签名，尚未经过 Apple 公证。macOS 可能会阻止启动从浏览器下载的预发行版。

## 开发与构建

安装 Node.js、Rust 和当前平台的 [Tauri 系统依赖](https://v2.tauri.app/start/prerequisites/)。使用一个运行中的聊天站点进行联调。

```sh
npm ci
npm run dev
cargo test --locked --manifest-path src-tauri/Cargo.toml
```

在 macOS 上构建应用包：

```sh
npm run tauri build -- --bundles app -- --locked
```

产物位于 `src-tauri/target/release/bundle/macos/`。本地设置页控制服务器地址，聊天窗口仅允许在配置的站点来源内导航。桌面配置只保存站点地址，登录会话由 WebView 使用站点的 Cookie 管理。
