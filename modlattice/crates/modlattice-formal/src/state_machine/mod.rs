//! 状态机执行器（FVP3-02）。
//!
//! 从 [`crate::contracts`] 编译期嵌入的 5 份状态机 YAML 加载 [`crate::state_machine::StateMachineSet`]，
//! 按 MLT-FV-CORE-IMPL-001 §8.2 转换执行流程（幂等 → 加载对象/状态机 → 当前状态 →
//! 转换关系 → Guard → 权限 → 版本 → 原子更新）对 [`crate::state_machine::TransitionRequest`] 做**结构化裁决**。
//!
//! 元组映射（MLT-FV-CORE-002 §3.1 ⟨S,S0,F,T,G,A,E⟩）：S=`states`、S0=`initial_state`、
//! T=`transitions`、G=`guard`、E=`event`；**终态集 F 由 `states − 任何 transition.from`
//! 推导**（YAML 无显式终态字段，见计划 §0 F4）；动作 A 定义为「纯函数无副作用 + 审计
//! 事件由 FVP3-05 发出」，本执行器不改状态、不落库。
//!
//! 拒绝时返回 §8.3 稳定错误码（C3 改名后：`AUTHORIZATION_DENIED` / `RESOURCE_NOT_FOUND`
//! / `REVISION_CONFLICT`，见 `interface-registry.yaml`）。真实权限/幂等谓词属 FVP3-05
//! 编排，本模块以请求内标志驱动判定，使七码各可被独立测出（§12③）。

use std::collections::{BTreeSet, HashMap};

use serde_json::Value;

use crate::contracts;
use crate::registry::RegistryError;

/// 单条状态转换定义（`transitions[]` 元素）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transition {
    /// 转换 ID（YAML `id`）。
    pub id: String,
    /// 源状态。
    pub from: String,
    /// 目标状态。
    pub to: String,
    /// 触发事件。
    pub event: String,
    /// 守卫条件名列表（`guard`，空表示无守卫）。
    pub guards: Vec<String>,
}

/// 一台已加载的状态机（元组 ⟨S,S0,F,T,G,E⟩ 的机器可读投影）。
#[derive(Debug, Clone)]
pub struct StateMachine {
    machine_id: String,
    version: String,
    initial: String,
    states: BTreeSet<String>,
    froms: BTreeSet<String>,
    by_key: HashMap<(String, String), Transition>,
    transitions: Vec<Transition>,
}

impl StateMachine {
    /// 机器 ID。
    pub fn machine_id(&self) -> &str {
        &self.machine_id
    }

    /// 机器版本。
    pub fn version(&self) -> &str {
        &self.version
    }

    /// 初始状态 S0。
    pub fn initial(&self) -> &str {
        &self.initial
    }

    /// 状态全集 S。
    pub fn states(&self) -> &BTreeSet<String> {
        &self.states
    }

    /// 全部转换定义 T。
    pub fn transitions(&self) -> &[Transition] {
        &self.transitions
    }

    /// 是否含某状态。
    pub fn has_state(&self, state: &str) -> bool {
        self.states.contains(state)
    }

    /// 派生终态集 F：从不作为任何转换 `from` 的状态（计划 §0 F4）。
    pub fn terminal_states(&self) -> BTreeSet<String> {
        self.states.difference(&self.froms).cloned().collect()
    }

    /// 某状态是否为终态。
    pub fn is_terminal(&self, state: &str) -> bool {
        self.has_state(state) && !self.froms.contains(state)
    }

    /// 按 (from, event) 查找转换。
    pub fn find_transition(&self, from: &str, event: &str) -> Option<&Transition> {
        self.by_key.get(&(from.to_string(), event.to_string()))
    }
}

/// §8.3 状态机拒绝诊断码（C3 改名后集合）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiagnosticCode {
    /// 非法转换（源态未知或 (from,event) 无匹配转换）。
    InvalidTransition,
    /// 守卫未满足。
    GuardFailed,
    /// 权限不足（原 PERMISSION_DENIED，经 C3 改名）。
    AuthorizationDenied,
    /// 版本/并发冲突（原 VERSION_CONFLICT，C3 沿用 REVISION_CONFLICT）。
    RevisionConflict,
    /// 幂等键冲突（重复请求）。
    IdempotencyKeyConflict,
    /// 对象不存在（原 OBJECT_NOT_FOUND，经 C3 改名）。
    ResourceNotFound,
    /// 状态机不存在。
    StateMachineNotFound,
}

impl DiagnosticCode {
    /// 稳定 SCREAMING 码字符串。
    pub fn as_code(self) -> &'static str {
        match self {
            Self::InvalidTransition => "INVALID_TRANSITION",
            Self::GuardFailed => "GUARD_FAILED",
            Self::AuthorizationDenied => "AUTHORIZATION_DENIED",
            Self::RevisionConflict => "REVISION_CONFLICT",
            Self::IdempotencyKeyConflict => "IDEMPOTENCY_KEY_CONFLICT",
            Self::ResourceNotFound => "RESOURCE_NOT_FOUND",
            Self::StateMachineNotFound => "STATE_MACHINE_NOT_FOUND",
        }
    }
}

impl std::fmt::Display for DiagnosticCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_code())
    }
}

/// 一次转换请求（供 §8.2 流程按序裁决；标志驱动各类拒绝）。
#[derive(Debug, Clone)]
pub struct TransitionRequest<'a> {
    /// 目标状态机 ID。
    pub machine_id: &'a str,
    /// 对象当前状态。
    pub current_state: &'a str,
    /// 触发事件。
    pub event: &'a str,
    /// 调用方声明「已满足」的守卫名集合（引擎据转换定义核对差集）。
    pub satisfied_guards: &'a BTreeSet<String>,
    /// 对象是否存在（false → RESOURCE_NOT_FOUND）。
    pub object_exists: bool,
    /// 执行主体是否具备权限（false → AUTHORIZATION_DENIED）。
    pub actor_permitted: bool,
    /// 期望版本（乐观锁）。
    pub expected_version: u64,
    /// 当前实际版本。
    pub current_version: u64,
    /// 是否命中幂等键冲突（true → IDEMPOTENCY_KEY_CONFLICT，最先检查）。
    pub idempotency_conflict: bool,
}

/// 转换裁决结果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TransitionOutcome {
    /// 通过：给出目标态与递增后的版本（原子更新由 FVP3-05 落账）。
    Accepted {
        /// 状态机 ID。
        machine_id: String,
        /// 源状态。
        from: String,
        /// 目标状态。
        to: String,
        /// 触发事件。
        event: String,
        /// 转换 ID。
        transition_id: String,
        /// 结果版本（`current_version + 1`）。
        resulting_version: u64,
    },
    /// 拒绝：给出稳定诊断码与原因。
    Rejected {
        /// 拒绝码。
        code: DiagnosticCode,
        /// 可读原因。
        reason: String,
    },
}

/// 5 台状态机的集合。
#[derive(Debug, Clone)]
pub struct StateMachineSet {
    machines: HashMap<String, StateMachine>,
}

impl StateMachineSet {
    /// 加载全部 5 份状态机 YAML。
    ///
    /// # Errors
    ///
    /// YAML 非法、缺必需字段、初始态不在 `states` 内、或 (from,event) 重复时返回
    /// [`RegistryError`]。
    pub fn load_all() -> Result<Self, RegistryError> {
        let mut machines = HashMap::new();
        for cf in contracts::state_machines() {
            let sm = parse_machine(cf.content, cf.name)?;
            if machines.contains_key(&sm.machine_id) {
                return Err(RegistryError::Parse(format!(
                    "machine_id 重复: {}",
                    sm.machine_id
                )));
            }
            machines.insert(sm.machine_id.clone(), sm);
        }
        Ok(Self { machines })
    }

    /// 机器数量（应为 5）。
    pub fn len(&self) -> usize {
        self.machines.len()
    }

    /// 集合是否为空（编译期嵌入保证非空，仅为满足 `len_without_is_empty`）。
    pub fn is_empty(&self) -> bool {
        self.machines.is_empty()
    }

    /// 按 ID 取机器。
    pub fn get(&self, machine_id: &str) -> Option<&StateMachine> {
        self.machines.get(machine_id)
    }

    /// 全部机器 ID（排序，稳定）。
    pub fn machine_ids(&self) -> BTreeSet<&str> {
        self.machines.keys().map(String::as_str).collect()
    }

    /// 按 §8.2 流程对请求做结构化裁决（纯函数，不改状态、不落库）。
    #[must_use]
    pub fn validate_transition(&self, req: &TransitionRequest<'_>) -> TransitionOutcome {
        // 1) 幂等键（§8.2 首步）。
        if req.idempotency_conflict {
            return reject(
                DiagnosticCode::IdempotencyKeyConflict,
                "命中重复转换请求（幂等键冲突）",
            );
        }
        // 2) 加载状态机。
        let Some(machine) = self.machines.get(req.machine_id) else {
            return reject(
                DiagnosticCode::StateMachineNotFound,
                format!("状态机不存在: {}", req.machine_id),
            );
        };
        // 3) 加载对象。
        if !req.object_exists {
            return reject(
                DiagnosticCode::ResourceNotFound,
                format!("转换对象不存在（machine={}）", req.machine_id),
            );
        }
        // 4) 当前状态合法性。
        if !machine.has_state(req.current_state) {
            return reject(
                DiagnosticCode::InvalidTransition,
                format!("当前状态不在机器状态集: {}", req.current_state),
            );
        }
        // 5) 转换关系 (from, event)。
        let Some(transition) = machine.find_transition(req.current_state, req.event) else {
            return reject(
                DiagnosticCode::InvalidTransition,
                format!("无匹配转换: from={} event={}", req.current_state, req.event),
            );
        };
        // 6) Guard。
        let missing: Vec<&String> = transition
            .guards
            .iter()
            .filter(|g| !req.satisfied_guards.contains(g.as_str()))
            .collect();
        if !missing.is_empty() {
            return reject(
                DiagnosticCode::GuardFailed,
                format!("守卫未满足: {:?}", missing.to_vec()),
            );
        }
        // 7) 权限。
        if !req.actor_permitted {
            return reject(DiagnosticCode::AuthorizationDenied, "执行主体无该转换权限");
        }
        // 8) 版本（乐观锁）。
        if req.expected_version != req.current_version {
            return reject(
                DiagnosticCode::RevisionConflict,
                format!(
                    "版本冲突: expected={} current={}",
                    req.expected_version, req.current_version
                ),
            );
        }
        // 9) 通过。
        TransitionOutcome::Accepted {
            machine_id: machine.machine_id.clone(),
            from: req.current_state.to_string(),
            to: transition.to.clone(),
            event: req.event.to_string(),
            transition_id: transition.id.clone(),
            resulting_version: req.current_version + 1,
        }
    }
}

/// 构造拒绝结果。
fn reject(code: DiagnosticCode, reason: impl Into<String>) -> TransitionOutcome {
    TransitionOutcome::Rejected {
        code,
        reason: reason.into(),
    }
}

/// 解析单份状态机 YAML。
fn parse_machine(content: &str, label: &str) -> Result<StateMachine, RegistryError> {
    let root: Value = serde_yaml::from_str(content)
        .map_err(|e| RegistryError::Parse(format!("{label}: YAML 非法: {e}")))?;
    let sm = root
        .get("state_machine")
        .ok_or_else(|| RegistryError::MissingField(format!("{label}: 缺 state_machine")))?;
    let machine_id = req_str(sm, "machine_id", label)?.to_string();
    let version = req_str(sm, "version", label)?.to_string();
    let initial = req_str(sm, "initial_state", label)?.to_string();
    let states = sm
        .get("states")
        .and_then(Value::as_array)
        .ok_or_else(|| RegistryError::MissingField(format!("{label}: states 非数组")))?
        .iter()
        .map(|s| {
            s.as_str()
                .map(str::to_string)
                .ok_or_else(|| RegistryError::Parse(format!("{label}: 状态名非字符串")))
        })
        .collect::<Result<BTreeSet<String>, RegistryError>>()?;
    if !states.contains(&initial) {
        return Err(RegistryError::Parse(format!(
            "{label}: initial_state {initial} 不在 states 内"
        )));
    }
    let list = sm
        .get("transitions")
        .and_then(Value::as_array)
        .ok_or_else(|| RegistryError::MissingField(format!("{label}: transitions 非数组")))?;
    let mut by_key = HashMap::new();
    let mut transitions = Vec::new();
    let mut froms = BTreeSet::new();
    for item in list {
        let id = req_str(item, "id", label)?.to_string();
        let from = req_str(item, "from", label)?.to_string();
        let to = req_str(item, "to", label)?.to_string();
        let event = req_str(item, "event", label)?.to_string();
        if !states.contains(&from) || !states.contains(&to) {
            return Err(RegistryError::Parse(format!(
                "{label}: 转换 {id} 端点不在 states 内（{from}->{to}）"
            )));
        }
        let guards = item
            .get("guard")
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .filter_map(|g| g.as_str().map(str::to_string))
                    .collect()
            })
            .unwrap_or_default();
        froms.insert(from.clone());
        let transition = Transition {
            id,
            from: from.clone(),
            to,
            event: event.clone(),
            guards,
        };
        if by_key.insert((from, event), transition.clone()).is_some() {
            return Err(RegistryError::Parse(format!(
                "{label}: (from,event) 转换重复"
            )));
        }
        transitions.push(transition);
    }
    Ok(StateMachine {
        machine_id,
        version,
        initial,
        states,
        froms,
        by_key,
        transitions,
    })
}

/// 读取必需字符串字段。
fn req_str<'a>(obj: &'a Value, key: &str, label: &str) -> Result<&'a str, RegistryError> {
    obj.get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| RegistryError::MissingField(format!("{label}: 缺字段 {key}")))
}
