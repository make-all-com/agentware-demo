# Native Linux Demo

这个目录提供一个 GTK4 + Rust 的 Linux 原生桌面客户端示例，直接复用统一的 Agentodo 本地 HTTP API。

## 特性

- 支持配置本地 API 地址
- 支持刷新统计、搜索、状态筛选、来源筛选
- 支持创建、编辑、删除待办
- 支持状态切换、注入示例数据、清理已完成
- 独立于主 workspace，便于按 Linux GUI 依赖单独构建

## 使用方式

1. 启动本地服务：

```bash
cargo run -p agentodo-app -- serve
```

2. 在 Linux 环境安装 GTK4 开发库，例如 Ubuntu / Debian：

```bash
sudo apt-get update
sudo apt-get install -y libgtk-4-dev
```

3. 构建并运行：

```bash
cargo run --manifest-path apps/native-linux/Cargo.toml
```

## 说明

- 这个 demo 默认访问 `http://127.0.0.1:7331`。
- Base URL 会保存到用户配置目录，方便反复调试。
- 当前仓库根 `Cargo.toml` 已把这个工程排除在 workspace 之外，避免无 GUI 依赖环境下影响核心 Rust 构建。
