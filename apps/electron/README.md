# Electron Shell

这个目录提供桌面壳模板，UI 直接复用 [apps/shared-web](/Users/wzy/Documents/github/make-all-com/agentware-demo/apps/shared-web)。

## 开发

```bash
npm install
npm run dev
```

默认行为：

- 如果设置了 `AGENTODO_BIN`，Electron 会启动该二进制并传入 `serve`
- 如果没有设置且当前是开发态，会尝试执行 `cargo run -p agentodo-app -- serve`
- 如果设置 `AGENTODO_NO_SPAWN=1`，则只打开 UI，不自动拉起本地服务

## 打包建议

在真实项目里，建议把 Rust 后端编译后的二进制作为 sidecar 一起打包，然后把 `resolveBackendCommand()` 换成实际的安装包路径。
