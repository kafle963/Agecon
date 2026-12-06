---
description: AgentLayer workspace engineering rules, Windows Rust test commands, UI token boundaries, and communication workflow.
---

# AgentLayer Workspace Rules

## 1. Rust Backend (Windows)
- Run unit tests with `cargo test --lib --offline -j 1` inside `backend/` to avoid Windows paging-file exhaustion (`os error 1455`) across parallel test binaries.
- Keep TLS crates (`rustls`, `tokio-rustls`) configured with `default-features = false` and `ring` features so offline builds never require `aws-lc-rs`.
- Never answer `POST /api/agent/query` without at least one verifiable `source_url`; prefer deterministic Postgres full-text matches before calling an LLM.

## 2. Frontend UI & Theme Boundaries
- Console pages (`/overview`, `/businesses`, `/directory`, `/agents`, `/interactions`, `/scanner`, `/settings`, `/readiness`) must use the Dark Shell (`--shell`) + Light Content Cards (`--card` on `--bg`) CSS variables in `frontend/src/app/dusk.css` — never hard-coded Tailwind palette classes (`bg-red-*`, `bg-slate-900`, `bg-[#...]`).
- Keep `/`, `/login`, and `/signup` visually separate from `AppShell` and unmodified unless explicitly requested.
- Run `npm --prefix frontend run build` only after stopping any running `next dev` daemon (shared `.next` cache), then restart `next dev`.

## 3. Workflow & Communication
- After completing any coding milestone, update the progress markdown (`progress_and_v5_plan.md`) and link it in the reply.
- Explain every backend or architectural change in plain, everyday non-coder English.
