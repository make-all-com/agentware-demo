# HarmonyOS Template

这是一个给 HarmonyOS NEXT / ArkTS 使用的待办模板骨架，重点是演示：

- 如何从 ArkTS 页面请求本地 HTTP API
- 如何把 Agent 待办系统接入原生页面
- 如何为 GitHub Actions 自托管 runner 预留构建路径

## 目录说明

- `AppScope/app.json5`：应用元信息
- `build-profile.json5`：构建配置模板
- `entry/src/main/ets/pages/Index.ets`：待办首页
- `entry/src/main/ets/entryability/EntryAbility.ets`：入口 Ability

## 使用方式

1. 在 DevEco Studio 中创建一个 HarmonyOS 工程。
2. 把本目录中的 ArkTS 代码和配置合并到工程里。
3. 确保本地待办服务运行在 `http://127.0.0.1:7331`，或改成你自己的局域网地址。
4. 在真实项目中补齐签名、资源、路由和设备权限。

## 构建说明

仓库里的 GitHub workflow 使用 `self-hosted` runner，原因是 HarmonyOS / DevEco 构建工具通常需要你自己的环境预装。
