# Native Windows Demo

这个目录提供一个 WPF 原生 Windows 客户端示例，适合作为 Windows 桌面版 Agent To Do 的起点。

## 特性

- 支持配置本地 HTTP API 地址
- 支持统计、搜索、状态筛选、来源筛选
- 支持创建、编辑、删除待办
- 支持状态切换、注入示例数据、清理已完成
- 会把 Base URL 保存到本地用户目录，便于多次调试

## 目录结构

```text
apps/native-windows
└── AgentodoWindows
    ├── AgentodoWindows.csproj
    ├── App.xaml
    ├── App.xaml.cs
    ├── AgentodoApiClient.cs
    ├── Models.cs
    ├── MainWindow.xaml
    └── MainWindow.xaml.cs
```

## 使用方式

1. 启动本地服务：

```bash
cargo run -p agentodo-app -- serve
```

2. 在 Windows 上用 Visual Studio 或 Rider 打开 [apps/native-windows/AgentodoWindows/AgentodoWindows.csproj](/Users/wzy/Documents/github/make-all-com/agentware-demo/apps/native-windows/AgentodoWindows/AgentodoWindows.csproj)。
3. 直接运行项目，默认连接 `http://127.0.0.1:7331`。

## 说明

- 这个 demo 使用 WPF + `HttpClient`，没有额外引入复杂的 MVVM 框架，便于直接扩展。
- 如果你要继续产品化，建议把 `ViewModel`、命令、状态管理和持久化拆分成独立层。
