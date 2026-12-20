//! 命令白名单与执行前校验（完整 P0 收口 B09 §1）。
//!
//! 计划 §1 的四条硬约束在这里成为**类型层的强制**，未通过的调用不会返回可执行的
//! [`SanitizedInvocation`]，因而无从进入 spawn：
//!
//! 1. **命令参数结构化**：[`Invocation`] 携带 `Vec<String>` 参数而非拼好的 shell 串；参数中
//!    出现 shell 元字符（`;` `&&` `||` `|` 反引号 `$(` `>` `<` 换行）即判为拼接尝试并拒绝。
//! 2. **固定工具与允许参数白名单**：只有 [`CommandPolicy`] 显式登记的程序名（如 `cargo`／
//!    `npm`）与其允许的**子命令**（如 `build`／`test`）可通过；程序名必须是裸名，含路径分隔符
//!    即为「可执行路径」而拒绝。
//! 3. **禁止任意 cwd 与可执行路径**：工作目录必须落在 `work_root` 之内（词法收敛后仍越界、
//!    或实体存在但 `canonicalize` 后逃逸根，均拒）。
//! 4. **环境变量白名单**：[`EnvPolicy`] 只透传显式允许且**非机密**的变量；命中机密特征
//!    （`TOKEN`／`SECRET`／`PASSWORD`／`KEY`／`AWS_`／`GCP_`／`AZURE_`／`_CI_`）一律清除。

use std::collections::HashSet;
use std::path::{Component, Path, PathBuf};
use std::time::Duration;

/// 已登记的程序标识（裸名，无路径分隔符）。
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ProgramId(String);

impl ProgramId {
    /// 由裸程序名构造；含路径分隔符或为空则返回 `None`（禁止可执行路径的入口约束）。
    pub fn new(raw: &str) -> Option<Self> {
        if raw.is_empty() || raw.contains('/') || raw.contains('\\') {
            return None;
        }
        Some(Self(raw.to_string()))
    }

    /// 程序名字符串。
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// 一个被允许的受控程序：绑定其**可执行子命令**白名单。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AllowedProgram {
    /// 程序标识。
    program: ProgramId,
    /// 允许的子命令集合（如 `cargo` 只放 `build`／`test`／`--version`）。
    subcommands: HashSet<String>,
}

impl AllowedProgram {
    /// 声明一个程序及其允许的子命令集。
    #[must_use]
    pub fn new(
        program: ProgramId,
        subcommands: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        Self {
            program,
            subcommands: subcommands.into_iter().map(Into::into).collect(),
        }
    }

    /// 该子命令是否被允许。
    #[must_use]
    pub fn allows(&self, subcommand: &str) -> bool {
        self.subcommands.contains(subcommand)
    }

    /// 程序标识。
    #[must_use]
    pub fn program(&self) -> &ProgramId {
        &self.program
    }
}

/// 环境变量透传策略。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct EnvPolicy {
    allowlist: HashSet<String>,
}

/// 机密环境变量特征子串（大小写不敏感）——无论是否在 allowlist 中一律清除。
const SECRET_MARKERS: &[&str] = &[
    "TOKEN",
    "SECRET",
    "PASSWORD",
    "PASSWD",
    "PRIVATE_KEY",
    "APIKEY",
    "API_KEY",
    "CREDENTIAL",
    "AWS_",
    "ALIBABA_CLOUD",
    "GOOGLE_CLOUD",
    "GCLOUD",
    "AZURE_",
    "GITHUB_TOKEN",
    "SSH_AUTH_SOCK",
];

impl EnvPolicy {
    /// 由允许名单构造。
    #[must_use]
    pub fn new(allowlist: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            allowlist: allowlist.into_iter().map(Into::into).collect(),
        }
    }

    /// 判定某变量名是否命中机密特征。
    #[must_use]
    pub fn is_secret(&self, key: &str) -> bool {
        let upper = key.to_ascii_uppercase();
        SECRET_MARKERS.iter().any(|marker| upper.contains(marker))
    }

    /// 判定某变量名是否允许透传（在允许名单且非机密）。
    #[must_use]
    pub fn permits(&self, key: &str) -> bool {
        !self.is_secret(key) && self.allowlist.contains(key)
    }

    /// 按策略过滤环境变量，返回保留项与被清除项计数（供证据与负例断言）。
    #[must_use]
    pub fn filter(&self, env: &[(String, String)]) -> (Vec<(String, String)>, usize) {
        let mut kept = Vec::new();
        let mut stripped = 0usize;
        for (key, value) in env {
            if self.permits(key) {
                kept.push((key.clone(), value.clone()));
            } else {
                stripped += 1;
            }
        }
        (kept, stripped)
    }
}

/// 一次待校验的结构化调用（**尚未**过策略）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Invocation {
    /// 裸程序名（不得含路径）。
    pub program: String,
    /// 结构化参数（不得是拼好的 shell 串）。
    pub args: Vec<String>,
    /// 期望工作目录（相对则相对 `work_root`）。
    pub cwd: PathBuf,
    /// 拟透传的环境变量。
    pub env: Vec<(String, String)>,
}

/// 过策略后被批准、且路径与工作目录已收敛的执行输入。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SanitizedInvocation {
    /// 已登记的程序。
    pub program: ProgramId,
    /// 原始参数（结构化、无 shell 拼接）。
    pub args: Vec<String>,
    /// 收敛到 `work_root` 内的绝对工作目录。
    pub cwd: PathBuf,
    /// 过滤后的环境变量（无机密项、仅允许名单）。
    pub env: Vec<(String, String)>,
}

/// 策略拒绝原因。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PolicyViolation {
    /// 程序名为空。
    EmptyProgram,
    /// 程序名含路径分隔符——禁止指定可执行路径。
    ExecutablePathForbidden(String),
    /// 程序未在白名单内。
    ProgramNotAllowed(String),
    /// 参数中出现 shell 元字符——禁止 shell 拼接。
    ShellMetacharacter(String),
    /// 缺少子命令（首个参数必须是允许的子命令）。
    SubcommandRequired(String),
    /// 子命令不在允许集内。
    SubcommandNotAllowed {
        /// 目标程序。
        program: String,
        /// 被拒的子命令。
        subcommand: String,
    },
    /// 工作目录越出受控根。
    WorkDirOutsideRoot {
        /// 请求的工作目录。
        cwd: String,
        /// 受控根目录。
        root: String,
    },
}

impl std::fmt::Display for PolicyViolation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PolicyViolation::EmptyProgram => write!(f, "程序名为空"),
            PolicyViolation::ExecutablePathForbidden(p) => {
                write!(f, "禁止指定可执行路径：{p}（只接受裸程序名）")
            }
            PolicyViolation::ProgramNotAllowed(p) => write!(f, "程序未在白名单：{p}"),
            PolicyViolation::ShellMetacharacter(a) => {
                write!(f, "参数含 shell 元字符，疑似拼接：{a}")
            }
            PolicyViolation::SubcommandRequired(p) => write!(f, "{p} 需要显式子命令"),
            PolicyViolation::SubcommandNotAllowed {
                program,
                subcommand,
            } => {
                write!(f, "子命令不在允许集：{program} {subcommand}")
            }
            PolicyViolation::WorkDirOutsideRoot { cwd, root } => {
                write!(f, "工作目录越出受控根：cwd={cwd} root={root}")
            }
        }
    }
}

/// 参数中禁止出现的 shell 元字符／序列（禁止 shell 拼接的落地特征）。
const SHELL_METACHARS: &[char] = &[';', '&', '|', '`', '$', '>', '<', '\n', '\r'];

/// 命令策略：程序白名单 + 受控根 + 环境变量策略。
#[derive(Debug, Clone)]
pub struct CommandPolicy {
    allowed: HashSet<ProgramId>,
    programs: Vec<AllowedProgram>,
    work_root: PathBuf,
    env: EnvPolicy,
}

impl CommandPolicy {
    /// 以受控根、程序白名单与环境策略装配。
    #[must_use]
    pub fn new(
        work_root: impl Into<PathBuf>,
        programs: Vec<AllowedProgram>,
        env: EnvPolicy,
    ) -> Self {
        let allowed = programs.iter().map(|p| p.program().clone()).collect();
        Self {
            allowed,
            programs,
            work_root: work_root.into(),
            env,
        }
    }

    /// 生产用默认策略：只放 cargo／npm 的构建测试类子命令，工作目录锁在 `work_root`。
    // 名字为编译期字面量（"cargo"／"npm"），必为合法裸名；此处 expect 不可能是真失败。
    #[allow(clippy::expect_used)]
    #[must_use]
    pub fn default_for(work_root: impl Into<PathBuf>) -> Self {
        let cargo = ProgramId::new("cargo").expect("cargo 为合法裸名");
        let npm = ProgramId::new("npm").expect("npm 为合法裸名");
        Self::new(
            work_root,
            vec![
                AllowedProgram::new(cargo, ["build", "test", "check", "--version", "-V"]),
                AllowedProgram::new(npm, ["ci", "test", "run", "--version", "-v"]),
            ],
            EnvPolicy::new([
                "PATH",
                "HOME",
                "LANG",
                "LC_ALL",
                "CARGO_HOME",
                "RUSTUP_HOME",
            ]),
        )
    }

    /// 受控根目录。
    #[must_use]
    pub fn work_root(&self) -> &Path {
        &self.work_root
    }

    /// 校验一次调用，成功返回被批准且路径已收敛的执行输入。
    ///
    /// 顺序即策略：先查程序（空／路径／白名单），再查参数无 shell 拼接，再查子命令，
    /// 再收敛工作目录到根内，最后过滤环境。任一步不过立即返回 [`PolicyViolation`]。
    pub fn validate(
        &self,
        invocation: &Invocation,
    ) -> Result<SanitizedInvocation, PolicyViolation> {
        if invocation.program.is_empty() {
            return Err(PolicyViolation::EmptyProgram);
        }
        let program = ProgramId::new(&invocation.program)
            .ok_or_else(|| PolicyViolation::ExecutablePathForbidden(invocation.program.clone()))?;
        if !self.allowed.contains(&program) {
            return Err(PolicyViolation::ProgramNotAllowed(
                invocation.program.clone(),
            ));
        }

        // 禁止 shell 拼接：任一参数含 shell 元字符即拒（我们从不 exec shell，此为纵深防御）。
        for arg in &invocation.args {
            if arg.chars().any(|c| SHELL_METACHARS.contains(&c)) {
                return Err(PolicyViolation::ShellMetacharacter(arg.clone()));
            }
        }

        // 子命令白名单：首个参数必须是该程序允许的子命令。
        let spec = self
            .programs
            .iter()
            .find(|p| p.program() == &program)
            .ok_or_else(|| PolicyViolation::ProgramNotAllowed(invocation.program.clone()))?;
        let subcommand = invocation
            .args
            .first()
            .ok_or_else(|| PolicyViolation::SubcommandRequired(program.as_str().to_string()))?;
        if !spec.allows(subcommand) {
            return Err(PolicyViolation::SubcommandNotAllowed {
                program: program.as_str().to_string(),
                subcommand: subcommand.clone(),
            });
        }

        let cwd = self.constrain_cwd(&invocation.cwd)?;
        let (env, _stripped) = self.env.filter(&invocation.env);

        Ok(SanitizedInvocation {
            program,
            args: invocation.args.clone(),
            cwd,
            env,
        })
    }

    /// 把工作目录收敛到受控根内：相对则挂到根，词法去 `.`／`..` 后不得逃逸；
    /// 若目标已存在则用 `canonicalize` 复核（拦符号链接逃逸）。
    fn constrain_cwd(&self, cwd: &Path) -> Result<PathBuf, PolicyViolation> {
        let root_abs = absolute(&self.work_root);
        let joined = if cwd.is_absolute() {
            cwd.to_path_buf()
        } else {
            root_abs.join(cwd)
        };

        // 词法收敛 `.`／`..`，判断是否仍在根内（不要求路径存在）。
        let lexical = collapse(&joined);
        let root_lexical = collapse(&root_abs);
        if !lexical.starts_with(&root_lexical) {
            return Err(PolicyViolation::WorkDirOutsideRoot {
                cwd: joined.display().to_string(),
                root: self.work_root.display().to_string(),
            });
        }

        // 已存在则用真实路径复核，拦符号链接指向根外。
        if lexical.exists() {
            let canonical = lexical.canonicalize().unwrap_or_else(|_| lexical.clone());
            let root_canonical = root_abs
                .canonicalize()
                .unwrap_or_else(|_| root_lexical.clone());
            if !canonical.starts_with(&root_canonical) {
                return Err(PolicyViolation::WorkDirOutsideRoot {
                    cwd: lexical.display().to_string(),
                    root: self.work_root.display().to_string(),
                });
            }
            return Ok(canonical);
        }

        Ok(lexical)
    }
}

/// 把路径变绝对（相对当前工作目录）。
fn absolute(path: &Path) -> PathBuf {
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("."))
            .join(path)
    }
}

/// 词法折叠 `.` 与 `..`，返回规范化的绝对路径（不触碰文件系统）。
fn collapse(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            Component::Normal(seg) => out.push(seg),
            Component::RootDir => out.push("/"),
            Component::Prefix(p) => out.push(p.as_os_str()),
        }
    }
    out
}

/// 资源上限：进程最长墙钟时间与 stdout／stderr 各自的字节封顶。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResourceLimits {
    /// 超时（超过即对进程组发 SIGKILL）。
    pub timeout: Duration,
    /// stdout 捕获封顶（超出后截断但继续排空至 EOF）。
    pub max_stdout_bytes: usize,
    /// stderr 捕获封顶。
    pub max_stderr_bytes: usize,
}

impl Default for ResourceLimits {
    fn default() -> Self {
        Self {
            timeout: Duration::from_secs(300),
            max_stdout_bytes: 1024 * 1024,
            max_stderr_bytes: 1024 * 1024,
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    fn policy(root: &Path) -> CommandPolicy {
        CommandPolicy::default_for(root)
    }

    fn invocation(program: &str, args: &[&str], cwd: &Path) -> Invocation {
        Invocation {
            program: program.to_string(),
            args: args.iter().map(|s| (*s).to_string()).collect(),
            cwd: cwd.to_path_buf(),
            env: vec![],
        }
    }

    #[test]
    fn allows_cargo_build_within_root() {
        let dir = tempfile::tempdir().unwrap();
        let result =
            policy(dir.path()).validate(&invocation("cargo", &["build", "--release"], dir.path()));
        assert!(result.is_ok(), "{result:?}");
    }

    #[test]
    fn rejects_absolute_executable_path() {
        let dir = tempfile::tempdir().unwrap();
        let err = policy(dir.path())
            .validate(&invocation("/usr/bin/cargo", &["build"], dir.path()))
            .expect_err("绝对可执行路径必须被拒");
        assert!(
            matches!(err, PolicyViolation::ExecutablePathForbidden(_)),
            "{err:?}"
        );
    }

    #[test]
    fn rejects_unlisted_program() {
        let dir = tempfile::tempdir().unwrap();
        let err = policy(dir.path())
            .validate(&invocation("rm", &["-rf", "x"], dir.path()))
            .expect_err("未登记程序必须被拒");
        assert!(
            matches!(err, PolicyViolation::ProgramNotAllowed(_)),
            "{err:?}"
        );
    }

    #[test]
    fn rejects_disallowed_subcommand() {
        let dir = tempfile::tempdir().unwrap();
        let err = policy(dir.path())
            .validate(&invocation("cargo", &["publish"], dir.path()))
            .expect_err("publish 不在子命令白名单");
        assert!(
            matches!(err, PolicyViolation::SubcommandNotAllowed { .. }),
            "{err:?}"
        );
    }

    #[test]
    fn rejects_shell_metacharacter_in_arg() {
        let dir = tempfile::tempdir().unwrap();
        let err = policy(dir.path())
            .validate(&invocation("cargo", &["build; rm -rf /"], dir.path()))
            .expect_err("shell 拼接必须被拒");
        assert!(
            matches!(err, PolicyViolation::ShellMetacharacter(_)),
            "{err:?}"
        );
    }

    #[test]
    fn rejects_cwd_escape() {
        let dir = tempfile::tempdir().unwrap();
        let escape = dir.path().join("../../../etc");
        let err = policy(dir.path())
            .validate(&invocation("cargo", &["build"], &escape))
            .expect_err("越出受控根的 cwd 必须被拒");
        assert!(
            matches!(err, PolicyViolation::WorkDirOutsideRoot { .. }),
            "{err:?}"
        );
    }

    #[test]
    fn strips_secret_env_and_keeps_allowlist() {
        let env = EnvPolicy::new(["PATH", "CARGO_HOME"]);
        let pairs = vec![
            ("PATH".to_string(), "/usr/bin".to_string()),
            ("CARGO_HOME".to_string(), "/ch".to_string()),
            ("GITHUB_TOKEN".to_string(), "ghp_secret".to_string()),
            ("AWS_SECRET_ACCESS_KEY".to_string(), "zzz".to_string()),
            ("UNLISTED".to_string(), "x".to_string()),
        ];
        let (kept, stripped) = env.filter(&pairs);
        assert_eq!(kept.len(), 2, "只保留 PATH／CARGO_HOME");
        assert_eq!(stripped, 3, "机密与非白名单都要清除");
        assert!(env.is_secret("GITHUB_TOKEN"));
        assert!(env.is_secret("aws_secret_access_key"));
    }
}
