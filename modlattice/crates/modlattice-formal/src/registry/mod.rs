//! 契约注册表加载器（FVP3-01）。
//!
//! 把 FVP2 编译期嵌入的 `contracts/registry.yaml`（29 条：19 schema + 5 状态机 +
//! 5 规则）解析为结构化 [`crate::registry::ContractRegistry`]，并可用 [`kernel::ContentDigest`](
//! `modlattice_kernel::ContentDigest`) 现场重算每条 `schema_hash` 与嵌入字节比对
//! （§12⑤ 哈希不自证：registry 自述不采信，须可重算）。
//!
//! 本模块只做「加载 + 索引 + 哈希自证」，不做语义判定；Schema 编译见
//! [`crate::validation`]，状态机 / 结果语义 / 聚合执行器见各自模块。

use std::collections::HashMap;
use std::fmt;

use modlattice_kernel::ContentDigest;
use serde_json::Value;

use crate::contracts;

/// 契约种类，对应 `registry.yaml` 条目的 `kind` 字段。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContractKind {
    /// 顶层 JSON Schema。
    Schema,
    /// 状态机 YAML。
    StateMachine,
    /// 规则 YAML（结果映射 / 聚合策略）。
    Rule,
}

impl ContractKind {
    /// 从 `registry.yaml` 的 `kind` 字面量解析；未知取值返回 `None`。
    fn parse(raw: &str) -> Option<Self> {
        match raw {
            "schema" => Some(Self::Schema),
            "state_machine" => Some(Self::StateMachine),
            "rule" => Some(Self::Rule),
            _ => None,
        }
    }
}

/// 注册表加载 / 校验过程中可能出现的错误。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RegistryError {
    /// `registry.yaml` 非合法 YAML / JSON 树。
    Parse(String),
    /// 条目缺少必需字段。
    MissingField(String),
    /// 请求了注册表中不存在的契约 ID。
    UnknownContractId(String),
    /// `schema_hash` 与嵌入文件字节重算的 SHA-256 不符（§12⑤）。
    HashMismatch {
        /// 不符的契约文件相对路径。
        file: String,
        /// registry 记录的哈希值。
        expected: String,
        /// 现场重算得到的哈希值。
        actual: String,
    },
    /// Schema 编译失败（`$ref` 无法解析等）。
    Compile(String),
}

impl fmt::Display for RegistryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Parse(msg) => write!(f, "registry.yaml 解析失败: {msg}"),
            Self::MissingField(field) => write!(f, "契约条目缺少必需字段: {field}"),
            Self::UnknownContractId(id) => write!(f, "未知契约 ID: {id}"),
            Self::HashMismatch {
                file,
                expected,
                actual,
            } => write!(
                f,
                "schema_hash 与嵌入字节重算不符（{file}）: 记录 {expected} != 重算 {actual}"
            ),
            Self::Compile(msg) => write!(f, "Schema 编译失败: {msg}"),
        }
    }
}

impl std::error::Error for RegistryError {}

/// 一条契约依赖（`dependencies[]` 元素）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dependency {
    /// 被依赖契约 ID。
    pub contract_id: String,
    /// 版本约束表达式（如 `=1.0.0`）。
    pub version_constraint: String,
}

/// 一条注册表条目（`contracts[]` 元素）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContractEntry {
    /// 契约 ID（registry 内唯一）。
    pub contract_id: String,
    /// 契约人类可读名（如 `AggregationDecision`）。
    pub contract_name: String,
    /// 契约类别（COMMON / CORE / GOVERNANCE / …）。
    pub category: String,
    /// 契约版本。
    pub version: String,
    /// 契约种类。
    pub kind: ContractKind,
    /// 相对 `contracts/` 的文件路径（哈希自证的连接键）。
    pub file: String,
    /// 绝对 `$id` / schema_uri（若声明）。
    pub schema_uri: Option<String>,
    /// 哈希算法（应为 `SHA-256`）。
    pub hash_algorithm: String,
    /// registry 记录的哈希十六进制值。
    pub hash_value: String,
    /// 生命周期状态（ACTIVE / DRAFT）。
    pub lifecycle_status: String,
    /// 溯源规范。
    pub source_spec: String,
    /// 溯源条款。
    pub source_clause: String,
    /// 是否因规范缺口而阻塞（8 份最小骨架为 true）。
    pub blocked_on_spec: bool,
    /// 计划短名逻辑别名（若声明）。
    pub logical_alias: Option<String>,
    /// 依赖列表。
    pub dependencies: Vec<Dependency>,
}

/// 已加载的契约注册表（单一机器索引）。
#[derive(Debug, Clone)]
pub struct ContractRegistry {
    registry_id: String,
    registry_version: String,
    declared_count: usize,
    entries: Vec<ContractEntry>,
}

impl ContractRegistry {
    /// 从编译期嵌入的 `registry.yaml` 加载注册表。
    ///
    /// # Errors
    ///
    /// 顶层 YAML 非法、条目缺必需字段或 `kind` 未知时返回 [`RegistryError`]。
    pub fn load() -> Result<Self, RegistryError> {
        let root: Value = serde_yaml::from_str(contracts::registry())
            .map_err(|e| RegistryError::Parse(e.to_string()))?;
        let registry_id = req_str(&root, "registry_id")?.to_string();
        let registry_version = req_str(&root, "registry_version")?.to_string();
        let declared_count = root
            .get("contract_count")
            .and_then(Value::as_u64)
            .ok_or_else(|| RegistryError::MissingField("contract_count".to_string()))?
            as usize;
        let list = root
            .get("contracts")
            .and_then(Value::as_array)
            .ok_or_else(|| RegistryError::MissingField("contracts".to_string()))?;
        let mut entries = Vec::with_capacity(list.len());
        for item in list {
            entries.push(parse_entry(item)?);
        }
        Ok(Self {
            registry_id,
            registry_version,
            declared_count,
            entries,
        })
    }

    /// 注册表标识。
    pub fn registry_id(&self) -> &str {
        &self.registry_id
    }

    /// 注册表版本。
    pub fn registry_version(&self) -> &str {
        &self.registry_version
    }

    /// `registry.yaml` 自述的 `contract_count`（不等于条目实际数即视为漂移）。
    pub fn declared_count(&self) -> usize {
        self.declared_count
    }

    /// 实际解析出的条目数。
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// 注册表是否为空（编译期嵌入保证非空，仅为满足 `len_without_is_empty`）。
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// 全部条目切片。
    pub fn entries(&self) -> &[ContractEntry] {
        &self.entries
    }

    /// 按契约 ID 查找条目。
    pub fn find(&self, contract_id: &str) -> Option<&ContractEntry> {
        self.entries.iter().find(|e| e.contract_id == contract_id)
    }

    /// 某一种类的全部条目。
    pub fn entries_of_kind(&self, kind: ContractKind) -> Vec<&ContractEntry> {
        self.entries.iter().filter(|e| e.kind == kind).collect()
    }

    /// 用嵌入字节重算每条 `schema_hash` 并与 registry 记录比对（§12⑤）。
    ///
    /// 返回成功核验的条目数；任一条目文件缺失或哈希不符即返回 [`RegistryError`]。
    ///
    /// # Errors
    ///
    /// 某条目 `file` 在嵌入清单中无对应内容，或重算 SHA-256 与记录不符。
    pub fn verify_hashes(&self) -> Result<usize, RegistryError> {
        let embedded = embedded_index();
        let mut verified = 0usize;
        for entry in &self.entries {
            let content = embedded
                .get(entry.file.as_str())
                .ok_or_else(|| RegistryError::MissingField(format!("嵌入缺失: {}", entry.file)))?;
            let actual = ContentDigest::of_bytes(content.as_bytes()).to_hex();
            if actual != entry.hash_value {
                return Err(RegistryError::HashMismatch {
                    file: entry.file.clone(),
                    expected: entry.hash_value.clone(),
                    actual,
                });
            }
            verified += 1;
        }
        Ok(verified)
    }
}

/// 解析单条注册表条目。
fn parse_entry(item: &Value) -> Result<ContractEntry, RegistryError> {
    let kind = ContractKind::parse(req_str(item, "kind")?)
        .ok_or_else(|| RegistryError::MissingField(format!("未知 kind: {:?}", item.get("kind"))))?;
    let hash = item
        .get("schema_hash")
        .ok_or_else(|| RegistryError::MissingField("schema_hash".to_string()))?;
    let dependencies = item
        .get("dependencies")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(|d| {
                    Some(Dependency {
                        contract_id: d.get("contract_id")?.as_str()?.to_string(),
                        version_constraint: d
                            .get("version_constraint")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .to_string(),
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    Ok(ContractEntry {
        contract_id: req_str(item, "contract_id")?.to_string(),
        contract_name: req_str(item, "contract_name")?.to_string(),
        category: req_str(item, "contract_category")?.to_string(),
        version: req_str(item, "contract_version")?.to_string(),
        kind,
        file: req_str(item, "file")?.to_string(),
        schema_uri: item
            .get("schema_uri")
            .and_then(Value::as_str)
            .map(str::to_string),
        hash_algorithm: req_str(hash, "algorithm")?.to_string(),
        hash_value: req_str(hash, "value")?.to_string(),
        lifecycle_status: req_str(item, "lifecycle_status")?.to_string(),
        source_spec: req_str(item, "source_spec")?.to_string(),
        source_clause: req_str(item, "source_clause")?.to_string(),
        blocked_on_spec: item
            .get("blocked_on_spec")
            .and_then(Value::as_bool)
            .unwrap_or(false),
        logical_alias: item
            .get("logical_alias")
            .and_then(Value::as_str)
            .map(str::to_string),
        dependencies,
    })
}

/// 读取一个必需字符串字段；缺失或非字符串返回 [`RegistryError::MissingField`]。
fn req_str<'a>(obj: &'a Value, key: &str) -> Result<&'a str, RegistryError> {
    obj.get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| RegistryError::MissingField(key.to_string()))
}

/// 建立「相对 `contracts/` 文件路径 → 编译期嵌入原文」映射（29 条）。
///
/// 键与 `registry.yaml` 的 `file` 字段严格对齐：
/// `schemas/<name>.schema.json`、`state-machines/<name>.yaml`、`rules/<name>.yaml`。
/// 仅在函数作用域内构造（owned 键、随返回即释放），不泄漏内存。
pub fn embedded_index() -> HashMap<String, &'static str> {
    let mut map = HashMap::with_capacity(29);
    for cf in contracts::schemas() {
        map.insert(format!("schemas/{}.schema.json", cf.name), cf.content);
    }
    for cf in contracts::state_machines() {
        map.insert(format!("state-machines/{}.yaml", cf.name), cf.content);
    }
    for cf in contracts::rules() {
        map.insert(format!("rules/{}.yaml", cf.name), cf.content);
    }
    map
}
