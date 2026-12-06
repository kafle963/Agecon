# Unit economics: AgentLayer (Pro SaaS — Prototype & Year 1 Plan)

## CFO's Note
- **The margin**: At **\$29.00/client-month**, each paying business leaves **\$27.46** (95% contribution) after \$1.54 in direct variable costs; at the 30-business plan (`\$870/mo` MRR), operating profit margin is **85%** (excluding founder salary).
- **The line to watch**: **Ramp speed & customer acquisition (not server costs)**. Fixed infrastructure is only **\$80/month**, so break-even is just **3 paying businesses**. However, if volume comes in 20% lower (`--volume 0.8`), Year 1 operating profit drops from **\$4,752** to **\$3,609** — and this model assumes **\$0 founder salary**. Hiring even one full-time engineer changes fixed monthly burn from \$80/mo to thousands/month.
- **Cash**: You need **\$305** before the prototype pays for itself (payback in **Month 5** on the base ramp), leaving **\$695** of your **\$1,000** prototype budget untouched as runway/outreach buffer.
- **Three ways to improve the margin (tested with `unit_economics.py`)**:
  1. **Raise price from \$29 to \$79/client-month** (`--price 79.00` — agency/outcome-backed tier): contribution jumps to **\$77.46** (98%), break-even drops to **1.03** businesses (~2 clients), margin at 30 clients rises from **85% to 95%**, payback moves from **Month 5 to Month 3**, and Year 1 operating profit jumps from **\$4,752 to \$15,152**.
  2. **Avoid premature team payroll before 10+ paying pilots**: keeping fixed costs at \$80/mo keeps break-even at 3 clients instead of 100+.
  3. **Use deterministic HTML fallback instead of LLM scans by default**: trims the \$0.25/unit LLM cost toward \$0 on routine profiles.
- **Board conditions check (`founder/board.md`)**: The **\$1,000 prototype budget** easily covers the \$200 startup + \$305 peak cash need, **but** the board's financial conditions (validating CAC, conversion, churn, and 10+ paying pilot businesses before hiring a team) are **not yet met** — all revenue/ramp numbers remain estimates until live pilots run.
- *Disclaimer: Revenue is before sales tax/VAT. This is not financial, tax, or legal advice; have an accountant review corporate structure, payroll, and tax before money moves.*

Every number below comes from the input file. Nothing is looked up or guessed.

## One client-month

| line | per client-month |
| --- | ---: |
| Price | $29.00 |
| Stripe card fee (2.9% + $0.30 on $29) | -$1.14 |
| Transactional email / notification share (est.) | -$0.15 |
| LLM website scan amortized share (est.) | -$0.25 |
| **Contribution** (what each client-month leaves to pay the fixed costs) | **$27.46** (95%) |

## The margin that matters

Fixed costs: $80 a month (Fly.io Rust API + MCP host (est.) $15, Vercel Pro (Next.js frontend) $20, Supabase Pro (PostgreSQL + Auth) $25, Upstash Redis (rate limiting & cache) $10, Resend + monitoring buffer (est.) $10).

- **Break-even: 3 client-months a day.** Below that you lose money every month.
- **Profit margin at your plan** (30 a day): **85%** of every sale, after every cost.
- Capacity: 500 a day.

## Year 1, month by month

| month | client-months a day | revenue | profit | cumulative (after $200 startup) |
| ---: | ---: | ---: | ---: | ---: |
| 1 | 0 | $0 | -$80 | -$280 |
| 2 | 2 | $58 | -$25 | -$305 |
| 3 | 4 | $116 | $30 | -$275 |
| 4 | 7 | $203 | $112 | -$163 |
| 5 | 10 | $290 | $195 | $32 |
| 6 | 14 | $406 | $304 | $336 |
| 7 | 18 | $522 | $414 | $750 |
| 8 | 22 | $638 | $524 | $1,274 |
| 9 | 26 | $754 | $634 | $1,908 |
| 10 | 30 | $870 | $744 | $2,652 |
| 11 | 35 | $1,015 | $881 | $3,533 |
| 12 | 40 | $1,160 | $1,018 | $4,552 |

- **Year 1 operating profit: $4,752** on $6,032 of revenue.
- After the $200 startup spend: $4,552.
- Startup money earned back: month 5.
- Cash you need before it pays for itself: **$305**.

## What if

| scenario | margin at plan | break-even a day | year 1 profit |
| --- | ---: | ---: | ---: |
| Base plan | 85% | 3 | $4,752 |
| Price -10% | 84% | 4 | $4,148 |
| Volume -20% | 83% | 3 | $3,609 |
| Unit costs +15% | 85% | 3 | $4,704 |

No red flags in these numbers. They are only as good as the inputs: check every cost against a real quote.
