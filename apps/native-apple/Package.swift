// swift-tools-version: 6.0

import PackageDescription

let package = Package(
    name: "AgentodoAppleDemo",
    platforms: [
        .macOS(.v14),
    ],
    products: [
        .executable(name: "AgentodoAppleDemo", targets: ["AgentodoAppleDemo"]),
    ],
    targets: [
        .executableTarget(
            name: "AgentodoAppleDemo",
            path: "Sources"
        ),
    ]
)
