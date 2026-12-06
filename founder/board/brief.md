# Board Brief: AgentLayer

Read `founder/idea.md` first. Additional verified context from the founder:

- **Current Product State (Built & Working Locally)**:
  - V1: Website scanner & HTML/optional-LLM business profile extractor + editor + readiness score.
  - V2: Read-only Agent REST API, `rmcp` MCP server, public directory, OpenAPI docs, activity logs.
  - V3: Agent registration, SHA-256 hashed API keys (`agl_live_...`), per-agent rate limiting, business-level agent permissions.
  - V4: Business Capability Registry (5 predefined safe types: `submit_enquiry`, `request_quotation`, `ask_question`, `request_appointment`, `request_additional_info`), Agent Request Engine (schema validation, duplicate protection, 16KB limit), Business Response System, immutable `agent_request_events` audit log, and optional Gmail SMTP notifications.
- **Founder's Core Questions & Concerns**:
  1. Why would a business pay for AgentLayer when an AI agent can just email `info@business.com` directly?
  2. Manually replying to every AI request is impractical if volume is high.
  3. Can we deploy a public prototype for \$1,000, and then raise pre-seed funding to hire a team and scale?
- **Known Infrastructure & Cost Inputs**:
  - Planned public prototype / early seed stack: Fly.io or Railway (\$5–\$45/mo), Vercel Pro (\$20/mo), Supabase Pro (\$25/mo), Upstash Redis (\$0–\$10/mo), Resend (\$0–\$20/mo), domain (\$12–\$70/yr).
  - Prototype deployment budget: \$1,000.
  - No paid customers or revenue yet (pre-launch).
