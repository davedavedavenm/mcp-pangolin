# AGENTS.md — MCP Pangolin

Rust MCP server that exposes the Pangolin Integration API as MCP tools.

Read [DECISIONS.md](DECISIONS.md) before starting work — settled, closed
questions. Check before proposing to change or redo something.

## Scope

- Rust server code, OpenAPI/tool generation assets, tests, and docs for MCP Pangolin.
- Do not commit Pangolin API keys, live environment files, or local build artifacts.

## MCPProxy / Tool Surfaces

- Use the MCPProxy instance local to where the agent is running. Windows normally uses `http://127.0.0.1:8080/mcp`; `khpi5` uses `http://127.0.0.1:9092` for work started on that host.
- **Tool discovery is mandatory, not optional.** Do not assume a tool exists or doesn't exist — call `retrieve_tools` on the local MCPProxy at the moment you need a capability. Call exact `server:tool` names and verify the server name before every call, especially before any write.
- When testing this MCP server, distinguish the local source repo from the registered upstream named `pangolin`.
- Use read-only mode where possible for live Pangolin checks. Do not mutate Pangolin resources without explicit task scope and a rollback path.
- Nango and Appwrite are not primary for this repo.

### Signed-in Edge Browser (Windows MCPProxy only)
For authenticated-browser tasks (the Pangolin admin/SSO dashboard, signed-in sites), use the MCPProxy upstream `playwright-edge` — Microsoft's official Playwright Extension attached to the live Edge `Default` profile (`David M` / `davidm@live.co.uk`). **This route exists only on the Windows MCPProxy (`http://127.0.0.1:8080/mcp`) — khpi5 has no signed-in browser route.** Never use Edge debugging mode, port 9222, or profile clones. Canonical runbook: `C:\Users\Dave\repos\windows\mcpproxy\signed-in-edge-automation.md`; prove health with `Test-SignedInEdgeAutomation.ps1 -RequireLiveProof` before first use (operational, full gate + authenticated identity readback verified 2026-08-30).

## Core Rules

1. Run Rust formatting/build/tests for code changes.
2. Keep generated API/tool changes tied to the source OpenAPI/spec update.
3. Stage only intentional files; never `git add -A`.

