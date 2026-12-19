//! PRAGMA 基线（ADR-004 §6，POC-03 实测结论）。
//!
//! 施加顺序是语义的一部分：**`busy_timeout` 必须先于 `journal_mode`**——否则并发首连时
//! `PRAGMA journal_mode=WAL` 可能直接拿到 `SQLITE_BUSY` 并把连接留在 `DELETE` 模式。
//! 已符合期望的连接跳过下发，避免每次建连都产生一次 WAL 切换抖动。
//! 本模块是纯函数，不触碰 rusqlite，故可在 F5 之前先被单测锁定。

/// 期望的同步级别。`Off` 仅允许作为测试对照，禁止用于产品默认（ADR-004 §6）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Synchronous {
    /// 每次提交 fsync（最安全，最慢）。
    Full,
    /// WAL 下的推荐值：仅 checkpoint fsync（基线）。
    Normal,
    /// 交由系统缓存；仅测试对照。
    Off,
}

impl Synchronous {
    /// `PRAGMA synchronous` 的取值名。
    pub fn pragma_value(self) -> &'static str {
        match self {
            Synchronous::Full => "FULL",
            Synchronous::Normal => "NORMAL",
            Synchronous::Off => "OFF",
        }
    }
}

/// 一个连接的 PRAGMA 期望基线。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PragmaBaseline {
    /// `journal_mode` 期望值（基线为 `WAL`）。
    pub journal_mode: &'static str,
    /// `synchronous` 期望值（基线为 `NORMAL`）。
    pub synchronous: Synchronous,
    /// `busy_timeout` 毫秒数；必须显式给出，不得依赖默认 0。
    pub busy_timeout_ms: u64,
}

impl PragmaBaseline {
    /// ADR-004 §6 基线：WAL + NORMAL + 显式 busy_timeout。
    pub const WAL_NORMAL: Self = Self {
        journal_mode: "WAL",
        synchronous: Synchronous::Normal,
        busy_timeout_ms: 5_000,
    };

    /// 测试对照基线：`synchronous=OFF` 只允许出现在损坏/掉电类对照用例中。
    pub const TEST_OFF: Self = Self {
        journal_mode: "WAL",
        synchronous: Synchronous::Off,
        busy_timeout_ms: 5_000,
    };

    /// 生成有序语句序列：busy_timeout 在前，其后 journal_mode，最后 synchronous。
    ///
    /// `current` 给出连接当前实测值，已符合期望的项被跳过（保持幂等）。
    pub fn statements_in_order(&self, current: CurrentPragmas) -> Vec<String> {
        let mut out = Vec::with_capacity(3);
        if current.busy_timeout_ms != Some(self.busy_timeout_ms) {
            out.push(format!("PRAGMA busy_timeout = {};", self.busy_timeout_ms));
        }
        if current.journal_mode != Some(self.journal_mode) {
            out.push(format!("PRAGMA journal_mode = {};", self.journal_mode));
        }
        if current.synchronous != Some(self.synchronous.pragma_value()) {
            out.push(format!(
                "PRAGMA synchronous = {};",
                self.synchronous.pragma_value()
            ));
        }
        out
    }
}

/// 连接上实测到的 PRAGMA 现状；`None` 表示尚未读取。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CurrentPragmas {
    /// 实测 `journal_mode`。
    pub journal_mode: Option<&'static str>,
    /// 实测 `synchronous` 名称。
    pub synchronous: Option<&'static str>,
    /// 实测 `busy_timeout`。
    pub busy_timeout_ms: Option<u64>,
}

#[cfg(test)]
mod tests {
    // 测试内允许 unwrap/expect：`-D warnings` 只约束 src 生产路径，约定与理由见 docs/testing/README.md。
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn busy_timeout_is_issued_before_journal_mode() {
        let statements = PragmaBaseline::WAL_NORMAL.statements_in_order(CurrentPragmas::default());
        assert_eq!(
            statements,
            vec![
                "PRAGMA busy_timeout = 5000;",
                "PRAGMA journal_mode = WAL;",
                "PRAGMA synchronous = NORMAL;",
            ]
        );
    }

    #[test]
    fn already_matching_pragmas_are_skipped() {
        let current = CurrentPragmas {
            journal_mode: Some("WAL"),
            synchronous: Some("NORMAL"),
            busy_timeout_ms: Some(5_000),
        };
        assert!(
            PragmaBaseline::WAL_NORMAL
                .statements_in_order(current)
                .is_empty()
        );
    }

    #[test]
    fn synchronous_off_is_only_available_via_the_test_baseline() {
        // 产品基线不得携带 OFF；OFF 只在显式测试对照基线中出现。
        assert_eq!(
            PragmaBaseline::WAL_NORMAL.synchronous.pragma_value(),
            "NORMAL"
        );
        assert_eq!(PragmaBaseline::TEST_OFF.synchronous.pragma_value(), "OFF");
    }
}
