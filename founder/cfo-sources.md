# CFO Input Sources & Assumptions

All costs are in USD before sales tax/VAT. Estimates are explicitly marked.

## Price
- **\$29.00 / client-month** — Working Pro tier target from `founder/idea.md` (unvalidated; board flagged for testing at higher value-backed tiers).

## Variable Costs (per paying business per month)
- **Stripe card fee (\$1.14)**: Published Stripe US standard online card rate (`2.9% + \$0.30` on `\$29.00` = `\$0.841 + \$0.30 = \$1.14`).
- **Transactional email share (\$0.15, estimate)**: Assumes ~150 agent notifications/month per active business amortized above Resend's free tier.
- **LLM scan amortized share (\$0.25, estimate)**: Assumes 1–2 optional LLM-assisted profile scans/month per business; deterministic HTML fallback is \$0.

## Fixed Monthly Infrastructure Costs (\$80.00 / month total; founder salary = \$0)
- **Fly.io (\$15.00, estimate)**: Always-on Rust API + hosted MCP machine (256MB–1GB RAM).
- **Vercel Pro (\$20.00)**: Published Vercel Pro seat price (`\$20/mo`).
- **Supabase Pro (\$25.00)**: Published Supabase Pro organization price (`\$25/mo`).
- **Upstash Redis (\$10.00)**: Published Upstash fixed 250MB plan (`\$10/mo`).
- **Resend + Monitoring buffer (\$10.00, estimate)**: Buffer for overages/alerts alongside free tiers.
- **Note**: This model assumes solo-founder sweat equity (`\$0` founder salary). Adding a hired engineer or sales lead changes fixed monthly burn significantly.

## Startup Spend (\$200.00 total — within the \$1,000 prototype budget)
- **Domain (\$20.00, estimate)**: Cloudflare Registrar `.com`/`.dev` annual registration.
- **Initial LLM credits (\$20.00, estimate)**: Pre-funded scan credits.
- **Demo & outreach (\$160.00, estimate)**: Screen recording/assets and initial pilot outreach, leaving ~\$800 cash buffer from the \$1,000 prototype budget.

## Volume & Ramp
- **`days_per_month = 1`** so each unit directly represents active paying businesses per month.
- **`plan_per_day = 30`**: 30 active paying businesses (`\$870/mo` MRR).
- **`ramp_per_day`**: `[0, 2, 4, 7, 10, 14, 18, 22, 26, 30, 35, 40]` paying businesses across Months 1–12 (estimate; assumes Month 1 is free pilot/deployment).
