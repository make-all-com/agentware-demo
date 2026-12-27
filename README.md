# Agent To Do Template

这是一个给 Agent 使用的 To Do 软件模板仓库，核心目标是：

- 提供稳定的 `CLI` 调用入口，方便本地 Agent、脚本、自动化任务直接执行。
- 提供本地 `HTTP API`，方便桌面端、移动端、嵌入式壳层复用统一能力。
- 同时覆盖原生和跨平台两类路线：
  - `Native Apple`：iOS / macOS 的 SwiftUI 原生 demo
  - `Native Android`：Jetpack Compose 原生 Android demo
  - `Native Windows`：WPF 原生桌面 demo
  - `Native Linux`：GTK4 + Rust 原生桌面 demo
  - `Electron`：跨平台桌面壳
  - `Tauri 2.0`：Android、iOS、macOS、Windows、Linux 的原生打包路线
  - `Flutter`：Android、iOS、macOS、Windows、Linux 的跨平台 UI 路线
  - `HarmonyOS`：ArkTS 模板
- 提供 GitHub Actions `CI / CD` workflow 模板。

## 模板内容

```text
.
├── .github/workflows
│   ├── ci.yml
│   ├── native-demos.yml
│   ├── release-native-android.yml
│   ├── release-native-apple.yml
│   ├── release-native-linux.yml
│   ├── release-native-windows.yml
│   ├── release-electron.yml
│   ├── release-flutter.yml
│   ├── release-harmony.yml
│   ├── release-rust.yml
│   └── release-tauri.yml
├── apps
│   ├── electron
│   ├── flutter
│   ├── harmony
│   ├── native-android
│   ├── native-apple
│   ├── native-linux
│   ├── native-windows
│   ├── shared-web
│   └── tauri
├── contracts
│   └── openapi.yaml
├── crates
│   ├── agentodo-app
│   └── agentodo-core
├── sdks
│   ├── csharp
│   ├── dart
│   ├── kotlin
│   ├── swift
│   └── typescript
├── Makefile
├── Cargo.toml
└── package.json
```

## 架构说明

### 1. Rust 核心

`crates/agentodo-core`

- 统一的待办领域模型
- 基于 JSON 文件的本地持久化
- 适合 Agent 的结构化输入输出

`crates/agentodo-app`

- CLI：`list / stats / add / update / done / reopen / delete / clear-completed / seed-demo / serve`
- HTTP API：默认监听 `http://127.0.0.1:7331`
- 适合作为所有桌面端、移动端、Harmony 和自动化任务的共享后端

### 1.5 SDK 模板

`sdks`

- 提供 TypeScript、Swift、Dart、Kotlin、C# 的本地 API 客户端模板
- 适合把统一的 Agentodo API 接到 Electron、Tauri、Flutter、原生 App 和自动化工具中
- 可作为后续用 OpenAPI 自动生成正式客户端前的手写参考实现

### 2. 原生平台 Demo

`apps/native-apple`

- SwiftUI 原生单文件 demo
- 同时提供 `Package.swift`，可直接在 macOS 上 `swift build`
- 面向 iOS / macOS
- 支持统计、筛选、创建、编辑、删除、状态切换、示例数据和清理已完成

`apps/native-android`

- Jetpack Compose 原生 Android demo
- 已包含 Gradle Wrapper，可直接在命令行或 GitHub Actions 中构建
- 默认兼容 Android Emulator 的 `10.0.2.2`
- 支持统计、筛选、创建、编辑、删除、状态切换、示例数据和清理已完成

`apps/native-windows`

- WPF 原生桌面 demo
- 使用 `HttpClient` 调用本地 API
- 支持统计、筛选、创建、编辑、删除、状态切换、示例数据和清理已完成

`apps/native-linux`

- GTK4 + Rust 原生桌面 demo
- 独立 Cargo 工程，避免影响主 workspace
- 支持统计、筛选、创建、编辑、删除、状态切换、示例数据和清理已完成

### 3. 跨平台前端 / 壳层

`apps/shared-web`

- 无框架静态 UI
- 支持统计、筛选、编辑、删除、示例数据注入、清理已完成
- 直接调用本地 HTTP API
- 被 Electron 和 Tauri 共用

`apps/electron`

- 桌面壳模板
- 开发态可自动拉起 Rust 本地服务

`apps/tauri`

- Tauri 2.0 模板
- 面向 Android、iOS、macOS、Windows、Linux 的原生打包路径

`apps/flutter`

- Flutter 多平台工程
- 已生成 Android、iOS、macOS、Windows、Linux 项目骨架

`apps/harmony`

- HarmonyOS ArkTS 模板
- 通过本地 HTTP API 访问待办服务

## 快速开始

### 启动 CLI

```bash
cargo run -p agentodo-app -- list
cargo run -p agentodo-app -- stats
cargo run -p agentodo-app -- add "整理 Agent Prompt" --tag planning --priority high
cargo run -p agentodo-app -- done <todo-id>
cargo run -p agentodo-app -- seed-demo
cargo run -p agentodo-app -- clear-completed
```

### 启动本地 HTTP API

```bash
cargo run -p agentodo-app -- serve
```

### 查看常用命令

```bash
make help
```

启动后可以访问：

- `GET /health`
- `GET /stats`
- `POST /demo/seed`
- `GET /todos`
- `POST /todos`
- `DELETE /todos/completed`
- `PATCH /todos/{id}`
- `DELETE /todos/{id}`

接口契约见 [contracts/openapi.yaml](/Users/wzy/Documents/github/make-all-com/agentware-demo/contracts/openapi.yaml)。

## 当前 Demo 能力

- Rust CLI：支持列出待办、查看统计、注入示例数据、清理已完成项、结构化 JSON 输出
- Local HTTP API：支持健康检查、统计、筛选、创建、更新、删除、示例数据、批量清理已完成
- Shared Web：支持搜索、状态/来源筛选、创建、编辑、状态切换、删除、示例数据注入、清理已完成
- Electron：复用 Shared Web，并在开发态自动拉起本地 Rust 服务
- Tauri 2.0：复用 Shared Web，提供桌面和移动原生打包路径
- Flutter：提供移动/桌面统一 UI，支持统计、筛选、创建、编辑、状态切换、删除、示例数据和清理已完成
- HarmonyOS：提供 ArkTS 待办页面模板，支持统计、创建、示例数据、状态切换和删除
- Native Apple：提供 SwiftUI 原生 demo，支持 iOS / macOS 的本地 API 访问与完整待办管理
- Native Android：提供 Jetpack Compose 原生 demo，支持 Android Emulator / 真机接入本地 API
- Native Windows：提供 WPF 原生 demo，支持本地配置保存、统计面板和完整待办操作
- Native Linux：提供 GTK4 + Rust 原生 demo，支持 Linux 桌面环境下的本地 API 管理界面

### Electron

```bash
npm install --prefix apps/electron
npm run dev --prefix apps/electron
```

### Tauri 2.0

```bash
npm install --prefix apps/tauri
npm run dev --prefix apps/tauri
```

### Flutter

```bash
cd apps/flutter
flutter pub get
flutter run
```

### HarmonyOS

把 [apps/harmony](/Users/wzy/Documents/github/make-all-com/agentware-demo/apps/harmony) 里的 ArkTS 模板导入到 DevEco Studio 或接入你自己的 HarmonyOS 工程，然后根据 `README` 接本地 HTTP API。

### Native Apple

```bash
swift build --package-path apps/native-apple
```

或者把 [apps/native-apple/Sources/AgentodoAppleDemo.swift](/Users/wzy/Documents/github/make-all-com/agentware-demo/apps/native-apple/Sources/AgentodoAppleDemo.swift) 拖入 Xcode App 工程，然后用这个文件里的 `@main` 入口替换默认 App。

### Native Android

```bash
cd apps/native-android
./gradlew assembleDebug
```

### Native Windows

在 Windows 上打开 [apps/native-windows/AgentodoWindows/AgentodoWindows.csproj](/Users/wzy/Documents/github/make-all-com/agentware-demo/apps/native-windows/AgentodoWindows/AgentodoWindows.csproj) 并运行。

### Native Linux

```bash
cargo run --manifest-path apps/native-linux/Cargo.toml
```

### SDK 模板

可直接复用 [sdks/README.md](/Users/wzy/Documents/github/make-all-com/agentware-demo/sdks/README.md) 里的多语言客户端模板：

- [TypeScript / JavaScript](/Users/wzy/Documents/github/make-all-com/agentware-demo/sdks/typescript/agentodo-client.mjs)
- [Swift](/Users/wzy/Documents/github/make-all-com/agentware-demo/sdks/swift/AgentodoClient.swift)
- [Dart](/Users/wzy/Documents/github/make-all-com/agentware-demo/sdks/dart/lib/agentodo_client.dart)
- [Kotlin](/Users/wzy/Documents/github/make-all-com/agentware-demo/sdks/kotlin/AgentodoClient.kt)
- [C#](/Users/wzy/Documents/github/make-all-com/agentware-demo/sdks/csharp/AgentodoClient.cs)

## 平台支持矩阵

| 路线 | Android | iOS | macOS | Windows | Linux | HarmonyOS |
| --- | --- | --- | --- | --- | --- | --- |
| Rust CLI / HTTP 核心 | 通过交叉编译 | 通过交叉编译 | 支持 | 支持 | 支持 | 需要自定义适配 |
| Native Apple | 否 | 支持 | 支持 | 否 | 否 | 否 |
| Native Android | 支持 | 否 | 否 | 否 | 否 | 否 |
| Native Windows | 否 | 否 | 否 | 支持 | 否 | 否 |
| Native Linux | 否 | 否 | 否 | 否 | 支持 | 否 |
| Electron | 否 | 否 | 支持 | 支持 | 支持 | 否 |
| Tauri 2.0 | 支持 | 支持 | 支持 | 支持 | 支持 | 否 |
| Flutter | 支持 | 支持 | 支持 | 支持 | 支持 | 社区路线 |
| Harmony ArkTS | 否 | 否 | 否 | 否 | 否 | 支持 |

## GitHub Actions

已提供以下模板工作流：

- `ci.yml`：Rust、Electron、Flutter，以及 TypeScript / Swift / Dart SDK 模板的基础检查
- `native-demos.yml`：Native Apple / Android / Windows / Linux demo 的构建或类型检查模板
- `release-native-apple.yml`：构建 Native Apple macOS 可执行产物
- `release-native-android.yml`：构建 Native Android APK
- `release-native-windows.yml`：发布 Native Windows WPF 应用
- `release-native-linux.yml`：构建 Native Linux GTK4 可执行产物
- `release-rust.yml`：构建 Rust CLI 二进制
- `release-electron.yml`：构建 Electron 桌面安装包
- `release-tauri.yml`：构建 Tauri 应用
- `release-flutter.yml`：构建 Flutter 多端产物
- `release-harmony.yml`：HarmonyOS 自托管 runner 模板

## 适合继续扩展的方向

- 把 JSON 存储替换成 SQLite / SurrealDB / Postgres
- 给 HTTP API 增加鉴权、同步、WebSocket 推送
- 在 Tauri / Flutter / Harmony / Native Client 中加离线缓存
- 接入 MCP、Agent runtime、LLM tool schema
- 用 OpenAPI 自动生成 Kotlin / Swift / Dart / TypeScript 客户端
