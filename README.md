# TRPG Chat 桌面端

营火桌面端使用 Tauri 2，在独立窗口中加载指定服务器上的团录聊天页面。账户、频道与消息由所连接的站点提供。只需一个可访问的团录聊天站点，即可开发和试用桌面客户端。

## 使用

1. 从[公开下载仓](https://github.com/trpg-chat/trpg-chat-downloads/releases)下载适用于本机的安装包。macOS 解压后打开 `TRPG Chat.app`，Windows 运行安装程序，Linux 使用 AppImage。
2. 正式版启动时自动连接 `https://trpg-chat.guyuemochen.tech`。连接失败时，可在服务器设置中重试或输入其他部署的聊天首页地址。
3. 连接成功后，在聊天窗口登录。手动连接的地址会用于下次启动。窗口左上角的「营火」菜单可以打开服务器设置或重新加载聊天。右上角的三个按钮依次用于最小化、最大化或还原、关闭当前窗口。关闭聊天窗口后会回到服务器设置。

桌面端启动时会检查新版，也可从「营火 → 检查更新」手动检查。确认后应用会下载并验证签名，再安装和重启。旧版客户端需先手动安装带更新功能的版本。

公开构建支持 Apple Silicon Mac、Windows x64 和 Linux x64。macOS 构建使用本地临时签名，尚未经过 Apple 公证。macOS 可能会阻止启动从浏览器下载的安装包。

## 开发与构建

安装 Node.js 22、Rust 和当前平台的 [Tauri 系统依赖](https://v2.tauri.app/start/prerequisites/)。`npm run dev` 默认自动连接本机 Compose 的聊天端 `http://localhost:4173`。开发版手动保存的服务器地址与正式版分开保存。

```sh
npm ci
npm run dev
cargo test --locked --manifest-path src-tauri/Cargo.toml
```

可在服务器设置中填入已有聊天站点的首页地址。只检查窗口、连接设置和 URL 校验时，可以直接运行本地单元测试。

构建本机可执行文件，可跳过安装包生成：

```sh
npm run tauri -- build --no-bundle -- --locked
```

在 macOS 上构建应用包：

```sh
npm run tauri -- build --bundles app -- --locked
```

产物位于 `src-tauri/target/release/bundle/macos/`。本地设置页控制服务器地址，聊天窗口仅允许在配置的站点来源内导航。桌面配置只保存站点地址，登录会话由 WebView 使用站点的 Cookie 管理。

官方更新源与验签公钥配置在 `src-tauri/tauri.conf.json`。本地构建使用公开配置即可。若分发自定义版本，请设置自己的应用标识、更新源和验签公钥，并通过自己的发布环境管理更新签名私钥。

## 许可证

桌面客户端源码、构建配置和文档采用 Apache License 2.0，见 [LICENSE](LICENSE)。团录名称、标志和应用图标的使用权单独保留。第三方依赖各自适用其许可证。
