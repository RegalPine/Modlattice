//! Artifact Ownership 最小样例（ARCH-015 §12.2 第 4 项，§12.3「用户修改文件不会被无条件覆盖」）。
//!
//! 所有权枚举**沿用 POC-04 的最小集合**（`Generated` / `UserOwned`），不引入第三种口径：
//! 文件归属在多份规范中存在并行定义（计划 §14 R-4），本组只验证「归属先行判定」这一机制
//! 可表达、可自动化检查，**不裁决归属口径**。

use crate::pathguard::SafePath;
use poc01_domain_core::error::{DomainError, DomainResult, ErrorCategory};
use poc03_repo_port::sha256_hex;
use serde::{Deserialize, Serialize};

/// 产出物归属。`UserOwned` 表示该路径由用户编辑维护，平台不得无条件覆盖（R-006）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Ownership {
    /// 平台/生成器产出，可覆盖（仍受摘要一致性约束）。
    Generated,
    /// 用户所有，平台只读。
    UserOwned,
}

/// 写入动作决策。`Blocked` 与 `SkipUnchanged` 必须区分：前者是安全决定，后者是幂等优化。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WriteAction {
    /// 目标不存在，新建。
    Create,
    /// 目标存在且归属为 `Generated`，允许覆盖。
    Overwrite,
    /// 内容摘要与磁盘一致，跳过写入（幂等）。
    SkipUnchanged,
    /// 拒绝写入，且**不修改磁盘**（用户所有 / 外部编辑现场保留）。
    Blocked,
}

/// 写入计划：写盘前必须产出，供 Journal 记录 `intended_state`。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WritePlan {
    /// 相对工作区根的展示路径。
    pub target: String,
    pub action: WriteAction,
    /// 计划写入内容的摘要。
    pub intended_hash: String,
    /// 磁盘当前内容摘要（不存在时为 `None`）。
    pub previous_hash: Option<String>,
    /// 决策依据，供审计与用户提示。
    pub reason: &'static str,
}

/// 依据归属与当前磁盘状态决定写入动作。纯函数，无副作用。
///
/// - `current`：磁盘现有内容（`None` 表示目标不存在）。
pub fn plan_write(
    target: &SafePath,
    relative: String,
    ownership: Ownership,
    content: &str,
    current: Option<&str>,
) -> DomainResult<WritePlan> {
    let intended_hash = sha256_hex(content);
    let previous_hash = current.map(sha256_hex);

    // 判据 1：存在性与 `SafePath::exists()` 必须自洽，否则说明调用方传入的磁盘快照不可信。
    if target.exists() != previous_hash.is_some() {
        return Err(DomainError::new(
            ErrorCategory::Conflict,
            "WORKSPACE_STATE_MISMATCH",
            "磁盘状态快照与路径探测结果不一致，拒绝写入以保留现场",
        )
        .with_path(relative));
    }

    // 判据 2：用户所有 → 一律 Blocked，且优先级高于「内容相同可跳过」。
    if ownership == Ownership::UserOwned {
        return Ok(WritePlan {
            target: relative,
            action: WriteAction::Blocked,
            intended_hash,
            previous_hash,
            reason: "USER_OWNED 产出不被平台覆盖（R-006）",
        });
    }

    let action = match &previous_hash {
        Some(prev) if *prev == intended_hash => WriteAction::SkipUnchanged,
        Some(_) => WriteAction::Overwrite,
        None => WriteAction::Create,
    };
    Ok(WritePlan {
        target: relative,
        action,
        intended_hash,
        previous_hash,
        reason: match action {
            WriteAction::Create => "目标不存在，按 Generated 归属新建",
            WriteAction::Overwrite => "归属为 Generated 且内容有变化",
            WriteAction::SkipUnchanged => "内容摘要一致，幂等跳过",
            WriteAction::Blocked => unreachable!("Blocked 分支已在上文返回"),
        },
    })
}

/// 外部编辑守卫（MLT-ARCH-010 §12.4）：恢复或覆盖前必须重新核对磁盘摘要，
/// 与基线不符时**停止该文件操作并保留现场**，不得用历史快照回滚用户新修改。
pub fn guard_external_edit(relative: &str, baseline_hash: &str, current: &str) -> DomainResult<()> {
    if sha256_hex(current) != baseline_hash {
        return Err(DomainError::new(
            ErrorCategory::Conflict,
            "WORKSPACE_EXTERNAL_EDIT",
            "磁盘内容已偏离 Journal 基线，停止操作并保留现场",
        )
        .with_path(relative.to_string()));
    }
    Ok(())
}
