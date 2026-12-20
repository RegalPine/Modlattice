//! 工程生成前置条件守卫（ARCH-014 §6.7）。
//!
//! `generate_project` 工具必须验证 9 项前置条件后才能执行生成。

use serde::{Deserialize, Serialize};

/// 生成前置条件检查结果。
#[derive(Debug, Serialize, Deserialize)]
pub struct GenerationGuardResult {
    /// 所有守卫是否通过。
    pub all_passed: bool,
    /// 各项守卫的详细结果。
    pub guards: Vec<GuardCheck>,
}

/// 单项守卫检查。
#[derive(Debug, Serialize, Deserialize)]
pub struct GuardCheck {
    /// 守卫名称。
    pub name: String,
    /// 是否通过。
    pub passed: bool,
    /// 描述信息。
    pub message: String,
}

impl GenerationGuardResult {
    /// 创建全部通过的结果。
    #[must_use]
    pub fn all_pass() -> Self {
        Self {
            all_passed: true,
            guards: default_guards()
                .into_iter()
                .map(|name| GuardCheck {
                    name: name.to_string(),
                    passed: true,
                    message: "Passed".to_string(),
                })
                .collect(),
        }
    }
}

/// 9 项前置条件名称（ARCH-014 §6.7）。
fn default_guards() -> Vec<&'static str> {
    vec![
        "project_exists",         // 1. 项目存在且可访问
        "model_validated",        // 2. 模型已通过验证
        "schema_consistent",      // 3. Schema 一致性检查通过
        "prototype_selected",     // 4. 已选择目标 Prototype
        "prototype_validated",    // 5. Prototype 已通过验证
        "no_pending_changes",     // 6. 无未提交的变更冲突
        "permissions_sufficient", // 7. 用户权限充足
        "resource_limits_ok",     // 8. 资源限额未超出
        "no_active_generation",   // 9. 无正在进行的生成任务
    ]
}

/// 执行所有前置条件检查（骨架）。
///
/// 后续迭代将接入真实的领域服务来验证每项条件。
#[must_use]
pub fn run_generation_guards(
    _project_id: &str,
    _model_id: &str,
    _prototype_id: &str,
) -> GenerationGuardResult {
    // 骨架：所有守卫默认通过。
    GenerationGuardResult::all_pass()
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    #[test]
    fn nine_guards_defined() {
        assert_eq!(default_guards().len(), 9);
    }

    #[test]
    fn all_pass_result() {
        let result = GenerationGuardResult::all_pass();
        assert!(result.all_passed);
        assert_eq!(result.guards.len(), 9);
        assert!(result.guards.iter().all(|g| g.passed));
    }

    #[test]
    fn run_guards_skeleton_passes() {
        let result = run_generation_guards("proj-1", "model-1", "proto-1");
        assert!(result.all_passed);
    }

    #[test]
    fn guard_names_are_unique() {
        let guards = default_guards();
        let mut sorted = guards.clone();
        sorted.sort();
        sorted.dedup();
        assert_eq!(guards.len(), sorted.len());
    }
}
