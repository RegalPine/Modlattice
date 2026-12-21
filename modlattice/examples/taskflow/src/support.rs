//! 运行支撑：一次性数据目录的生命周期。
//!
//! ## 为什么这一小块放在 src 而不是 tests
//!
//! `main.rs`（IMPL-08 §11「真实运行」证据要求可执行）与 `tests/golden_project.rs`
//! 需要同一件事——在一个干净目录上开库、跑完即清理。若两边各写一份， bin 的清理
//! 语义与测试的就不保证一致，而「同一个数据目录重复 open 能看到同样的事实」正是
//! F5 重启恢复用例依赖的性质，容不得两套实现漂移。
//!
//! 不引入 `tempfile`：workspace 的依赖表由 `scripts/deps-check.py` 锁定，为一个
//! 临时目录新增第三方依赖不划算，核心 crate 的测试也是同样的自实现取舍
//! （见 `crates/modlattice-runtime/tests/integration.rs` 的 `TempDir`）。

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use modlattice_capability::{
    CapabilityExecutionRequest, ExecutionDraft, ExecutionJournal, ExecutionType,
};
use modlattice_kernel::ExecutionContext;
use modlattice_kernel::{
    ActorId, ActorType, CorrelationId, EntityId, ExecutionId, ProjectId, Timestamp, TraceContext,
    WorkspaceId,
};
use modlattice_repository::ExecutionRepository;
use modlattice_runtime::capability::SqliteExecutionJournal;

use crate::application::{Assets, TaskFlowServices};
use crate::error::TaskFlowResult;

static COUNTER: AtomicU64 = AtomicU64::new(0);

/// 一次性数据目录，最后一个持有者 Drop 时递归删除。
pub struct DataDir {
    path: PathBuf,
}

impl DataDir {
    /// 在系统临时目录下开一个带进程号与序号的独立目录。
    ///
    /// 两个部分都是必需的：
    /// - **序号**：同一次测试运行里多个夹具会并发建目录，只用 tag 会让两个用例
    ///   共用同一个 SQLite 文件，彼此的数据污染会让断言变成偶发失败；
    /// - **进程号**：`cargo test --workspace` 并行跑多个测试二进制，而 `COUNTER` 是
    ///   进程内的——只用 tag ＋序号会让不同进程算出同一个目录名，两边同时在
    ///   同一个库上跑迁移，后到的一方报 `0001_init：table models already exists`。
    ///   这个争用真实咬过门禁（见 `docs/implementation/B12-evidence.md` A7-6），
    ///   单独跑 `-p taskflow` 反而复现不出来。
    #[must_use]
    pub fn new(tag: &str) -> Self {
        let pid = std::process::id();
        let root = std::env::temp_dir();
        // 最多换名重试八次：名字被占（上次异常退出的残留）或建不成时不得静默共用。
        for attempt in 0..8 {
            let seq = COUNTER.fetch_add(1, Ordering::Relaxed);
            let path = root.join(format!("modlattice-taskflow-{tag}-{pid}-{seq}"));
            // 残留目录（异常退出未走 Drop）先清掉，避免把上一轮的库文件当本轮事实。
            match std::fs::remove_dir_all(&path) {
                Err(error) if error.kind() != std::io::ErrorKind::NotFound && attempt < 7 => {
                    eprintln!(
                        "残留数据目录清不掉，换个名字重试：{}（{error}）",
                        path.display()
                    );
                    continue;
                }
                // NotFound 是常态（目录本就该是新的）；最后一轮即使清不掉也继续，让 create 报出原文。
                _ => {}
            }
            if let Err(error) = std::fs::create_dir_all(&path) {
                if attempt < 7 {
                    eprintln!(
                        "数据目录不可建，换个名字重试：{}（{error}）",
                        path.display()
                    );
                    continue;
                }
                // 连试八次都建不成：环境本身有问题。这里不 panic，交给上层 open 报错并留原文。
                eprintln!("数据目录不可建：{}（{error}）", path.display());
            }
            return Self { path };
        }
        // 循环内必 return；此行不可达，但不用 unreachable! 以免把测试基础设施弄成 panic 源。
        Self {
            path: root.join(format!("modlattice-taskflow-{tag}-{pid}-failed")),
        }
    }

    /// 目录路径（交给 [`modlattice_storage_sqlite::SqliteStore::open`]）。
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for DataDir {
    fn drop(&mut self) {
        if std::fs::remove_dir_all(&self.path).is_err() {
            eprintln!("数据目录清理失败：{}", self.path.display());
        }
    }
}

/// 为一次用例调用建立**能力执行锚点**：向 `executions` 表写入本次执行的起点记录。
///
/// 为什么需要一个专门的入口而不是「直接调应用服务」：`execution_evidence.execution_id`
/// 外键引用 `executions`，而 IMPL-08 §10 的五类证据全部携带 `execution_id`。正常链路
/// 里这条记录由执行器在调用 Handler 之前写入（ADR-005：应用服务只能作为能力的后端
/// 被执行），所以锚点天然存在；本函数只在**不经过执行器的场景**（内联测试直接验证
/// 用例行为、`main.rs` 的展示性回查）里补齐同一个事实，走的是与执行器同一个
/// [`SqliteExecutionJournal`]，因此不是另外一套写库路径。
///
/// `capability` / `version` 仅用于填充执行记录的身份字段（幂等键缺省），不影响
/// 锚点是否成立；传入未注册的能力名也是合法的——这里写的是执行事实，不是注册事实。
/// `execution_type` 由调用方显式给定：本锚点不经执行器、拿不到已解析的能力定义，
/// 因此不能用 [`ExecutionType::for_capability`] 派生，只能由写事实处声明分类。
pub fn anchor_execution(
    services: &TaskFlowServices,
    context: &ExecutionContext,
    capability: &str,
    version: &str,
    execution_type: ExecutionType,
) -> TaskFlowResult<()> {
    let request =
        CapabilityExecutionRequest::new(capability, version, serde_json::json!({}), None)?;
    let digest = Assets::digest(request.input.as_value())?;
    let draft = ExecutionDraft::start_synchronously(context, &request, digest, execution_type);
    let journal = SqliteExecutionJournal::new(
        Arc::clone(&services.assets().store) as Arc<dyn ExecutionRepository>
    );
    Ok(journal.begin(&draft)?)
}

/// 调用方视角的一次**外部调用**：为 `main.rs` 与 GP 用例构造执行上下文。
///
/// IMPL-07 §6.2 的纪律是「调用方不得伪造身份」——它禁止的是把 actor/权限字段塞进
/// **请求体**，而不是禁止适配器给出上下文对象：上下文本来就由边界侧构造、由 Executor
/// 采信。本函数因此是唯一的构造入口，且刻意不暴露请求体：一次调用的身份字段只有
/// 这七项，谁也加不进 `actor_type` 之外的伪装维度。
///
/// `project` 为 `None` 时不带归属项目（首条创建类调用正是如此）。
#[must_use]
pub fn invocation(
    actor: ActorId,
    actor_type: ActorType,
    workspace: WorkspaceId,
    correlation: CorrelationId,
    project: Option<ProjectId>,
) -> ExecutionContext {
    let mut builder = ExecutionContext::builder()
        .execution_id(ExecutionId::new(EntityId::now_v7()))
        .actor_id(actor)
        .actor_type(actor_type)
        .workspace_id(workspace)
        .correlation_id(correlation)
        .timestamp(Timestamp::now_utc())
        .trace_context(TraceContext::random());
    if let Some(id) = project {
        builder = builder.project(id);
    }
    // 必填项由本函数逐条给定，构造失败只可能是这里的回归，故 panic 即缺陷信号。
    // 显式保留 `expect` 而不是换成另一种 panic：IMPL-03 §8 的九字段必填约定就靠这句
    // 断言兜住，`unwrap_used` / `expect_used` 的纪律（workspace lints）在测试与
    // 工具层以外仍适用，因此把理由写在这里而不是绕开。
    #[allow(clippy::expect_used)]
    builder.build().expect("调用上下文必然可构造")
}

#[cfg(test)]
mod tests {
    use super::DataDir;

    /// 目录名必须自带进程号：`cargo test --workspace` 并行跑多个测试二进制，而序号是
    /// 进程内的——少了 pid 两个进程就会算出同名目录、共用同一个库文件，迁移互相踩出
    /// `0001_init：table models already exists`（真实咬过门禁，故钉成断言）。
    #[test]
    fn data_dir_name_carries_the_process_id() {
        let dir = DataDir::new("name-guard");
        let name = dir
            .path()
            .file_name()
            .and_then(|text| text.to_str())
            .unwrap_or_default();
        assert!(
            name.contains(&format!("-{}-", std::process::id())),
            "一次性数据目录名必须含进程号，否则跨进程会共用同一个库: {name}"
        );
    }

    /// 同一 tag 连取两次不得落到同一目录（同进程内的并发夹具也要隔开）。
    #[test]
    fn same_tag_still_gets_distinct_directories() {
        let first = DataDir::new("dup");
        let second = DataDir::new("dup");
        assert_ne!(first.path(), second.path(), "同 tag 必须拿到不同目录");
        assert!(first.path().is_dir() && second.path().is_dir());
    }
}
