# Competitor & Replacement Analysis: AgentLayer

## Does Sellbird (`ethanplusai/sellbird`) replace AgentLayer?

**No.** Sellbird solves the **opposite side** of communication:
- **Sellbird** is an **outbound cold-outreach agent**: you use it to find prospects via OpenStreetMap, scrape their websites, verify their emails, and send *them* personalized sales pitches using your local Claude/Codex subscription ([GitHub](https://github.com/ethanplusai/sellbird)).
- **AgentLayer** is an **inbound AI readiness & auto-reply layer**: it lets *buyer* AI assistants (Claude, ChatGPT, custom agents) look up a business's verified prices/hours/capabilities (`POST /api/agent/query` + MCP), get cited answers instantly, and escalate to the owner's email only when needed.

Sellbird has **no** inbound buyer Q&A, **no** MCP server for customers querying your business, **no** structured capability permissions, and **no** timeout/alternative routing. If anything, Sellbird-style outbound bots are one reason businesses need AgentLayer's anti-spam & schema gate.

*(Note: one architectural pattern worth borrowing from Sellbird is its $0/minimal-API philosophy—separating deterministic code in Rust/Postgres from LLM judgment calls, which we already adopted in `POST /api/agent/query`.)*

---

## Competitor Map (`/founder-competitors`)

| Name | Type | Channel | Comparable Price | What It Sells |
| :--- | :--- | :--- | :--- | :--- |
| **BusinessMCP** | Direct | Hosted MCP | \$99–\$499/mo (typical MCP tier) | Hosted MCP endpoints connecting business data/CRMs to AI agents |
| **LLM Submitter / llms.txt tools** | Indirect | AIO / SEO | \$50–\$199/mo | `llms.txt` generation, readiness audits, citation tracking |
| **Mintlify / GitBook** | Indirect | Docs SaaS | Free–\$150+/mo | Hosted docs with auto-generated `llms.txt` |
| **Sellbird** (`ethanplusai/sellbird`) | Adjacent | Local CLI | \$0 (uses Claude/Codex plan) | Outbound B2B cold prospecting & email drafting |
| **Web Contact Form + `info@` Email** | Substitute | Every site | \$0–\$6/mo | Manual human enquiry inbox |

## Price Range
- **Lowest:** \$0 (`info@` email, open-source Sellbird, basic `llms.txt` generators)
- **Median:** \$50–\$99/mo (`llms.txt` / starter MCP platforms)
- **Highest:** \$199–\$499+/mo (agency/enterprise MCP & workflow platforms)

## The Gap AgentLayer Can Own
1. **Static `llms.txt` tools** only publish passive text files—they **cannot** answer a live buyer question with citations, enforce per-agent permissions, or escalate to an owner's email.
2. **Developer MCP platforms** require engineering setup and charge \$99–\$499/mo—too heavy for clinics, agencies, and local service businesses.
3. **Sellbird** is outbound sales, not inbound customer readiness.

**Your wedge:** **1-URL setup -> verified website Q&A (`POST /api/agent/query`) -> direct reply-by-email (no new dashboard)** for non-technical service businesses.

## Biggest Threat
- **Website builders / CMS plugins** (Webflow, WordPress/Yoast, Shopify, Mintlify) adding built-in `llms.txt` + auto-Q&A endpoints natively, or **Google Business Profile / Apple Business Connect** exposing structured Q&A directly to AI assistants.
