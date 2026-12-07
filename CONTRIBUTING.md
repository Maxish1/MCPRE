# Contributing to MCPRE

Thank you for your interest in contributing to MCPRE!

MCPRE is an open-source Rust project aiming to reimplement the Minecraft Bedrock 1.16 experience.

## 1. Development Principles

- Write clean, maintainable Rust code.
- Keep modules independent where practical.
- Preserve Android ARM32 and ARM64 compatibility.
- Document public APIs.
- Add tests for new functionality.
- Do not commit copyrighted Minecraft assets or proprietary source code without authorization.

## 2. Project Structure

- `mcpre-core`: Core game engine
- `mcpre-world`: World and chunk systems
- `mcpre-renderer`: Graphics engine
- `mcpre-network`: Multiplayer networking
- `mcpre-platform-android`: Android native integration

## 3. Code Standards

- Use Rust stable.
- Run `cargo fmt` before submitting changes.
- Run `cargo test --workspace`.
- Avoid unnecessary dependencies.
- Handle errors instead of silently ignoring them.

## 4. Pull Requests

1. Fork the repository.
2. Create a feature branch.
3. Make your changes.
4. Run formatting and tests.
5. Submit a pull request with a clear description.

## 5. Bug Reports

Include:
- Device and Android version
- CPU architecture
- Steps to reproduce
- Expected behavior
- Actual behavior
- Relevant logs

## 6. Licensing

By contributing, you agree that your original contributions may be distributed under the project's MIT License, subject to applicable third-party licenses.

## 7. Respect and Collaboration

Be respectful, constructive and welcoming to other contributors.

Thank you for helping build MCPRE!
