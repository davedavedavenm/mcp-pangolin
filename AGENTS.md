# AGENTS.md — MCP Pangolin

Rust MCP server that exposes the Pangolin Integration API as MCP tools.

Read [DECISIONS.md](DECISIONS.md) before starting work — settled, closed
questions. Check before proposing to change or redo something.

## Scope

- Rust server code, OpenAPI/tool generation assets, tests, and docs for MCP Pangolin.
- Do not commit Pangolin API keys, live environment files, or local build artifacts.

## MCPProxy / Tool Surfaces

- Use the MCPProxy instance local to where the agent is running. Windows normally uses `http://127.0.0.1:8080/mcp`; `khpi5` uses `http://127.0.0.1:9092` for work started on that host.
- Discover tools before calling them and use exact `server:tool` names.
- When testing this MCP server, distinguish the local source repo from the registered upstream named `pangolin`.
- Use read-only mode where possible for live Pangolin checks. Do not mutate Pangolin resources without explicit task scope and a rollback path.
- Nango and Appwrite are not primary for this repo.

## Core Rules

1. Run Rust formatting/build/tests for code changes.
2. Keep generated API/tool changes tied to the source OpenAPI/spec update.
3. Stage only intentional files; never `git add -A`.

