//! CLI 退出码定义（MLT-14-03 §6 的 14 种退出码，0-13）。
//!
//! 退出码反映命令执行结果，而非仅表示命令是否成功启动（ARCH-014 §5.4）。

/// 退出码常量（与 `modlattice_adapter_common::error_mapping::ExitCode` 对齐）。
pub mod code {
    /// 0：成功。
    pub const SUCCESS: u8 = 0;
    /// 1：通用错误。
    pub const GENERAL_ERROR: u8 = 1;
    /// 2：参数不合法。
    pub const INVALID_ARGUMENT: u8 = 2;
    /// 3：身份认证失败。
    pub const AUTHENTICATION_FAILED: u8 = 3;
    /// 4：权限不足。
    pub const AUTHORIZATION_DENIED: u8 = 4;
    /// 5：目标资产不存在。
    pub const NOT_FOUND: u8 = 5;
    /// 6：版本或并发冲突。
    pub const CONFLICT: u8 = 6;
    /// 7：验证未通过。
    pub const VALIDATION_FAILED: u8 = 7;
    /// 8：执行失败。
    pub const EXECUTION_FAILED: u8 = 8;
    /// 9：执行超时。
    pub const EXECUTION_TIMEOUT: u8 = 9;
    /// 10：资源不可用。
    pub const RESOURCE_UNAVAILABLE: u8 = 10;
    /// 11：不兼容资产。
    pub const INCOMPATIBLE_ASSET: u8 = 11;
    /// 12：协议错误。
    pub const PROTOCOL_ERROR: u8 = 12;
    /// 13：内部错误。
    pub const INTERNAL_ERROR: u8 = 13;
}

/// 从稳定错误码获取退出码（委托给共享映射）。
pub fn from_error_code(error_code: &str) -> u8 {
    modlattice_adapter_common::error_mapping::to_exit_code(error_code).as_u8()
}

/// 退出码的人类可读说明。
pub fn describe(exit_code: u8) -> &'static str {
    match exit_code {
        code::SUCCESS => "成功",
        code::GENERAL_ERROR => "通用错误",
        code::INVALID_ARGUMENT => "参数不合法",
        code::AUTHENTICATION_FAILED => "身份认证失败",
        code::AUTHORIZATION_DENIED => "权限不足",
        code::NOT_FOUND => "目标资产不存在",
        code::CONFLICT => "版本或并发冲突",
        code::VALIDATION_FAILED => "验证未通过",
        code::EXECUTION_FAILED => "执行失败",
        code::EXECUTION_TIMEOUT => "执行超时",
        code::RESOURCE_UNAVAILABLE => "资源不可用",
        code::INCOMPATIBLE_ASSET => "不兼容资产",
        code::PROTOCOL_ERROR => "协议错误",
        code::INTERNAL_ERROR => "内部错误",
        _ => "未知退出码",
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn all_exit_codes_have_descriptions() {
        for code in 0..=13 {
            let desc = describe(code);
            assert!(!desc.is_empty(), "退出码 {code} 缺少说明");
        }
    }

    #[test]
    fn from_error_code_maps_known_codes() {
        use modlattice_kernel::error::code as kc;
        assert_eq!(
            from_error_code(kc::INVALID_ARGUMENT),
            code::INVALID_ARGUMENT
        );
        assert_eq!(from_error_code(kc::RESOURCE_NOT_FOUND), code::NOT_FOUND);
        assert_eq!(from_error_code(kc::INTERNAL_ERROR), code::INTERNAL_ERROR);
    }
}
