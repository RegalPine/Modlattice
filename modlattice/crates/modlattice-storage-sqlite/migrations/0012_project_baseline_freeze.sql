-- B07 §7：Project Baseline 真冻结落库补全。
-- 0010 只建了 project_baselines 的结构骨架（本批接入业务写入）。这里补齐 §7 要求的
-- 全量冻结事实：Artifact 摘要集合、Build/Test 执行引用、Verification 证据集合、
-- 整体确定性冻结摘要与业务验证闸门。追加列，不删旧库、不改旧列语义。

ALTER TABLE project_baselines ADD COLUMN artifact_digests TEXT NOT NULL DEFAULT '[]';
ALTER TABLE project_baselines ADD COLUMN build_execution_ref TEXT;
ALTER TABLE project_baselines ADD COLUMN test_execution_ref TEXT;
ALTER TABLE project_baselines ADD COLUMN verification_evidence_ids TEXT NOT NULL DEFAULT '[]';
ALTER TABLE project_baselines ADD COLUMN frozen_digest TEXT NOT NULL DEFAULT '';
ALTER TABLE project_baselines ADD COLUMN verified INTEGER NOT NULL DEFAULT 0;
