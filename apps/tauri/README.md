# Tauri 2.0 Shell

这个模板把 [apps/shared-web](/Users/wzy/Documents/github/make-all-com/agentware-demo/apps/shared-web) 作为前端，使用 Tauri 2.0 负责桌面和移动端原生打包。

## 安装

```bash
npm install
```

## 开发

```bash
npm run dev
```

## 移动端

```bash
npm run android
npm run ios
```

## 说明

- 当前模板默认假设 Rust 本地 HTTP 服务已经在 `http://127.0.0.1:7331` 运行
- 如果你希望在 Tauri 内部自动拉起 sidecar，可以在 `src-tauri` 中补一个命令来启动 `agentodo-app`
- 这个目录重点是给 Android、iOS、macOS、Windows、Linux 提供统一原生打包路径
