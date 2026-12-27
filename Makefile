SHELL := /bin/bash

.PHONY: help serve seed-demo test check-sdks build-native-apple verify-native-android check-native-linux dev-electron dev-tauri dev-flutter

help:
	@printf "%s\n" \
		"serve                 Start the local Agentodo HTTP API" \
		"seed-demo             Seed demo data into the local store" \
		"test                  Run Rust workspace tests" \
		"check-sdks            Validate the TypeScript, Swift and Dart SDK templates" \
		"build-native-apple    Build the native Apple Swift Package demo" \
		"verify-native-android Check that the native Android Gradle wrapper is available" \
		"check-native-linux    Run rustfmt check for the native Linux demo" \
		"dev-electron          Start the Electron demo" \
		"dev-tauri             Start the Tauri demo" \
		"dev-flutter           Start the Flutter demo"

serve:
	cargo run -p agentodo-app -- serve

seed-demo:
	cargo run -p agentodo-app -- seed-demo

test:
	cargo test --workspace

check-sdks:
	node --check sdks/typescript/agentodo-client.mjs
	swiftc -parse-as-library -typecheck sdks/swift/AgentodoClient.swift
	dart analyze sdks/dart

build-native-apple:
	swift build --package-path apps/native-apple

verify-native-android:
	cd apps/native-android && ./gradlew --version

check-native-linux:
	cargo fmt --manifest-path apps/native-linux/Cargo.toml --check

dev-electron:
	npm run dev --prefix apps/electron

dev-tauri:
	npm run dev --prefix apps/tauri

dev-flutter:
	cd apps/flutter && flutter run
