//! Prototype 版本：SemVer 三字段（MLT-ARCH-008 §6.2、MLT-08-01 §8）。
//!
//! ## 不可变性
//!
//! 已发布版本不可原位修改（ARCH-008 §6.2 规则 1）。本类型只提供构造与查询，
//! 不提供任何 `set_*` 方法——版本对象一旦创建即不可变。
//!
//! ## 与 Manifest Version 分离
//!
//! `PrototypeVersion` 描述原型资产的功能演进；Manifest Version 描述 Manifest 格式本身
//! 的版本（MLT-08-02 §4.3）。两者独立管理，Manifest 升级不自动导致 Prototype 版本升级。

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::error::PrototypeFailure;

/// SemVer 三字段版本（major.minor.patch）。
///
/// 不含预发布标签与构建元数据——首期简化处理（MLT-08-01 §8.2 要求 Semantic Versioning，
/// 首期不引入预发布与构建元数据维度）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct PrototypeVersion {
    major: u32,
    minor: u32,
    patch: u32,
}

impl PrototypeVersion {
    /// 构造新版本。
    ///
    /// # Errors
    ///
    /// 当前无失败条件（三字段均为 `u32`），保留 `DomainResult` 以与上层约定一致，
    /// 后续若引入预发布标签校验可直接在此扩展。
    pub fn new(major: u32, minor: u32, patch: u32) -> modlattice_kernel::DomainResult<Self> {
        Ok(Self {
            major,
            minor,
            patch,
        })
    }

    /// 初始版本 `0.1.0`。
    pub fn initial() -> Self {
        Self {
            major: 0,
            minor: 1,
            patch: 0,
        }
    }

    /// 主版本号。
    pub fn major(self) -> u32 {
        self.major
    }

    /// 次版本号。
    pub fn minor(self) -> u32 {
        self.minor
    }

    /// 补丁版本号。
    pub fn patch(self) -> u32 {
        self.patch
    }

    /// 稳定文本表示：`"major.minor.patch"`。
    pub fn as_str(&self) -> String {
        format!("{}.{}.{}", self.major, self.minor, self.patch)
    }

    /// 从文本解析（严格 `major.minor.patch` 格式，三字段均为非负整数）。
    ///
    /// # Errors
    ///
    /// 格式不符或字段溢出时返回 `PrototypeFailure::InvalidIdentity`。
    pub fn parse(input: &str) -> modlattice_kernel::DomainResult<Self> {
        let parts: Vec<&str> = input.split('.').collect();
        if parts.len() != 3 {
            return Err(PrototypeFailure::InvalidIdentity.error(
                "PrototypeVersion",
                format!("expected 'major.minor.patch', got '{input}'"),
            ));
        }
        let major = parts[0].parse::<u32>().map_err(|_| {
            PrototypeFailure::InvalidIdentity
                .error("PrototypeVersion", format!("invalid major: '{}'", parts[0]))
        })?;
        let minor = parts[1].parse::<u32>().map_err(|_| {
            PrototypeFailure::InvalidIdentity
                .error("PrototypeVersion", format!("invalid minor: '{}'", parts[1]))
        })?;
        let patch = parts[2].parse::<u32>().map_err(|_| {
            PrototypeFailure::InvalidIdentity
                .error("PrototypeVersion", format!("invalid patch: '{}'", parts[2]))
        })?;
        Self::new(major, minor, patch)
    }

    /// 是否为初始版本（0.1.0）。
    pub fn is_initial(self) -> bool {
        self == Self::initial()
    }

    /// 判断本版本是否与另一版本兼容（同一 major 且本版本 >= 另一版本）。
    ///
    /// 用于 Prototype 依赖解析：依赖 `^1.2.0` 表示同 major 且 >= 1.2.0。
    pub fn is_compatible_with(self, required: Self) -> bool {
        self.major == required.major && self >= required
    }
}

impl fmt::Display for PrototypeVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn new_version_holds_three_fields() {
        let v = PrototypeVersion::new(1, 2, 3).unwrap();
        assert_eq!(v.major(), 1);
        assert_eq!(v.minor(), 2);
        assert_eq!(v.patch(), 3);
    }

    #[test]
    fn initial_is_010() {
        let v = PrototypeVersion::initial();
        assert_eq!(v.as_str(), "0.1.0");
        assert!(v.is_initial());
    }

    #[test]
    fn parse_round_trip() {
        let v = PrototypeVersion::parse("2.10.3").unwrap();
        assert_eq!(v.major(), 2);
        assert_eq!(v.minor(), 10);
        assert_eq!(v.patch(), 3);
        assert_eq!(PrototypeVersion::parse(&v.as_str()).unwrap(), v);
    }

    #[test]
    fn parse_rejects_invalid_formats() {
        assert!(PrototypeVersion::parse("1.2").is_err());
        assert!(PrototypeVersion::parse("1.2.3.4").is_err());
        assert!(PrototypeVersion::parse("abc").is_err());
        assert!(PrototypeVersion::parse("").is_err());
        assert!(PrototypeVersion::parse("1.2.beta").is_err());
    }

    #[test]
    fn ordering_follows_semver() {
        let v1 = PrototypeVersion::new(1, 0, 0).unwrap();
        let v2 = PrototypeVersion::new(1, 1, 0).unwrap();
        let v3 = PrototypeVersion::new(2, 0, 0).unwrap();
        assert!(v1 < v2);
        assert!(v2 < v3);
        assert!(v1 < v3);
    }

    #[test]
    fn compatibility_same_major_and_greater_or_equal() {
        let required = PrototypeVersion::new(1, 2, 0).unwrap();
        let compatible = PrototypeVersion::new(1, 3, 0).unwrap();
        let same = PrototypeVersion::new(1, 2, 0).unwrap();
        let different_major = PrototypeVersion::new(2, 0, 0).unwrap();
        let lower = PrototypeVersion::new(1, 1, 0).unwrap();

        assert!(compatible.is_compatible_with(required));
        assert!(same.is_compatible_with(required));
        assert!(!different_major.is_compatible_with(required));
        assert!(!lower.is_compatible_with(required));
    }

    #[test]
    fn display_matches_as_str() {
        let v = PrototypeVersion::new(3, 14, 1).unwrap();
        assert_eq!(format!("{v}"), "3.14.1");
        assert_eq!(v.to_string(), v.as_str());
    }

    #[test]
    fn serde_round_trip() {
        let v = PrototypeVersion::new(1, 0, 0).unwrap();
        let json = serde_json::to_string(&v).unwrap();
        let v2: PrototypeVersion = serde_json::from_str(&json).unwrap();
        assert_eq!(v, v2);
    }
}
