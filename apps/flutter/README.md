# Agent To Do Flutter Shell

这个目录是一个真实生成的 Flutter 多平台工程，已经包含：

- Android
- iOS
- macOS
- Windows
- Linux

它通过本地 HTTP API 与 Rust 核心交互，默认访问 `http://127.0.0.1:7331`。

## 开发

```bash
flutter pub get
flutter run
```

## 打包

```bash
flutter build apk
flutter build ios --no-codesign
flutter build macos
flutter build windows
flutter build linux
```

如果要把这个模板用于真实应用，建议补充：

- 本地缓存或离线同步
- 登录态 / 设备绑定
- OpenAPI 生成的 Dart Client
- 平台通知、桌面托盘、小组件
