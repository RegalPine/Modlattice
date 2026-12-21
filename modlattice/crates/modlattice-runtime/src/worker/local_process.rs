//! Local 三平台受控进程执行器（完整 P0 收口 B09 §5）。
//!
//! 面向 Local Edition：在**当前用户权限**下用 [`crate::worker::process`] 真实跑 build／test 并
//! 回收整棵进程树。它提供白名单、根目录约束、日志上限、超时与进程树回收，但计划 §5 明令
//! **不得把本地受控进程宣称为 Linux 的敌对多租户 OS 沙箱**——Local 只有一个可信用户，进程
//! 隔离的目的是「不误伤、可控、可回收」，不是抵御同机恶意租户。
//!
//! 已知边界（诚实标注，不据此关闭 R-008／R-11）：
//! - Darwin 不依赖历史上已失败的 `RLIMIT_AS`；内存硬限不在本模块宣称范围。
//! - 宿主进程被强杀时的「父死子随」联动是 Linux bwrap `--die-with-parent` 的能力，Local 侧
//!   仅保证**超时／取消**两条主动路径会终止进程组；异常断电／宿主崩溃的树回收不作为已交付。

use crate::worker::BuildTestEvidence;
use crate::worker::WorkerError;
use crate::worker::command_policy::{CommandPolicy, Invocation, ResourceLimits};
use crate::worker::process::{CancelToken, run_approved};

/// Local 受控执行器：绑定命令策略与资源上限。
#[derive(Debug, Clone)]
pub struct LocalWorker {
    policy: CommandPolicy,
    limits: ResourceLimits,
}

impl LocalWorker {
    /// 以策略与上限装配。
    #[must_use]
    pub fn new(policy: CommandPolicy, limits: ResourceLimits) -> Self {
        Self { policy, limits }
    }

    /// 受控根目录（供上层校验任务落点）。
    #[must_use]
    pub fn work_root(&self) -> &std::path::Path {
        self.policy.work_root()
    }

    /// 校验并执行一次调用，产出可持久化的 [`BuildTestEvidence`]。
    ///
    /// 纪律：先过 [`CommandPolicy`]（不过即 [`WorkerError::Policy`]，绝不 spawn），再进
    /// [`crate::worker::process::run_approved`] 真实跑并回收进程组。成功与否以真实退出码为准
    /// （[`BuildTestEvidence::succeeded`]），**不以产物文件是否存在替代构建成功**。
    pub fn execute(
        &self,
        execution_id: &str,
        invocation: &Invocation,
        cancel: &CancelToken,
    ) -> Result<BuildTestEvidence, WorkerError> {
        let approved = self
            .policy
            .validate(invocation)
            .map_err(WorkerError::Policy)?;
        let outcome = run_approved(&approved, &self.limits, cancel)?;
        Ok(BuildTestEvidence::from_outcome(
            execution_id,
            approved.program.as_str(),
            approved.args.clone(),
            &outcome,
        ))
    }

    /// 便捷入口：以默认 Local 策略（cargo／npm 构建测试子命令）在某工作区根装配。
    #[must_use]
    pub fn default_for(work_root: impl Into<std::path::PathBuf>) -> Self {
        Self::new(
            CommandPolicy::default_for(work_root),
            ResourceLimits::default(),
        )
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::worker::ExitSummary;
    use std::path::PathBuf;

    #[test]
    fn rejects_unlisted_program_before_spawn() {
        let dir = tempfile::tempdir().unwrap();
        let worker = LocalWorker::default_for(dir.path());
        let invocation = Invocation {
            program: "rm".to_string(),
            args: vec!["-rf".to_string(), ".".to_string()],
            cwd: PathBuf::from(dir.path()),
            env: vec![],
        };
        let err = worker
            .execute("e-1", &invocation, &CancelToken::new())
            .expect_err("未登记程序必须在 spawn 前被拒");
        assert!(matches!(err, WorkerError::Policy(_)), "{err:?}");
    }

    #[test]
    fn runs_allowed_command_via_process_and_reports_exit() {
        // 用只放开 `echo` 的策略，验证真实进程执行 + 退出码回传（跨平台可跑）。
        let dir = tempfile::tempdir().unwrap();
        let echo = crate::worker::AllowedProgram::new(
            crate::worker::ProgramId::new("echo").unwrap(),
            ["worker-ok"],
        );
        let policy = CommandPolicy::new(
            dir.path(),
            vec![echo],
            crate::worker::EnvPolicy::new(["PATH"]),
        );
        let worker = LocalWorker::new(policy, ResourceLimits::default());
        let invocation = Invocation {
            program: "echo".to_string(),
            args: vec!["worker-ok".to_string()],
            cwd: PathBuf::from(dir.path()),
            env: vec![(
                "PATH".to_string(),
                std::env::var("PATH").unwrap_or_default(),
            )],
        };
        let evidence = worker
            .execute("e-2", &invocation, &CancelToken::new())
            .expect("echo 应真实执行");
        assert_eq!(evidence.exit_code, Some(0));
        assert!(evidence.succeeded());
        assert_eq!(evidence.execution_id, "e-2");
        let _ = ExitSummary::Code(0);
    }
}
