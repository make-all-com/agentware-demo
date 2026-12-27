# Native Android Demo

这个目录提供一个 Jetpack Compose 原生 Android 客户端示例，直接复用本仓库的本地 HTTP API。

## 特性

- 支持配置本地 API 地址
- 支持统计面板、搜索、状态筛选、来源筛选
- 支持创建、编辑、删除待办
- 支持状态切换、注入示例数据、清理已完成
- 默认兼容 Android Emulator 的 `10.0.2.2` 回环地址

## 目录结构

```text
apps/native-android
├── app
│   ├── build.gradle.kts
│   └── src/main
│       ├── AndroidManifest.xml
│       ├── kotlin/com/agentware/agentodo_native/MainActivity.kt
│       └── res
├── gradle/wrapper
├── gradlew
├── gradlew.bat
├── build.gradle.kts
├── gradle.properties
└── settings.gradle.kts
```

## 使用方式

1. 启动本地服务：

```bash
cargo run -p agentodo-app -- serve
```

2. 命令行构建：

```bash
cd apps/native-android
./gradlew assembleDebug
```

3. 或者直接用 Android Studio 打开 [apps/native-android](/Users/wzy/Documents/github/make-all-com/agentware-demo/apps/native-android)。
4. 等待 Gradle Sync 完成后运行 `app` 模块。
5. 模拟器默认地址使用 `http://10.0.2.2:7331`。
6. 真机调试时，把应用里的 Base URL 改成宿主机局域网 IP，例如 `http://192.168.1.20:7331`。

## 说明

- Manifest 已开启 `usesCleartextTraffic`，方便开发态直接访问本地 HTTP 服务。
- 已包含 Gradle Wrapper，适合直接接入 GitHub Actions / CI。
- 当前 demo 以单 Activity + Compose 为主，适合作为正式项目的起始模板。
