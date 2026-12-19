//! 文档源解析与需求导入入口（P2-2 · MLT-05-01 §5~§7）。
//!
//! ## 权威条款
//!
//! - MLT-05-01 §5：文档导入边界（Markdown / PlainText / CSV 三类本地源；LLM/远程源留阶段 3）
//! - MLT-05-01 §6：来源引用规则（每条 Raw 必须携带 sourceLocator，供 §11 追溯落盘）
//! - MLT-05-01 §7：幂等导入（同内容摘要 + 同 sourceId 的重复提交应命中幂等而非新增）
//!
//! ## 端口与适配器分离（IMPL-02 §4.8）
//!
//! [`DocumentParser`] 是领域端口（trait），本模块提供三个内置适配器：
//! [`MarkdownParser`] / [`PlainTextParser`] / [`CsvParser`]。LLM 类解析器留阶段 3 承接
//! （`ActorKind::AI_AGENT` 已就位），此处仅通过 [`LlmParserStub`] 显式登记「未实现」。
//!
//! ## 不做
//!
//! - 不做 Capability 装配（属 runtime）
//! - 不做 Model 落库（属 application + runtime 装配）
//! - 不做 Requirement 结构抽取（属 [`crate::extraction`]）

use modlattice_kernel::{DomainError, DomainResult, EntityId, RequirementId, Timestamp};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

use crate::error::RequirementFailure;

/// 文档源类别（MLT-05-01 §5 三类本地源 + 一类预留）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SourceKind {
    /// Markdown 文档（默认按标题 + 段落切分）。
    Markdown,
    /// 纯文本（按空行分段）。
    PlainText,
    /// 结构化 CSV（列头 requirement_id/statement/priority/...）。
    Csv,
    /// LLM 增强解析入口（阶段 3 承接；本切片只登记不实现）。
    LlmAssisted,
}

impl SourceKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Markdown => "MARKDOWN",
            Self::PlainText => "PLAIN_TEXT",
            Self::Csv => "CSV",
            Self::LlmAssisted => "LLM_ASSISTED",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "MARKDOWN" => Some(Self::Markdown),
            "PLAIN_TEXT" => Some(Self::PlainText),
            "CSV" => Some(Self::Csv),
            "LLM_ASSISTED" => Some(Self::LlmAssisted),
            _ => None,
        }
    }

    pub const ALL: [SourceKind; 4] = [
        Self::Markdown,
        Self::PlainText,
        Self::Csv,
        Self::LlmAssisted,
    ];
}

/// 原始文档源身份（`imported_document.id`）。
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct SourceId(String);

impl SourceId {
    pub fn generate() -> Self {
        Self(EntityId::now_v7().to_string())
    }

    pub fn new(text: impl Into<String>) -> Self {
        Self(text.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// 文档内定位符（MLT-05-01 §6 追溯锚点：文件路径 + 行/段/标题号）。
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SourceLocator {
    pub source_id: SourceId,
    pub source_kind: SourceKind,
    /// 段落 / 标题 / CSV 行号（依 kind 而异；Markdown 走 heading path，CSV 走 1-based 行）。
    pub position: String,
    /// 原文摘要（canonical sha256；供 §7 幂等判定）。
    pub raw_digest: String,
}

/// 解析产出的原始需求条目（尚未收敛到 [`crate::RequirementSpec`]，属抽取阶段的输入）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RawRequirement {
    /// 建议分配的业务身份（由抽取层最终定；此处可为占位 ID）。
    pub provisional_id: RequirementId,
    /// 原文陈述（未做规范化）。
    pub statement: String,
    /// 定位符。
    pub locator: SourceLocator,
    /// 可选标题（Markdown / 结构化 CSV 常有）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub heading: Option<String>,
    /// 原文标签（例：`[FR-001]` / `[NFR-PERF]` / `[SHOULD]`）——供 §6 分类。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub markers: Vec<String>,
    /// 采集时间（幂等判定的次要维度）。
    pub imported_at: Timestamp,
}

/// 文档解析端口（MLT-05-01 §5 边界：三类内置 + LLM 预留）。
pub trait DocumentParser: Send + Sync {
    /// 本解析器适用的源类别。
    fn kind(&self) -> SourceKind;

    /// 把整份文档切成 RawRequirement 列表。空文档返回空集；解析失败返回 `INVALID_ARGUMENT`。
    fn parse(&self, source_id: &SourceId, text: &str) -> DomainResult<Vec<RawRequirement>>;
}

// ────────────────────────────── Markdown ──────────────────────────────

/// Markdown 解析器：按 `#` / `##` / `###` 标题切段，段内正文即 statement。
pub struct MarkdownParser;

impl DocumentParser for MarkdownParser {
    fn kind(&self) -> SourceKind {
        SourceKind::Markdown
    }

    fn parse(&self, source_id: &SourceId, text: &str) -> DomainResult<Vec<RawRequirement>> {
        let mut out = Vec::new();
        let mut current_heading: Option<String> = None;
        let mut current_body: Vec<String> = Vec::new();
        let mut line_no = 0usize;
        let mut heading_line = 0usize;

        let flush = |body: &mut Vec<String>,
                     heading: &Option<String>,
                     line_at: usize,
                     out: &mut Vec<RawRequirement>|
         -> DomainResult<()> {
            let joined = body.join(" ").trim().to_string();
            if joined.is_empty() {
                return Ok(());
            }
            let mut markers = Vec::new();
            let cleaned = extract_markers(&joined, &mut markers);
            let locator = SourceLocator {
                source_id: source_id.clone(),
                source_kind: SourceKind::Markdown,
                position: format!("line:{line_at}"),
                raw_digest: digest_text(&cleaned),
            };
            out.push(RawRequirement {
                provisional_id: RequirementId::generate(),
                statement: cleaned,
                locator,
                heading: heading.clone(),
                markers,
                imported_at: Timestamp::now_utc(),
            });
            body.clear();
            Ok(())
        };

        for raw in text.lines() {
            line_no += 1;
            let line = raw.trim_end();
            if let Some(h) = line.strip_prefix('#') {
                flush(&mut current_body, &current_heading, heading_line, &mut out)?;
                current_heading = Some(h.trim_start_matches('#').trim().to_string());
                heading_line = line_no;
            } else if line.trim().is_empty() {
                // 空行：不 flush（Markdown 段落间允许空行）。
                if !current_body.is_empty() {
                    flush(&mut current_body, &current_heading, heading_line, &mut out)?;
                }
            } else {
                current_body.push(line.to_string());
            }
        }
        flush(&mut current_body, &current_heading, heading_line, &mut out)?;
        Ok(out)
    }
}

// ────────────────────────────── PlainText ──────────────────────────────

/// 纯文本解析器：按空行分段。
pub struct PlainTextParser;

impl DocumentParser for PlainTextParser {
    fn kind(&self) -> SourceKind {
        SourceKind::PlainText
    }

    fn parse(&self, source_id: &SourceId, text: &str) -> DomainResult<Vec<RawRequirement>> {
        let mut out = Vec::new();
        let mut paragraph: Vec<String> = Vec::new();
        let mut start_line = 1usize;
        let mut cursor = 0usize;
        let flush = |paragraph: &mut Vec<String>,
                     start: usize,
                     out: &mut Vec<RawRequirement>|
         -> DomainResult<()> {
            let joined = paragraph.join(" ").trim().to_string();
            if joined.is_empty() {
                return Ok(());
            }
            let mut markers = Vec::new();
            let cleaned = extract_markers(&joined, &mut markers);
            let locator = SourceLocator {
                source_id: source_id.clone(),
                source_kind: SourceKind::PlainText,
                position: format!("line:{start}"),
                raw_digest: digest_text(&cleaned),
            };
            out.push(RawRequirement {
                provisional_id: RequirementId::generate(),
                statement: cleaned,
                locator,
                heading: None,
                markers,
                imported_at: Timestamp::now_utc(),
            });
            paragraph.clear();
            Ok(())
        };
        for raw in text.lines() {
            cursor += 1;
            if raw.trim().is_empty() {
                flush(&mut paragraph, start_line, &mut out)?;
                start_line = cursor + 1;
            } else {
                if paragraph.is_empty() {
                    start_line = cursor;
                }
                paragraph.push(raw.to_string());
            }
        }
        flush(&mut paragraph, start_line, &mut out)?;
        Ok(out)
    }
}

// ────────────────────────────── CSV ──────────────────────────────

/// CSV 解析器：MLT-05-01 §5.3 约定的列头 `requirement_id,statement,priority[,category]`。
///
/// 简易实现：逗号分隔、双引号包裹允许逗号；无引号转义（阶段 2 边界，复杂转义留 P2-7 类型系统）。
pub struct CsvParser;

impl DocumentParser for CsvParser {
    fn kind(&self) -> SourceKind {
        SourceKind::Csv
    }

    fn parse(&self, source_id: &SourceId, text: &str) -> DomainResult<Vec<RawRequirement>> {
        let mut lines = text.lines().filter(|l| !l.trim().is_empty());
        let header = lines.next().ok_or_else(|| {
            RequirementFailure::missing_field("csv.header", "CSV 必须有列头行（MLT-05-01 §5.3）")
        })?;
        let cols = split_csv_line(header);
        let idx_statement = cols.iter().position(|c| *c == "statement").ok_or_else(|| {
            RequirementFailure::missing_field("csv.header.statement", "列头缺 statement 列")
        })?;
        let idx_id = cols.iter().position(|c| *c == "requirement_id");
        let idx_priority = cols.iter().position(|c| *c == "priority");
        let idx_category = cols.iter().position(|c| *c == "category");

        let mut out = Vec::new();
        for (row_i, row) in lines.enumerate() {
            let cells = split_csv_line(row);
            let Some(statement) = cells.get(idx_statement) else {
                continue;
            };
            if statement.trim().is_empty() {
                continue;
            }
            let mut markers = Vec::new();
            if let Some(p) = idx_priority.and_then(|i| cells.get(i)) {
                markers.push(format!("priority:{p}"));
            }
            if let Some(c) = idx_category.and_then(|i| cells.get(i)) {
                markers.push(format!("category:{c}"));
            }
            if let Some(id) = idx_id.and_then(|i| cells.get(i)) {
                markers.push(format!("rid:{id}"));
            }
            let cleaned = extract_markers(statement, &mut Vec::new());
            let locator = SourceLocator {
                source_id: source_id.clone(),
                source_kind: SourceKind::Csv,
                position: format!("row:{}", row_i + 2), // 含表头偏移
                raw_digest: digest_text(&cleaned),
            };
            out.push(RawRequirement {
                provisional_id: RequirementId::generate(),
                statement: cleaned,
                locator,
                heading: None,
                markers,
                imported_at: Timestamp::now_utc(),
            });
        }
        Ok(out)
    }
}

fn split_csv_line(line: &str) -> Vec<String> {
    let mut cells = Vec::new();
    let mut current = String::new();
    let mut in_quote = false;
    for ch in line.chars() {
        match ch {
            '"' => in_quote = !in_quote,
            ',' if !in_quote => {
                cells.push(current.trim().to_string());
                current = String::new();
            }
            other => current.push(other),
        }
    }
    cells.push(current.trim().to_string());
    cells
}

/// 抽取 `[FR-001]` / `[NFR-PERF]` / `[SHOULD]` 形式的方括号标签。
#[allow(clippy::while_let_on_iterator)]
fn extract_markers(text: &str, markers: &mut Vec<String>) -> String {
    let mut cleaned = String::with_capacity(text.len());
    let mut iter = text.chars().peekable();
    while let Some(c) = iter.next() {
        if c == '[' {
            let mut buf = String::new();
            let mut closed = false;
            while let Some(inner) = iter.next() {
                if inner == ']' {
                    closed = true;
                    break;
                }
                buf.push(inner);
            }
            if closed && !buf.is_empty() && buf.len() <= 32 {
                markers.push(buf);
            } else if !closed {
                cleaned.push(c);
                cleaned.push_str(&buf);
            }
        } else {
            cleaned.push(c);
        }
    }
    // 折叠多余空白。
    cleaned.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// sha256 摘要（kernel canonical 摘要链的单点口径；此处仅取文本 hash 作幂等键）。
fn digest_text(text: &str) -> String {
    use sha2::{Digest, Sha256};
    let mut hasher = Sha256::new();
    hasher.update(text.as_bytes());
    let result = hasher.finalize();
    let mut hex = String::with_capacity(result.len() * 2);
    for b in result.iter() {
        hex.push_str(&format!("{b:02x}"));
    }
    hex
}

/// LLM 增强解析入口（P2-2 显式登记为「未实现」；阶段 3 承接）。
pub struct LlmParserStub;

impl DocumentParser for LlmParserStub {
    fn kind(&self) -> SourceKind {
        SourceKind::LlmAssisted
    }

    fn parse(&self, _source_id: &SourceId, _text: &str) -> DomainResult<Vec<RawRequirement>> {
        Err(DomainError::new(
            modlattice_kernel::ErrorCategory::Validation,
            modlattice_kernel::code::VALIDATION_FAILED,
            "LLM 增强解析属阶段 3 交付（P2-2 边界内不实现；见计划文档 §176）",
        ))
    }
}

/// 导入去重：按 `(sourceId, rawDigest)` 剔除重复条目（MLT-05-01 §7 幂等）。
#[must_use]
pub fn dedup_by_digest(items: Vec<RawRequirement>) -> Vec<RawRequirement> {
    let mut seen: BTreeSet<(String, String)> = BTreeSet::new();
    items
        .into_iter()
        .filter(|r| {
            let key = (
                r.locator.source_id.as_str().to_string(),
                r.locator.raw_digest.clone(),
            );
            seen.insert(key)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;

    fn sid() -> SourceId {
        SourceId::new("src-test-1")
    }

    #[test]
    fn markdown_splits_by_heading() {
        let doc = "# 登录\n用户应能以邮箱登录。\n\n# 密码\n密码应满足 8-64 位。";
        let items = MarkdownParser.parse(&sid(), doc).unwrap();
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].heading.as_deref(), Some("登录"));
        assert!(items[0].statement.contains("邮箱"));
    }

    #[test]
    fn markdown_extracts_bracket_markers() {
        let doc = "# FR\n[FR-001] 系统应允许用户下单";
        let items = MarkdownParser.parse(&sid(), doc).unwrap();
        assert_eq!(items[0].markers, vec!["FR-001".to_string()]);
        assert_eq!(items[0].statement, "系统应允许用户下单");
    }

    #[test]
    fn plaintext_splits_on_blank_line() {
        let doc = "第一行段落继续\n第二段前空行\n\n新段落";
        let items = PlainTextParser.parse(&sid(), doc).unwrap();
        assert_eq!(items.len(), 2);
    }

    #[test]
    fn csv_requires_statement_column() {
        let err = CsvParser.parse(&sid(), "id,text\n1,foo").unwrap_err();
        assert!(err.message.contains("statement"));
    }

    #[test]
    fn csv_parses_with_priority_and_category() {
        let doc = "requirement_id,statement,priority,category\nR1,系统应响应,MEDIUM,FUNCTIONAL";
        let items = CsvParser.parse(&sid(), doc).unwrap();
        assert_eq!(items.len(), 1);
        assert!(items[0].markers.contains(&"priority:MEDIUM".to_string()));
        assert!(
            items[0]
                .markers
                .contains(&"category:FUNCTIONAL".to_string())
        );
    }

    #[test]
    fn llm_stub_returns_not_implemented() {
        let err = LlmParserStub.parse(&sid(), "anything").unwrap_err();
        assert!(err.message.contains("阶段 3"));
    }

    #[test]
    fn dedup_removes_same_source_and_digest() {
        let a = RawRequirement {
            provisional_id: RequirementId::generate(),
            statement: "x".into(),
            locator: SourceLocator {
                source_id: sid(),
                source_kind: SourceKind::PlainText,
                position: "line:1".into(),
                raw_digest: "aaa".into(),
            },
            heading: None,
            markers: vec![],
            imported_at: Timestamp::now_utc(),
        };
        let mut b = a.clone();
        b.statement = "y".into();
        let deduped = dedup_by_digest(vec![a, b]);
        assert_eq!(deduped.len(), 1);
    }
}
