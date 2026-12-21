-- §十一 A3（承接 B10 缺口 1）：单库应用层租户作用域的落库前提。
--
-- 背景（盘点结论，2026-12-21）：存储收敛为 SQLite 单库后，数据库层 RLS 兜底随 PG 方案
-- 一并移除（计划 §一 明确接受的缺口）。而 0001~0014 里只有 `tenants.tenant_id`（主键）与
-- `0013` 的 `dispatch_queue.tenant_id` 两处租户列——**executions 表没有租户归属**，
-- 于是「按租户强制作用域读」在 SQL 层无从下推，B03 §6 遗留的「ExecutionDraft 接入真实
-- 租户记录」也一直没落库（`ExecutionDraft.tenant_id` 只活在内存里）。
--
-- 本脚本只补**今天已有权威租户来源**的链路，不给还没有来源的表挂空列：
-- 受理入口的 `AcceptCommand.tenant_id: TenantId` 是必填且已在 dispatch_queue 落库，
-- 故 executions 用同一身份归属，跨租户拒绝用例才能对真实行下结论。
-- projects/models/approvals 等根表在领域记录里尚无租户来源（kernel `ExecutionContext`
-- 不携带 TenantId、`IdentityContextBuilder` 也不设租户），给它们加列只能填常量，
-- 属装饰性隔离，故本批不加，残余缺口在 RISK-LEDGER 单列跟踪。
--
-- NULL 语义（刻意保留，不做回填）：本脚本之前落库的历史行 tenant_id 为 NULL，读侧按
-- 「无主遗留行」处理——作用域查询一律排除，不猜测归属，也不因为「反正只有租户 1」而放行。
ALTER TABLE executions ADD COLUMN tenant_id TEXT;

-- 作用域读的下推索引：`WHERE tenant_id = ? ORDER BY started_at` 是列表页的形状。
CREATE INDEX IF NOT EXISTS ix_executions_tenant ON executions (tenant_id, started_at);

-- 租户预算计数的下推索引：`count_in_flight_for_tenant` 每次受理都要跑，
-- 业务饱和时它落在控制路径上（查询／取消的可用性依赖它），全表扫不可接受。
CREATE INDEX IF NOT EXISTS ix_dispatch_tenant ON dispatch_queue (tenant_id, state);
