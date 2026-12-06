-- AgentLayer Version 5: Direct Reply-by-Email Single-Use Request Tokens

ALTER TABLE agent_requests
  ADD COLUMN IF NOT EXISTS reply_token TEXT UNIQUE;

CREATE INDEX IF NOT EXISTS idx_agent_requests_reply_token
  ON agent_requests(reply_token)
  WHERE reply_token IS NOT NULL;
