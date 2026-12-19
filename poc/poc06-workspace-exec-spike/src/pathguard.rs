//! Workspace Root 与路径规范化/符号链接防护（ARCH-015 §12.2 第 1/2/3 项，§12.3 前两条）。
//!
//! 结论属性：预研 spike。设计目标是让「未授权 Workspace 访问」与「路径逃逸」在**接口层**
//! 就无法表达，而不是靠调用方自觉传对参数：
//! - 任何文件操作都必须先经 [`WorkspaceRoot::open`]（构造即 `canonicalize`）；
//! - 只有 [`WorkspaceRoot::resolve`] 返回的 [`SafePath`] 才允许交给写入层；
//! - `SafePath` 不暴露内部 `PathBuf` 的可变构造入口，也无法从任意路径转成。

use poc01_domain_core::error::{DomainError, DomainResult, ErrorCategory};
use std::ffi::OsStr;
use std::path::{Component, Path, PathBuf};

/// 已通过边界校验的工作区内路径。只能通过 [`WorkspaceRoot::resolve`] 获得。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SafePath {
    inner: PathBuf,
    /// 该路径是否已存在于磁盘（决定写入是「新建」还是「覆盖」，覆盖需先过 Ownership 检查）。
    exists: bool,
}

impl SafePath {
    /// 只读访问。故意不提供 `From<PathBuf>`，防止绕过校验直接构造。
    pub fn as_path(&self) -> &Path {
        &self.inner
    }
    /// 相对于 Workspace 根的展示路径（用于 Manifest / Journal，不落绝对路径）。
    pub fn relative(&self, root: &WorkspaceRoot) -> DomainResult<String> {
        let rel = self.inner.strip_prefix(&root.root).map_err(|_| {
            DomainError::new(
                ErrorCategory::Internal,
                "WORKSPACE_RELATIVE_FAILED",
                "已解析路径不在工作区根之下",
            )
            .with_path(self.inner.display().to_string())
        })?;
        Ok(rel.display().to_string())
    }
    pub fn exists(&self) -> bool {
        self.exists
    }
}

/// 已规范化的工作区根目录。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspaceRoot {
    root: PathBuf,
}

fn escape_err(rel: &Path, reason: &str) -> DomainError {
    DomainError::new(
        ErrorCategory::Authorization,
        "WORKSPACE_PATH_ESCAPE",
        format!("路径被拒绝（{reason}）"),
    )
    .with_path(rel.display().to_string())
}

impl WorkspaceRoot {
    /// 打开工作区根。**构造即 canonicalize**：根自身是符号链接时以真实目标为准，
    /// 目录不存在或非目录一律拒绝（对应 §12.3「无法访问未授权 Workspace」）。
    pub fn open(path: impl AsRef<Path>) -> DomainResult<Self> {
        let raw = path.as_ref();
        let canonical = raw.canonicalize().map_err(|e| {
            DomainError::new(
                ErrorCategory::NotFound,
                "WORKSPACE_UNAVAILABLE",
                format!("工作区不可访问：{e}"),
            )
            .with_path(raw.display().to_string())
        })?;
        if !canonical.is_dir() {
            return Err(DomainError::new(
                ErrorCategory::Validation,
                "WORKSPACE_NOT_A_DIR",
                "工作区根不是目录",
            )
            .with_path(canonical.display().to_string()));
        }
        Ok(Self { root: canonical })
    }

    pub fn as_path(&self) -> &Path {
        &self.root
    }

    /// 把调用方（可能来自 Manifest / Agent / CLI）提供的相对路径解析为 [`SafePath`]。
    ///
    /// 三层防护，任一失败即拒绝且**错误可定位**（携带原始输入）：
    /// 1. 词法层：拒绝绝对路径、拒绝任何 `..` 段、拒绝空路径；
    /// 2. 内核层：对最近的已存在祖先 `canonicalize`，解析符号链接后仍必须落在根内；
    /// 3. 归一化层：以解析后的真实路径为准返回，后续写入不再二次拼接原始字符串。
    pub fn resolve(&self, rel: impl AsRef<Path>) -> DomainResult<SafePath> {
        let rel = rel.as_ref();
        if rel.as_os_str().is_empty() {
            return Err(escape_err(rel, "空路径"));
        }
        if rel.is_absolute() {
            return Err(escape_err(rel, "只允许工作区相对路径"));
        }
        for comp in rel.components() {
            match comp {
                Component::ParentDir => return Err(escape_err(rel, "包含 .. 上跳")),
                // 根内普通段与目录分隔允许；`CurDir`（`./`）与 `RootDir` 之外一律拒绝。
                Component::Normal(_) | Component::CurDir => {}
                Component::RootDir | Component::Prefix(_) => {
                    return Err(escape_err(rel, "包含文件系统根/盘符前缀"));
                }
            }
        }

        let joined = self.root.join(rel);
        // 已存在的路径：canonicalize 会解析整条链上的符号链接。
        if let Ok(real) = joined.canonicalize() {
            return self.commit(real, true, rel);
        }
        // 不存在（新建产物）：逐级上溯到最近的已存在祖先做同样校验，再把剩余段拼回
        // （剩余段已由词法层保证不含 `..`，故拼接不会越界）。
        let mut ancestor = joined.as_path();
        let mut missing: Vec<&OsStr> = Vec::new();
        loop {
            let Some(parent) = ancestor.parent() else {
                return Err(escape_err(rel, "工作区根不存在"));
            };
            if let Some(name) = ancestor.file_name() {
                missing.push(name);
            }
            if let Ok(real_parent) = parent.canonicalize() {
                let mut real = real_parent;
                for name in missing.iter().rev() {
                    real.push(name);
                }
                return self.commit(real, false, rel);
            }
            ancestor = parent;
        }
    }

    fn commit(&self, real: PathBuf, exists: bool, rel: &Path) -> DomainResult<SafePath> {
        if !real.starts_with(&self.root) {
            // 覆盖「符号链接指向外部」与「规范化后越界」两种逃逸。
            return Err(escape_err(rel, "解析后越出工作区边界"));
        }
        Ok(SafePath {
            inner: real,
            exists,
        })
    }
}

// 设计结论：写入层只接受 [`SafePath`]，因而「先校验后写」在类型上不可跳过。
// 阶段 5/6 的正式实现应把同一守卫扩展到 File Scanner / Diff Analyzer（本 spike 未触碰）。
