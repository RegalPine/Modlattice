-- B03：保留历史记录，新执行原子持久化实际 Handler。
ALTER TABLE executions ADD COLUMN handler_id TEXT;
