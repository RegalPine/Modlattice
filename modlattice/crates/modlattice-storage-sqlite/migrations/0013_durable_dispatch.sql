-- B08 §1／§2：持久派发队列（durable dispatch）。
-- 异步受理入口在身份／载荷／admission 合格后写入一条 QUEUED 队列位，进程重启后可回读、
-- 可 CAS 领取（QUEUED→CLAIMED），不用内存队列冒充可靠受理（验收「重启受理任务可恢复」）。
-- 身份 execution_id 与 executions 表共享（同一次受理的同一身份，Dispatcher 复用它推进，
-- 不再次 begin）；原始任务输入不落本表，只存受控内容存储的引用 input_ref 与摘要
-- input_digest（B08 §2「原始任务输入不写 executions／日志」）。
--
-- 索引口径：主键 execution_id 由 SQLite 生成 autoindex（非 ux_ 前缀，不参与 §5.2 唯一索引
-- 计数）；ix_dispatch_state 服务「按状态 + 入队时间领取」的有序扫描，非唯一。
CREATE TABLE IF NOT EXISTS dispatch_queue (
    execution_id       TEXT PRIMARY KEY,
    capability_id      TEXT NOT NULL,
    capability_version TEXT NOT NULL,
    tenant_id          TEXT NOT NULL,
    input_ref          TEXT NOT NULL,
    input_digest       TEXT NOT NULL,
    enqueued_at        TEXT NOT NULL,
    state              TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS ix_dispatch_state ON dispatch_queue (state, enqueued_at);
