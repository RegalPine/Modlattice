//! Prototype 分类体系（MLT-ARCH-008 §5、MLT-08-01 §4）。
//!
//! ## 词表来源
//!
//! ARCH-008 §5 首期建议 6 种工程分类；MLT-08-01 §4 扩展为 10 种工程类型 + 技术栈分类 +
//! 8 种架构类型 + 4 级成熟度 + 5 种适用范围。本模块统一承载这些受控词表。
//!
//! ## 分类仅用于发现与组织
//!
//! ARCH-008 §5 末句「分类仅用于发现和组织，不代表固定技术栈」——分类不决定技术选型，
//! 一个 Prototype 可以同时声明多个适用场景，但必须明确主要工程目标。

use serde::{Deserialize, Serialize};

/// Prototype 工程类型分类（合并 ARCH-008 §5 六种首期分类与 MLT-08-01 §4.1 十种扩展）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PrototypeCategory {
    /// 完整应用工程。
    Application,
    /// 后端服务工程。
    Service,
    /// 前端应用工程。
    Frontend,
    /// 桌面应用工程。
    Desktop,
    /// 软件库工程。
    Library,
    /// 集成和适配工程。
    Integration,
    /// 命令行工具工程。
    Cli,
    /// 数据管道工程。
    DataPipeline,
    /// 嵌入式系统工程。
    Embedded,
    /// 基础设施即代码工程。
    Infrastructure,
}

impl PrototypeCategory {
    /// 稳定标识串。
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Application => "APPLICATION",
            Self::Service => "SERVICE",
            Self::Frontend => "FRONTEND",
            Self::Desktop => "DESKTOP",
            Self::Library => "LIBRARY",
            Self::Integration => "INTEGRATION",
            Self::Cli => "CLI",
            Self::DataPipeline => "DATA_PIPELINE",
            Self::Embedded => "EMBEDDED",
            Self::Infrastructure => "INFRASTRUCTURE",
        }
    }

    /// 全词表（10 种），供测试断言未增删。
    pub const ALL: [Self; 10] = [
        Self::Application,
        Self::Service,
        Self::Frontend,
        Self::Desktop,
        Self::Library,
        Self::Integration,
        Self::Cli,
        Self::DataPipeline,
        Self::Embedded,
        Self::Infrastructure,
    ];

    /// 从标识串还原。
    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.iter().find(|c| c.as_str() == text).copied()
    }
}

/// 架构风格分类（MLT-08-01 §4.2，8 种）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ArchitectureType {
    /// 单体架构。
    Monolith,
    /// 模块化单体。
    ModularMonolith,
    /// 微服务。
    Microservices,
    /// 事件驱动。
    EventDriven,
    /// 分层架构。
    Layered,
    /// 六边形 / 端口-适配器。
    Hexagonal,
    /// CQRS。
    Cqrs,
    /// 管道-过滤器。
    PipeFilter,
}

impl ArchitectureType {
    /// 稳定标识串。
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Monolith => "MONOLITH",
            Self::ModularMonolith => "MODULAR_MONOLITH",
            Self::Microservices => "MICROSERVICES",
            Self::EventDriven => "EVENT_DRIVEN",
            Self::Layered => "LAYERED",
            Self::Hexagonal => "HEXAGONAL",
            Self::Cqrs => "CQRS",
            Self::PipeFilter => "PIPE_FILTER",
        }
    }

    /// 全词表。
    pub const ALL: [Self; 8] = [
        Self::Monolith,
        Self::ModularMonolith,
        Self::Microservices,
        Self::EventDriven,
        Self::Layered,
        Self::Hexagonal,
        Self::Cqrs,
        Self::PipeFilter,
    ];

    /// 从标识串还原。
    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.iter().find(|a| a.as_str() == text).copied()
    }
}

/// 成熟度级别（MLT-08-01 §4.3，4 级）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum MaturityLevel {
    /// 实验性。
    Experimental,
    /// 开发中。
    Development,
    /// 稳定。
    Stable,
    /// 生产就绪。
    ProductionReady,
}

impl MaturityLevel {
    /// 稳定标识串。
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Experimental => "EXPERIMENTAL",
            Self::Development => "DEVELOPMENT",
            Self::Stable => "STABLE",
            Self::ProductionReady => "PRODUCTION_READY",
        }
    }

    /// 全词表（有序，低→高）。
    pub const ALL: [Self; 4] = [
        Self::Experimental,
        Self::Development,
        Self::Stable,
        Self::ProductionReady,
    ];

    /// 从标识串还原。
    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.iter().find(|m| m.as_str() == text).copied()
    }
}

/// 适用范围（MLT-08-01 §4.4，5 类）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ScopeLevel {
    /// 个人 / 学习。
    Personal,
    /// 团队内部。
    Team,
    /// 组织级。
    Organization,
    /// 行业 / 领域通用。
    Domain,
    /// 跨行业通用。
    Universal,
}

impl ScopeLevel {
    /// 稳定标识串。
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Personal => "PERSONAL",
            Self::Team => "TEAM",
            Self::Organization => "ORGANIZATION",
            Self::Domain => "DOMAIN",
            Self::Universal => "UNIVERSAL",
        }
    }

    /// 全词表。
    pub const ALL: [Self; 5] = [
        Self::Personal,
        Self::Team,
        Self::Organization,
        Self::Domain,
        Self::Universal,
    ];

    /// 从标识串还原。
    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.iter().find(|s| s.as_str() == text).copied()
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn category_all_has_ten_variants() {
        assert_eq!(PrototypeCategory::ALL.len(), 10);
    }

    #[test]
    fn category_parse_round_trip() {
        for cat in PrototypeCategory::ALL {
            let parsed = PrototypeCategory::parse(cat.as_str()).unwrap();
            assert_eq!(parsed, cat);
        }
    }

    #[test]
    fn category_parse_rejects_unknown() {
        assert!(PrototypeCategory::parse("UNKNOWN").is_none());
        assert!(PrototypeCategory::parse("").is_none());
    }

    #[test]
    fn architecture_all_has_eight_variants() {
        assert_eq!(ArchitectureType::ALL.len(), 8);
    }

    #[test]
    fn architecture_parse_round_trip() {
        for arch in ArchitectureType::ALL {
            assert_eq!(ArchitectureType::parse(arch.as_str()), Some(arch));
        }
    }

    #[test]
    fn maturity_all_has_four_levels() {
        assert_eq!(MaturityLevel::ALL.len(), 4);
    }

    #[test]
    fn maturity_parse_round_trip() {
        for m in MaturityLevel::ALL {
            assert_eq!(MaturityLevel::parse(m.as_str()), Some(m));
        }
    }

    #[test]
    fn scope_all_has_five_levels() {
        assert_eq!(ScopeLevel::ALL.len(), 5);
    }

    #[test]
    fn scope_parse_round_trip() {
        for s in ScopeLevel::ALL {
            assert_eq!(ScopeLevel::parse(s.as_str()), Some(s));
        }
    }

    #[test]
    fn category_serde_round_trip() {
        let cat = PrototypeCategory::Application;
        let json = serde_json::to_string(&cat).unwrap();
        let cat2: PrototypeCategory = serde_json::from_str(&json).unwrap();
        assert_eq!(cat, cat2);
    }
}
