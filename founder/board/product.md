# Product lens
Score: 5 | Vote: FUND IF

## What is strong
- **Real craft in the unseen foundation:** Shipping V1–V4 locally with Rust/Axum, an `rmcp` MCP server, SHA-256 hashed API keys, payload limits, duplicate protection, rate limiting, and an immutable `agent_request_events` audit log shows technical discipline rather than fragile prototype shortcuts.
- **A clear seed of a sharper product:** Restricting interactions to five bounded, structured capabilities (`submit_enquiry`, `request_quotation`, `ask_question`, `request_appointment`, `request_additional_info`) shows an instinct to replace messy, open-ended scraping and cold emails with predictable structure.

## What would kill it (the top 3, most dangerous first)
1. **Built from the infrastructure out, not from the experience back:** The product exposes scanners, readiness scores, API keys, OpenAPI docs, permissions, capability schemas, and a new inbox—yet fails the basic experience test the founder already flagged: if an agent can email `info@business.com`, why should a busy agency log into yet another dashboard to reply manually? If replies are slow or require manual work in a separate tool, both the AI user waiting in chat and the business owner experience friction worse than email or a native web form.
2. **Severe seams on both ends of the interaction:** The Product lens looks for an end-to-end owned experience. Here, AgentLayer sits as a thin middle layer between external AI clients it does not control (Claude Desktop, Cursor, custom agents) and business workflows it does not own (email threads, calendars, quoting tools, CRMs). Every handoff—from website scan to verified truth, from agent call to human reply, and from notification back to the dashboard—is a seam where trust and speed break.
3. **Lack of focus before a single live customer:** For a solo pre-launch builder, V1–V4 already packs in a directory, website/LLM scanner, readiness score, REST API, MCP server, agent auth/rate-limiting, five capability types, and an inbox. Too many surfaces diluted across two sides before proving one core loop brilliantly will overwhelm onboarding and obscure what the product actually is in one sentence.

## The questions I would ask the founder
- **The one-sentence test:** Strip away the scanner, readiness score, directory, and API jargon—what is the single thing AgentLayer does for an agency in one plain sentence?
- **The first five minutes:** Walk me through minute one to minute five for a real agency owner and for a real Claude Desktop / Cursor user. Where do they get a win without reading docs or configuring schemas?
- **What would you cut right now:** Which parts of V1–V4 (e.g., readiness score, public directory, manual capability setup, or multiple request types) can be cut so one workflow—say, structured, spam-screened quote requests—feels effortless?
- **Closing the reply seam:** How does a business reply without living in a new AgentLayer inbox (e.g., replying straight from email/Slack/CRM or instant auto-responses from verified capability rules)?
- **Missing numbers (open questions):**
  - How many minutes does it take a non-technical agency owner to go from landing page to a verified, agent-ready workflow?
  - What is the acceptable response time for an AI user before they abandon an asynchronous request?
  - How many real agencies and agent builders have committed to testing the prototype, and what share of inbound requests require custom human replies versus structured pre-approved answers?

## If FUND IF: the conditions
- **Cut to one core experience before spending the \$1,000 deployment budget:** Pick one capability (such as structured quote or enquiry intake for service agencies) and make the first five minutes zero-friction; defer or hide non-essential surfaces (readiness scores, broad directory browsing, extra request types) until that loop works end-to-end.
- **Eliminate the "another inbox" seam:** Design the reply flow around where the business already works (e.g., structured email/webhook round-trips or pre-configured instant answers) so an agency never has to babysit a separate dashboard just to answer an AI agent.
- **Prove the full loop live with real users before raising pre-seed:** Put the deployed prototype in front of a small cohort of real agencies and real MCP/agent users, measure end-to-end completion time and repeat usage versus `info@business.com`, and verify that both sides experience a noticeably simpler, cleaner workflow before hiring or scaling.
