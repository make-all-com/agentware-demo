# Native Apple Demo

这个目录提供一个 SwiftUI 原生客户端示例，适合作为：

- iOS 原生 demo
- macOS 原生 demo

## 特性

- 可配置本地 HTTP API 地址
- 支持刷新统计
- 支持创建待办
- 支持状态切换
- 支持删除、注入示例数据、清理已完成

## 使用方式

1. 启动本地服务：

```bash
cargo run -p agentodo-app -- serve
```

2. 在 macOS 上可直接用 Swift Package 构建：

```bash
swift build --package-path apps/native-apple
```

3. 如果你想做 iOS / iPadOS / macOS 通用 App，在 Xcode 中创建一个新的 App 工程。
4. 把 [AgentodoAppleDemo.swift](/Users/wzy/Documents/github/make-all-com/agentware-demo/apps/native-apple/Sources/AgentodoAppleDemo.swift) 拖入工程。
5. 把默认入口文件替换为这个文件中的 `@main` App。
6. 在 iOS 模拟器中可直接使用 `http://127.0.0.1:7331`。
7. 在真机上建议把地址改成局域网 IP，例如 `http://192.168.1.20:7331`。

## 说明

- 这个目录同时支持 Swift Package 构建和单文件拖入 Xcode 两种路线
- `Package.swift` 主要用于 macOS 本机构建和 CI 校验
- 这个文件尽量保持单文件 demo，方便直接复制进 Xcode
- 如果你要做正式项目，建议把 `Model / APIClient / ViewModel / View` 拆开
