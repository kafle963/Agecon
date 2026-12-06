# AgentLayer

- **What it is**: Agent-to-business interaction infrastructure (Rust/Axum REST API, `rmcp` MCP server, PostgreSQL, and Next.js dashboard) that lets external AI agents discover verified businesses, check their approved capabilities, submit structured requests, and retrieve business responses.
- **Who it is for**:
  - **Supply side (Paying customers)**: Service businesses and digital/creator agencies (e.g., marketing agencies, B2B service vendors) that want qualified, spam-free leads from AI assistants without building their own MCP server or agent integration.
  - **Demand side (API/MCP users)**: AI agent developers and end-users on MCP-compatible assistants (Claude Desktop, Cursor, custom agents).
- **What it sells, at what price**:
  - Business SaaS Pro subscription (working target: \$29/month per business for verified discovery, capability controls, Gmail/webhook lead notifications, and interaction inbox; free basic tier for initial listing).
- **Where and how**: Online globally via hosted web dashboard, REST API (`/api/agent/*`), and MCP server (`agentlayer_mcp`); businesses onboard by scanning their website or creating a profile manually, then enabling capabilities.
- **Budget and constraints**:
  - Solo technical founder; core V1–V4 full-stack platform is already built locally (Rust + Next.js + Supabase).
  - Current prototype deployment budget target: \$1,000 for cloud hosting/tooling (Vercel Pro, Supabase Pro, Fly.io/Railway, Upstash Redis, Resend, domain), before raising a pre-seed round to hire a small team.
