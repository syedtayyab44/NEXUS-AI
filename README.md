# NEXUS AI

A local-first AI workspace for career preparation, resume analysis, and interview practice.

> **Current status:** Desktop foundation in progress. The first milestone establishes the Dioxus desktop shell. AI inference, document parsing, transcription, and persistence will be implemented in subsequent milestones; they are not represented as complete yet.

## Product direction

- Windows desktop first; mobile targets are intentionally deferred.
- Rust + Dioxus 0.7 UI.
- Local-first data architecture with SQLite planned.
- Hybrid AI: local inference by default, optional user-configured cloud providers.
- Apache-2.0 project license.

## Desktop development

Prerequisites: Rust stable, Visual Studio Build Tools with the Desktop development with C++ workload, and Microsoft Edge WebView2 Runtime.

```powershell
rustup update stable
rustup target add x86_64-pc-windows-msvc
cargo install dioxus-cli --locked
dx --version
dx serve --desktop
```

## Roadmap

1. Desktop application shell and navigation.
2. Local settings and SQLite persistence.
3. Ollama local AI provider and optional cloud adapters.
4. Resume and job-description analysis.
5. Interview practice and speech transcription.
6. Packaging, security review, and release automation.
7. Android and iOS only after the desktop milestone is stable.

See [docs/ROADMAP.md](docs/ROADMAP.md) and [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).
