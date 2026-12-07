# MCPRE
### Minecraft Bedrock 1.16 Reimplementation in Rust

MCPRE is an open-source project to build a Rust-based reimplementation of the Minecraft Bedrock 1.16 game experience.

## Project Goals

- Android support (Android 5.1.1+ target)
- ARM32 (armeabi-v7a)
- ARM64 (arm64-v8a)
- Single-player worlds
- Multiplayer networking
- Blocks, items and inventory
- Mobs and entity systems
- World generation and chunk management
- Redstone simulation
- Graphics and audio
- Resource and behavior pack support

## Technology

| Component | Technology |
|---|---|
| Main language | Rust |
| Android native | JNI / Android NDK |
| Graphics | OpenGL ES / Vulkan |
| Networking | RakNet / Bedrock protocol |
| Build automation | GitHub Actions |
| Android packaging | Gradle |

## Repository Structure

```text
.github/workflows/  GitHub Actions
crates/             Rust engine modules
android/            Android application
assets/             Game assets
docs/               Technical documentation
tests/              Integration tests
Cargo.toml          Rust workspace
README.md           Project documentation
```

## Build Requirements

- Rust stable toolchain
- Android SDK
- Android NDK
- Gradle
- Android ARM32 and ARM64 targets

## Build Rust Workspace

```bash
cargo test --workspace
```

## Android Native Build

The GitHub Actions workflow builds the Android native libraries for:

- armeabi-v7a
- arm64-v8a

## Project Status

**Early development.**

The current crates are foundational prototypes. They do not yet implement a complete playable Minecraft Bedrock game.

## Open Source

MCPRE's original code is intended to be open source under the MIT License, subject to third-party dependency licenses.

Minecraft is a trademark of Mojang Studios. MCPRE is an independent project and is not affiliated with or endorsed by Mojang or Microsoft.

## Contributions

Contributions, bug reports, documentation and testing are welcome.

See CONTRIBUTING.md when available.
