# Architecture

NEXUS AI is a Rust-first, local-first Windows desktop application.

- UI: Dioxus 0.7 desktop.
- Core logic: Rust modules, extracted into crates as boundaries mature.
- Local inference runtime: Ollama over loopback HTTP at `127.0.0.1:11434`.
- Persistence: SQLite is planned; this initial commit does not persist user data.
- Cloud inference: optional future adapters; local inference remains the default.

The current Ollama integration calls `GET /api/tags` to check availability and list installed models. It does not send prompts, resumes, or transcripts.

## Security boundaries

- Connect only to the local Ollama endpoint in this milestone.
- Never commit provider credentials.
- Never capture microphone or system audio without explicit action and visible recording state.
- Never send private documents or transcripts to cloud providers without clear consent.
