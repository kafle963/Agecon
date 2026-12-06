-- AgentLayer Version 5: Website-First Full-Text Search & Query Accuracy Log

ALTER TABLE business_services
  ADD COLUMN IF NOT EXISTS tsv tsvector
  GENERATED ALWAYS AS (
    to_tsvector(
      'english',
      coalesce(name, '') || ' ' || coalesce(description, '') || ' ' || coalesce(pricing, '')
    )
  ) STORED;

CREATE INDEX IF NOT EXISTS idx_business_services_tsv
  ON business_services USING GIN (tsv);

ALTER TABLE business_faqs
  ADD COLUMN IF NOT EXISTS tsv tsvector
  GENERATED ALWAYS AS (
    to_tsvector(
      'english',
      coalesce(question, '') || ' ' || coalesce(answer, '')
    )
  ) STORED;

CREATE INDEX IF NOT EXISTS idx_business_faqs_tsv
  ON business_faqs USING GIN (tsv);

ALTER TABLE extracted_sources
  ADD COLUMN IF NOT EXISTS tsv tsvector
  GENERATED ALWAYS AS (
    to_tsvector(
      'english',
      coalesce(field_name, '') || ' ' || coalesce(excerpt, '')
    )
  ) STORED;

CREATE INDEX IF NOT EXISTS idx_extracted_sources_tsv
  ON extracted_sources USING GIN (tsv);

CREATE TABLE IF NOT EXISTS agent_query_logs (
    id UUID PRIMARY KEY,
    business_id UUID NOT NULL REFERENCES businesses(id) ON DELETE CASCADE,
    agent_id UUID,
    question TEXT NOT NULL,
    retrieved_fact_ids JSONB NOT NULL DEFAULT '[]'::jsonb,
    answer TEXT,
    sources JSONB NOT NULL DEFAULT '[]'::jsonb,
    answered BOOLEAN NOT NULL DEFAULT FALSE,
    needs_owner BOOLEAN NOT NULL DEFAULT FALSE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_agent_query_logs_business_id
  ON agent_query_logs(business_id, created_at DESC);
