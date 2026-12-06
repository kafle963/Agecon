-- AgentLayer Version 4 Migration: Business Capability Registry, Agent Request Engine,
-- Business Responses, and Immutable Request Event History.
-- Additive only: preserves all V1, V2, and V3 tables and data.

CREATE TABLE IF NOT EXISTS business_capabilities (
    id UUID PRIMARY KEY,
    business_id UUID NOT NULL REFERENCES businesses(id) ON DELETE CASCADE,
    capability_type TEXT NOT NULL CHECK (
        capability_type IN (
            'submit_enquiry',
            'request_quotation',
            'ask_question',
            'request_appointment',
            'request_additional_info'
        )
    ),
    name TEXT NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    input_schema JSONB NOT NULL,
    required_fields JSONB NOT NULL DEFAULT '[]'::jsonb,
    optional_fields JSONB NOT NULL DEFAULT '[]'::jsonb,
    is_enabled BOOLEAN NOT NULL DEFAULT TRUE,
    owner_approved BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (business_id, capability_type)
);

CREATE INDEX IF NOT EXISTS idx_business_capabilities_business_id
    ON business_capabilities(business_id);

CREATE INDEX IF NOT EXISTS idx_business_capabilities_enabled
    ON business_capabilities(business_id, is_enabled, owner_approved);

CREATE TABLE IF NOT EXISTS agent_requests (
    id UUID PRIMARY KEY,
    agent_id UUID NOT NULL REFERENCES registered_agents(id) ON DELETE CASCADE,
    business_id UUID NOT NULL REFERENCES businesses(id) ON DELETE CASCADE,
    capability_id UUID NOT NULL REFERENCES business_capabilities(id) ON DELETE RESTRICT,
    request_type TEXT NOT NULL CHECK (
        request_type IN (
            'submit_enquiry',
            'request_quotation',
            'ask_question',
            'request_appointment',
            'request_additional_info'
        )
    ),
    payload JSONB NOT NULL,
    payload_hash TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'submitted' CHECK (
        status IN (
            'submitted',
            'under_review',
            'accepted',
            'rejected',
            'answered',
            'closed'
        )
    ),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_agent_requests_agent_id
    ON agent_requests(agent_id, created_at DESC);

CREATE INDEX IF NOT EXISTS idx_agent_requests_business_id
    ON agent_requests(business_id, created_at DESC);

CREATE INDEX IF NOT EXISTS idx_agent_requests_status
    ON agent_requests(status, created_at DESC);

CREATE INDEX IF NOT EXISTS idx_agent_requests_dedup
    ON agent_requests(agent_id, business_id, capability_id, payload_hash, created_at DESC);

CREATE TABLE IF NOT EXISTS agent_responses (
    id UUID PRIMARY KEY,
    request_id UUID NOT NULL REFERENCES agent_requests(id) ON DELETE CASCADE,
    business_id UUID NOT NULL REFERENCES businesses(id) ON DELETE CASCADE,
    content TEXT NOT NULL,
    responding_user_id TEXT NOT NULL DEFAULT 'business_owner',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_agent_responses_request_id
    ON agent_responses(request_id, created_at ASC);

CREATE INDEX IF NOT EXISTS idx_agent_responses_business_id
    ON agent_responses(business_id);

CREATE TABLE IF NOT EXISTS agent_request_events (
    id UUID PRIMARY KEY,
    request_id UUID NOT NULL REFERENCES agent_requests(id) ON DELETE CASCADE,
    actor_type TEXT NOT NULL CHECK (actor_type IN ('agent', 'business_owner', 'system')),
    actor_id TEXT NOT NULL,
    event_type TEXT NOT NULL CHECK (
        event_type IN (
            'request_submitted',
            'request_under_review',
            'request_accepted',
            'request_rejected',
            'response_created',
            'request_closed'
        )
    ),
    metadata JSONB NOT NULL DEFAULT '{}'::jsonb,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_agent_request_events_request_id
    ON agent_request_events(request_id, created_at ASC);
