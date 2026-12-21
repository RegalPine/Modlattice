-- 0014: 审批决定留痕（完整 P0 收口 B11 剩余 §1；ARCH-012 §9、B03 §4）。
-- 只追加：approvals.decided_by 列。

-- 0006 建表时 approvals 只有 approver_id（**指定**审批人）与 decided_at（决策时刻），
-- 没有「实际作出决定的主体」列。R3 审批要能对外回答「谁批准的」，
-- 拿 approver_id 冒充 decided_by 等于替没做决定的主体签名字，属伪造审计事实，
-- 故此处补列，由 ApprovalRepository::decide 在写入决定的同一条语句内落库。
-- 历史行保持 NULL：读作「决定主体未留痕」，不回填猜测值。
ALTER TABLE approvals ADD COLUMN decided_by TEXT;

-- 审计检索：按决定主体回查其批准过的记录。
CREATE INDEX IF NOT EXISTS ix_approvals_decided_by ON approvals(decided_by);
