-- AgentLayer Version 2 Migration: Public Discovery & Agent Activity Audit Logs
-- Additive only: preserves all Version 1 tables and existing data.

ALTER TABLE businesses
    ADD COLUMN IF NOT EXISTS is_publicly_discoverable BOOLEAN NOT NULL DEFAULT FALSE,
    ADD COLUMN IF NOT EXISTS public_slug TEXT;

CREATE UNIQUE INDEX IF NOT EXISTS idx_businesses_public_slug
    ON businesses(public_slug)
    WHERE public_slug IS NOT NULL;

CREATE TABLE IF NOT EXISTS agent_activity_logs (
    id UUID PRIMARY KEY,
    business_id UUID REFERENCES businesses(id) ON DELETE SET NULL,
    interface_type TEXT NOT NULL,
    endpoint_or_tool TEXT NOT NULL,
    outcome TEXT NOT NULL,
    status_code INTEGER NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_agent_activity_created_at
    ON agent_activity_logs(created_at DESC);

CREATE INDEX IF NOT EXISTS idx_agent_activity_business_id
    ON agent_activity_logs(business_id);
