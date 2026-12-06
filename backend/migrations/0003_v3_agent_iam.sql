-- AgentLayer Version 3 Migration: Agent Identity, Hashed API Keys, Permissions & Usage Tracking
-- Additive only: preserves all Version 1 and Version 2 tables and data.

CREATE TABLE IF NOT EXISTS registered_agents (
    id UUID PRIMARY KEY,
    name TEXT NOT NULL,
    description TEXT,
    developer_name TEXT NOT NULL,
    developer_email TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'active',
    rate_limit_per_minute INTEGER NOT NULL DEFAULT 60,
    request_count BIGINT NOT NULL DEFAULT 0,
    last_used_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS agent_api_keys (
    id UUID PRIMARY KEY,
    agent_id UUID NOT NULL REFERENCES registered_agents(id) ON DELETE CASCADE,
    key_prefix TEXT NOT NULL,
    key_hash TEXT NOT NULL UNIQUE,
    status TEXT NOT NULL DEFAULT 'active',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    revoked_at TIMESTAMPTZ,
    last_used_at TIMESTAMPTZ
);

CREATE INDEX IF NOT EXISTS idx_agent_api_keys_agent_id ON agent_api_keys(agent_id);
CREATE INDEX IF NOT EXISTS idx_agent_api_keys_key_hash ON agent_api_keys(key_hash);

CREATE TABLE IF NOT EXISTS business_agent_permissions (
    id UUID PRIMARY KEY,
    business_id UUID NOT NULL REFERENCES businesses(id) ON DELETE CASCADE,
    agent_id UUID NOT NULL REFERENCES registered_agents(id) ON DELETE CASCADE,
    is_allowed BOOLEAN NOT NULL DEFAULT FALSE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (business_id, agent_id)
);

CREATE INDEX IF NOT EXISTS idx_bap_business_id ON business_agent_permissions(business_id);
CREATE INDEX IF NOT EXISTS idx_bap_agent_id ON business_agent_permissions(agent_id);

ALTER TABLE agent_activity_logs
    ADD COLUMN IF NOT EXISTS agent_id UUID REFERENCES registered_agents(id) ON DELETE SET NULL;

CREATE INDEX IF NOT EXISTS idx_agent_activity_agent_id ON agent_activity_logs(agent_id);
