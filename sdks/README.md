# Agentodo SDK Templates

这个目录提供多语言客户端模板，帮助你把统一的本地 HTTP API 接到不同平台里，而不需要每次从零写请求层。

## 当前包含

- [TypeScript / JavaScript](./typescript/agentodo-client.mjs)
- [Swift](./swift/AgentodoClient.swift)
- [Dart](./dart/lib/agentodo_client.dart)
- [Kotlin (Android)](./kotlin/AgentodoClient.kt)
- [C#](./csharp/AgentodoClient.cs)

## 设计目标

- 对齐 [contracts/openapi.yaml](/Users/wzy/Documents/github/make-all-com/agentware-demo/contracts/openapi.yaml) 的接口能力
- 支持 `health / stats / list / get / create / update / delete / seed / clear-completed`
- 尽量少依赖第三方库，方便直接复制到现有项目里

## 语言说明

### TypeScript / JavaScript

- 文件：`sdks/typescript/agentodo-client.mjs`
- 适合 Node.js、Electron、Tauri 前端和任意支持 `fetch` 的环境
- 本仓库可直接用 `node --check` 做语法校验

### Swift

- 文件：`sdks/swift/AgentodoClient.swift`
- 适合 iOS / macOS / Swift Package / Xcode 工程
- 本仓库可直接用 `swiftc -parse-as-library -typecheck` 做类型校验

### Dart

- 文件：`sdks/dart/lib/agentodo_client.dart`
- 适合 Flutter 和纯 Dart 工具
- 使用 `dart:io` + `dart:convert`，不依赖额外 package

### Kotlin

- 文件：`sdks/kotlin/AgentodoClient.kt`
- 主要面向 Android / JVM
- 解析层使用 `org.json`，适合 Android 原生项目直接复用

### C#

- 文件：`sdks/csharp/AgentodoClient.cs`
- 适合 WPF、WinUI、MAUI、控制台工具
- 使用 `HttpClient` + `System.Text.Json`

## 推荐用法

1. 先用 Rust 核心启动本地 API：

```bash
cargo run -p agentodo-app -- serve
```

2. 在目标工程里复制对应语言文件。
3. 把 `baseUrl` 指向本地服务，例如 `http://127.0.0.1:7331`。
4. 逐步把 demo 里的内联请求代码替换成 SDK 调用。
