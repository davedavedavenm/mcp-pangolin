# Decisions — MCP Pangolin

Settled, closed questions for this repo. Check here before proposing to
change, redo, or re-open something; update this file in the same session a
decision is settled or reversed.

Status values: **Active** · **Superseded** · **Historical**.

---

## Live Pangolin testing — Active

Use read-only mode where possible for live Pangolin checks. Do not mutate
Pangolin resources without explicit task scope and a rollback path.

## Source vs. registered server — Active

When testing this MCP server, distinguish the local source repo from the
upstream server already registered in MCPProxy as `pangolin`. Changes here
aren't live until the registered server is rebuilt/restarted from this
source.
