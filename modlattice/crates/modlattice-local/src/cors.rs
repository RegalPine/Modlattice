//! REST 跨域来源白名单（B11 §1：Web 工作台直连本地宿主）。
//!
//! 安全默认与 Remote MCP 传输一致（`modlattice_mcp::protocol::http::build_router`）：
//! **不放行任何跨域来源**，仅在显式给出白名单时按条目精确放行，不用 permissive
//! 通配。Local 宿主经环境变量 [`CORS_ALLOWED_ORIGINS_ENV`] 读取（逗号分隔的完整
//! `Origin` 值，例如 `http://127.0.0.1:5173`）。

/// 跨域来源白名单的环境变量名。
pub const CORS_ALLOWED_ORIGINS_ENV: &str = "MODLATTICE_CORS_ALLOWED_ORIGINS";

/// 解析逗号分隔的来源白名单（空白条目忽略）。
#[must_use]
pub fn parse_allowed_origins(raw: Option<&str>) -> Vec<String> {
    raw.map(|value| {
        value
            .split(',')
            .map(str::trim)
            .filter(|origin| !origin.is_empty())
            .map(str::to_string)
            .collect()
    })
    .unwrap_or_default()
}

/// 从环境变量读取来源白名单（未设置即不放行任何跨域来源）。
#[must_use]
pub fn allowed_origins_from_env() -> Vec<String> {
    parse_allowed_origins(std::env::var(CORS_ALLOWED_ORIGINS_ENV).ok().as_deref())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unset_env_yields_empty_allowlist() {
        assert!(parse_allowed_origins(None).is_empty());
    }

    #[test]
    fn comma_separated_origins_are_trimmed_and_blank_entries_dropped() {
        assert_eq!(
            parse_allowed_origins(Some(" http://127.0.0.1:5173 , ,http://localhost:5173,")),
            vec![
                "http://127.0.0.1:5173".to_string(),
                "http://localhost:5173".to_string()
            ]
        );
    }

    #[test]
    fn blank_value_yields_empty_allowlist() {
        assert!(parse_allowed_origins(Some("   ")).is_empty());
    }
}
