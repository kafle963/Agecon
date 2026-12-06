# AgentLayer — Version 3 (Agent Identity, Authentication & Permissions)

AgentLayer is an **Agent Enablement Platform** that scans public business websites, structures their information into verified profiles, and exposes approved business data to external AI agents via standardized REST and MCP interfaces—without replacing the business's existing website.

---

## Current Project Stage

**Status:** **Version 3 (Agent Identity, Authentication & Permissions) Complete & Running Locally**

- **Version 1 (v0.1 Foundation):** Website scanner (`robots.txt`, `sitemap.xml`, SSRF protection), `scraper` HTML parser, Google Gemini (`gemini-3-flash-preview`) extraction + metadata fallback, PostgreSQL/Supabase storage, Business Profile Editor, Agent Readiness, and macOS-inspired Light/Dark/System UI.
- **Version 2 (v0.2 Agent Connectivity):** Standardized read-only Agent REST API (`/api/agent/*`), public discoverability (`is_publicly_discoverable` + `public_slug`), Public Business Directory (`/directory`), `llms.txt`, Schema.org JSON-LD, optional read-only MCP Server (`rmcp 3.12`), independent REST test client (`agent_test_client`), and Agent Connectivity dashboard pages.
- **Version 3 (v0.3 Agent IAM):**
  - Agent Registry (`POST /api/agents`, `GET /api/agents`, `GET /api/agents/{id}`)
  - Cryptographically hashed API keys (`agl_live_...`, SHA-256 stored in `agent_api_keys`, plaintext shown **once** on creation/rotation)
  - Key rotation (`POST /api/agents/{id}/rotate-key`) and revocation (`POST /api/agents/{id}/revoke`)
  - Business-level permissions (`GET /api/businesses/{id}/permissions`, `PUT /api/businesses/{id}/permissions/{agent_id}`)
  - Per-agent rate limiting & usage tracking (`GET /api/agents/{id}/usage`, `request_count`, `agent_activity_logs.agent_id`)
  - Frontend **Registered Agents** (`/agents`), **Agent Details** (`/agents/[id]`), **Access Permissions** in Business Profile, and authenticated **Integration Testing** (`X-Agent-Key`).

---

## Architecture Overview

```text
External AI Agent / Client
   ├── REST (HTTP/JSON) ──▶ Axum /api/agent/* & /api/directory/* ──┐
   └── MCP (stdio)      ──▶ agentlayer_mcp (rmcp 3.12)           ──┼──▶ PostgreSQL / Supabase
                                                                   │    (Approved & Discoverable
Business Owner UI (Next.js) ──▶ Axum /api/* & /api/connectivity/* ─┘     Data Only)
```

---

## Version 2 REST API Endpoints

All `/api/agent/*` endpoints are **read-only**, rate-limited (60 req/min), logged to `agent_activity_logs`, and return **only approved information**. Unapproved businesses return `403 Forbidden`; missing IDs return `404 Not Found`.

| Endpoint | Description |
| --- | --- |
| `GET /api/agent/businesses` | Paginated directory of businesses where `is_approved = true` AND `is_publicly_discoverable = true`. Supports `page`, `page_size` (1–50), `q`, `industry`, `service`. |
| `GET /api/agent/businesses/{business_id}` | Approved business profile (name, website, description, industry, location, contact, hours, social links). |
| `GET /api/agent/businesses/{business_id}/services` | Approved services offered by the business. |
| `GET /api/agent/businesses/{business_id}/pricing` | Publicly approved pricing items (omits services without public pricing). |
| `GET /api/agent/businesses/{business_id}/portfolio` | Approved portfolio entries. |
| `GET /api/agent/businesses/{business_id}/faqs` | Approved frequently asked questions. |
| `GET /llms.txt` | Machine-readable index of AgentLayer interfaces and publicly discoverable businesses. |
| `GET /api/directory` | Public directory listing (supports `q`, `industry`, `service`, `page`, `page_size`). |
| `GET /api/directory/{slug_or_id}` | Full public business detail by `public_slug` or UUID. |
| `GET /api/directory/{slug_or_id}/schema.json` | Schema.org JSON-LD (`Organization` + `makesOffer`) representation. |
| `GET /api/connectivity/overview` | Real-time status of Agent API, MCP server, approved/discoverable counts, and recent activity. |
| `GET /api/connectivity/activity` | Recent audit logs from `agent_activity_logs`. |

### Example Request & Response

```bash
curl "http://127.0.0.1:8000/api/agent/businesses?page=1&page_size=5&q=bakery"
```

```json
{
  "items": [
    {
      "id": "5c2306f7-17fc-4481-9bb7-4fa230977a1b",
      "slug": "northwind-bakery-5c2306",
      "name": "Northwind Bakery",
      "website_url": "https://northwind.example",
      "description": "Artisan sourdough and pastries.",
      "industry": "Food & Beverage",
      "location": "Portland, OR",
      "updated_at": "2026-12-01T04:00:00Z"
    }
  ],
  "page": 1,
  "page_size": 5,
  "total": 1
}
```

---

## Public Discoverability Rules

Approval and discoverability are **separate controls** in the Business Profile Editor:
1. **`is_approved`:** Allows external retrieval via `/api/businesses/{id}/public.json` and `/api/agent/businesses/{id}*` when the agent already knows the business ID.
2. **`is_publicly_discoverable`:** Explicit owner opt-in required for the business to appear in `GET /api/agent/businesses`, `GET /api/directory`, `GET /llms.txt`, and `search_businesses`.

---

## Optional MCP Server (`rmcp 3.12`)

AgentLayer provides a **read-only** Model Context Protocol server over **stdio transport** (`backend/src/bin/agentlayer_mcp.rs`).

> **Note:** External AI agents do not automatically discover local MCP servers. A compatible MCP client (such as Claude Desktop, Cursor, or an `rmcp` client) must be explicitly configured to launch `agentlayer_mcp`.

### Exposed Read-Only Tools
1. `get_business_info` (`business_id`) — Approved business profile.
2. `get_business_services` (`business_id`) — Approved services.
3. `get_business_pricing` (`business_id`) — Publicly approved pricing.
4. `get_business_portfolio` (`business_id`) — Approved portfolio items.
5. `get_business_faqs` (`business_id`) — Approved FAQs.
6. `search_businesses` (`query`, `industry`, `service`, `page`, `page_size`) — Searches publicly discoverable, approved businesses.

### Running the MCP Server
```powershell
cd backend
cargo run --bin agentlayer_mcp
```

Example MCP client configuration (`mcpServers`):
```json
{
  "mcpServers": {
    "agentlayer": {
      "command": "cargo",
      "args": ["run", "--quiet", "--manifest-path", "C:/Users/a/Desktop/memes/backend/Cargo.toml", "--bin", "agentlayer_mcp"]
    }
  }
}
```

---

## Security Boundaries & Limitations (Version 2)

- **Read-Only External Access:** No bookings, payments, or profile-mutating operations are exposed to external agents.
- **Strict Approval & Visibility Filtering:** Unapproved profiles (`is_approved = false`) return `403 Forbidden`; non-discoverable profiles are excluded from directory search.
- **No Secret Leakage:** Database URLs, `LLM_API_KEY`, and internal `scan_jobs` / `extracted_sources` are never exposed on `/api/agent/*` or MCP tools.
- **No External Agent Authentication Yet:** Public agent endpoints are unauthenticated and rate-limited (`60 req/min` + `1 MB` body limit). Multi-tenant auth and per-agent API keys are planned for Version 3.

---

## Running & Testing Locally

### 1. Rust Backend & Unit/MCP Tests
```powershell
cd backend
cargo test --offline            # Runs all 17 unit + rmcp integration tests
cargo run --bin agentlayer-backend
```
- Swagger UI: `http://127.0.0.1:8000/docs`
- OpenAPI JSON: `http://127.0.0.1:8000/api/openapi.json`

### 2. Independent REST Test Client
With `agentlayer-backend` running:
```powershell
cd backend
cargo run --bin agent_test_client -- --base-url http://127.0.0.1:8000
```

### 3. Next.js Frontend
```powershell
cd frontend
npm install
npm run build   # TypeScript + ESLint + production route verification
npm run dev     # Starts UI on http://localhost:3000
```
