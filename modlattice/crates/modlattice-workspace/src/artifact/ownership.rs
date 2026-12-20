//! 统一文件归属枚举（MLT-08-05 §3.1 / MLT-ARCH-010 §6.3）。
//!
//! 解决 R-4 多套口径问题：在 workspace crate 定义统一归属，
//! 并提供从 `modlattice_prototype::FileOwnership` 和
//! `modlattice_generation::ArtifactOwnership` 的桥接函数。

use serde::{Deserialize, Serialize};

/// 文件归属分类（5 类，统一口径）。
///
/// 与 `modlattice_prototype::FileOwnership` 和 `modlattice_generation::ArtifactOwnership`
/// 语义一致，但在此统一定义以避免跨 crate 耦合导致的口径分歧。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum WorkspaceFileOwnership {
    /// 完全由生成器管理。
    Generated,
    /// 用户拥有，生成器不修改。
    UserOwned,
    /// 共享（生成器与用户共同维护）。
    Shared,
    /// 配置管理。
    ConfigurationManaged,
    /// 外部资产。
    External,
}

impl WorkspaceFileOwnership {
    /// 是否允许生成器覆盖。
    pub fn is_generator_managed(self) -> bool {
        matches!(self, Self::Generated)
    }

    /// 是否需要用户确认才能修改。
    pub fn requires_user_confirmation(self) -> bool {
        matches!(self, Self::UserOwned | Self::Shared | Self::External)
    }

    /// 人类可读名称。
    pub fn display_name(self) -> &'static str {
        match self {
            Self::Generated => "GENERATED",
            Self::UserOwned => "USER_OWNED",
            Self::Shared => "SHARED",
            Self::ConfigurationManaged => "CONFIGURATION_MANAGED",
            Self::External => "EXTERNAL",
        }
    }
}

/// 从 `modlattice_prototype::FileOwnership` 桥接。
impl From<modlattice_prototype::FileOwnership> for WorkspaceFileOwnership {
    fn from(ownership: modlattice_prototype::FileOwnership) -> Self {
        match ownership {
            modlattice_prototype::FileOwnership::Generated => Self::Generated,
            modlattice_prototype::FileOwnership::UserOwned => Self::UserOwned,
            modlattice_prototype::FileOwnership::Shared => Self::Shared,
            modlattice_prototype::FileOwnership::ConfigurationManaged => Self::ConfigurationManaged,
            modlattice_prototype::FileOwnership::External => Self::External,
        }
    }
}

/// 从 `modlattice_generation::ArtifactOwnership` 桥接。
impl From<modlattice_generation::ArtifactOwnership> for WorkspaceFileOwnership {
    fn from(ownership: modlattice_generation::ArtifactOwnership) -> Self {
        match ownership {
            modlattice_generation::ArtifactOwnership::Generated => Self::Generated,
            modlattice_generation::ArtifactOwnership::UserOwned => Self::UserOwned,
            modlattice_generation::ArtifactOwnership::Shared => Self::Shared,
            modlattice_generation::ArtifactOwnership::ConfigurationManaged => {
                Self::ConfigurationManaged
            }
            modlattice_generation::ArtifactOwnership::External => Self::External,
        }
    }
}

/// 转换为 `modlattice_prototype::FileOwnership`。
impl From<WorkspaceFileOwnership> for modlattice_prototype::FileOwnership {
    fn from(ownership: WorkspaceFileOwnership) -> Self {
        match ownership {
            WorkspaceFileOwnership::Generated => Self::Generated,
            WorkspaceFileOwnership::UserOwned => Self::UserOwned,
            WorkspaceFileOwnership::Shared => Self::Shared,
            WorkspaceFileOwnership::ConfigurationManaged => Self::ConfigurationManaged,
            WorkspaceFileOwnership::External => Self::External,
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn bridge_from_prototype_file_ownership() {
        let proto = modlattice_prototype::FileOwnership::Generated;
        let ws: WorkspaceFileOwnership = proto.into();
        assert_eq!(ws, WorkspaceFileOwnership::Generated);

        let proto2 = modlattice_prototype::FileOwnership::UserOwned;
        let ws2: WorkspaceFileOwnership = proto2.into();
        assert_eq!(ws2, WorkspaceFileOwnership::UserOwned);
    }

    #[test]
    fn bridge_from_generation_artifact_ownership() {
        let gen_ownership = modlattice_generation::ArtifactOwnership::Shared;
        let ws: WorkspaceFileOwnership = gen_ownership.into();
        assert_eq!(ws, WorkspaceFileOwnership::Shared);
    }

    #[test]
    fn bridge_roundtrip_with_prototype() {
        let ws = WorkspaceFileOwnership::ConfigurationManaged;
        let proto: modlattice_prototype::FileOwnership = ws.into();
        let ws_back: WorkspaceFileOwnership = proto.into();
        assert_eq!(ws, ws_back);
    }

    #[test]
    fn generated_is_generator_managed() {
        assert!(WorkspaceFileOwnership::Generated.is_generator_managed());
        assert!(!WorkspaceFileOwnership::UserOwned.is_generator_managed());
    }

    #[test]
    fn user_owned_requires_confirmation() {
        assert!(WorkspaceFileOwnership::UserOwned.requires_user_confirmation());
        assert!(WorkspaceFileOwnership::Shared.requires_user_confirmation());
        assert!(!WorkspaceFileOwnership::Generated.requires_user_confirmation());
    }

    #[test]
    fn serde_roundtrip() {
        let ownership = WorkspaceFileOwnership::Shared;
        let json = serde_json::to_string(&ownership).unwrap();
        assert_eq!(json, "\"SHARED\"");
        let back: WorkspaceFileOwnership = serde_json::from_str(&json).unwrap();
        assert_eq!(back, ownership);
    }
}
