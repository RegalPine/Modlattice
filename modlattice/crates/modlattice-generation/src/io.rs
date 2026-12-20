//! 根目录约束的文件 API（B06 第 7 条／MLT-ARCH-010 §5.3）。
//!
//! ## 为什么不是 `std::fs` + 路径字符串检查
//!
//! ARCH-010 §5.3 要求「禁止未经授权访问根目录之外的文件」「对符号链接进行安全检查」
//! 「拒绝路径穿越」。用 `std::fs` 实现这三条只能靠**词法**判断：先把 `..` 与绝对路径
//! 挑出来，再 `canonicalize` 比对前缀。问题在于 `std::fs::write`／`File::open` 会
//! **跟随符号链接**，而符号链接是打开那一刻才解析的——检查的是父目录，写的是链接目标，
//! 于是根目录内一个指向根外的链接就能绕过全部前缀比较（`tests` 里 `dangling_symlink_*`
//! 就是这一类现场）。
//!
//! `cap-std` 的 [`Dir`] 是 capability：所有路径都必须相对于**已打开的目录句柄**解析，
//! 绝对路径与 `..` 在类型层面就没有入口，跨目录的符号链接也不会被跟到句柄之外。因此本
//! 模块是 generation 里**唯一**允许直接触碰文件系统的地方（`writer` 只持有 [`RootedFs`]）。
//!
//! ## 残余风险（不声称已消除）
//!
//! Linux 上 cap-std 走 `openat2(RESOLVE_BENEATH | RESOLVE_NO_SYMLINKS)`，逃逸由内核拒绝；
//! macOS 没有 `openat2`，cap-std 退化为「逐级重开 + 校验 inode」的乐观方案，理论上仍留有
//! 检查与使用之间的竞态窗口。本仓**不声称获得文件系统原子 CAS**（B06 第 9 条同律），
//! 工程级恢复由 Workspace Journal 承接（`modlattice-workspace::journal`）。

use std::io::{self, Read, Write};
use std::path::{Component, Path, PathBuf};

use cap_std::fs::Dir;
use modlattice_kernel::{DomainResult, EntityId};

use crate::error::GenerationFailure;

/// 目标当前形态。`Symlink` 与 `Other` 一律拒绝写入——把「不存在」与「存在但不可写」
/// 混成一格就会让悬空链接被当成新文件覆盖（B01 已定口径）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TargetKind {
    /// 不存在。
    Missing,
    /// 普通文件。
    File,
    /// 目录。
    Directory,
    /// 符号链接。
    Symlink,
    /// 其它（FIFO／socket／设备）。
    Other,
}

/// 已打开的根目录句柄；`Clone` 语义上不共享状态，但同一根路径应由上层用互斥串行化
/// （见 `modlattice-workspace::workspace::runtime`，B06 第 9 条）。
#[derive(Debug)]
pub struct RootedFs {
    dir: Dir,
    root: PathBuf,
}

impl RootedFs {
    /// 打开根目录。根必须存在且是目录——「先建根再写」会让拼错的根路径悄悄长出一个空目录树。
    pub fn open(root: &Path) -> DomainResult<Self> {
        let dir = Dir::open_ambient_dir(root, cap_std::ambient_authority()).map_err(|error| {
            GenerationFailure::WriteConflict.error("RootedFs", format!("打开根目录失败：{error}"))
        })?;
        Ok(Self {
            dir,
            root: root.to_path_buf(),
        })
    }

    /// 根路径（仅用于消息与日志；所有 IO 都不用它拼路径）。
    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// 词法闸门：拒绝绝对路径、`..`、以及带 NUL 的分量。
    ///
    /// cap-std 自己也会拒绝越界，但那时报的是 `io::ErrorKind::InvalidInput`，
    /// 归因不到「哪个产物、哪一段路径」，因此这一层保留显式检查（错误面向调用方）。
    fn guard(relative: &Path) -> DomainResult<()> {
        if relative.as_os_str().is_empty() {
            return Err(GenerationFailure::UnsafePath.error("RootedFs", "空相对路径"));
        }
        if relative.is_absolute() {
            return Err(GenerationFailure::UnsafePath.error(
                "RootedFs",
                format!("目标必须相对 Workspace 根：{}", relative.display()),
            ));
        }
        for component in relative.components() {
            match component {
                Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                    return Err(GenerationFailure::UnsafePath.error(
                        "RootedFs",
                        format!("路径含越界分量：{}", relative.display()),
                    ));
                }
                Component::Normal(_) | Component::CurDir => {}
            }
        }
        Ok(())
    }

    /// 目标形态。悬空符号链接返回 `Symlink`（不是 `Missing`）。
    pub fn kind(&self, relative: &Path) -> io::Result<TargetKind> {
        Self::guard_io(relative)?;
        match self.dir.symlink_metadata(relative) {
            Ok(meta) => {
                let kind = meta.file_type();
                Ok(if kind.is_symlink() {
                    TargetKind::Symlink
                } else if kind.is_dir() {
                    TargetKind::Directory
                } else if kind.is_file() {
                    TargetKind::File
                } else {
                    TargetKind::Other
                })
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(TargetKind::Missing),
            Err(error) => Err(error),
        }
    }

    fn guard_io(relative: &Path) -> io::Result<()> {
        Self::guard(relative).map_err(|error| io::Error::new(io::ErrorKind::InvalidInput, error))
    }

    /// 读取字节；不存在返回 `None`（缺文件是合法输入，不是错误）。
    ///
    /// 走 `open + read_to_end` 而不是 `Dir::read`，为的是能显式拒绝非普通文件：
    /// `Dir::read` 会把 FIFO 一直读到阻塞。
    pub fn read(&self, relative: &Path) -> io::Result<Option<Vec<u8>>> {
        Self::guard_io(relative)?;
        match self.dir.symlink_metadata(relative) {
            Ok(meta) if meta.file_type().is_file() => {}
            Ok(_) => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "目标不是普通文件",
                ));
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error),
        }
        let mut file = self.dir.open(relative)?;
        let mut buffer = Vec::new();
        file.read_to_end(&mut buffer)?;
        Ok(Some(buffer))
    }

    /// 逐级创建目录（根内）。
    pub fn create_dir_all(&self, relative: &Path) -> io::Result<()> {
        Self::guard_io(relative)?;
        self.dir.create_dir_all(relative)
    }

    /// `create_new` 语义写入：目标已存在即失败，绝不截断他人文件。
    ///
    /// 落盘后 `flush + sync_all`，返回前不做 rename——临时文件的发布由
    /// [`RootedFs::rename`] 负责（同句柄即同文件系统）。
    pub fn create_new(&self, relative: &Path, bytes: &[u8]) -> io::Result<()> {
        Self::guard_io(relative)?;
        let mut options = cap_std::fs::OpenOptions::new();
        options.write(true).create_new(true);
        let mut file = self.dir.open_with(relative, &options)?;
        file.write_all(bytes)?;
        file.flush()?;
        file.sync_all()
    }

    /// 覆盖写入（仅供已经过授权与写前复检的路径使用）。
    pub fn write_over(&self, relative: &Path, bytes: &[u8]) -> io::Result<()> {
        Self::guard_io(relative)?;
        let mut file = self.dir.create(relative)?;
        file.write_all(bytes)?;
        file.flush()?;
        file.sync_all()
    }

    /// 追加写入（B06 第 10 条 JSONL 主记录）：目标不存在则创建，存在则续写到末尾。
    ///
    /// 与 [`RootedFs::write_over`] 不同，本方法**不截断**已有内容——journal 是追加式事实
    /// 序列，一次生成操作只追加自己的行。`create(true) + append(true)` 由内核保证
    /// 并发追加各自成行（POSIX O_APPEND 语义），落盘同样 `flush + sync_all`。
    pub fn append(&self, relative: &Path, bytes: &[u8]) -> io::Result<()> {
        Self::guard_io(relative)?;
        let mut options = cap_std::fs::OpenOptions::new();
        options.append(true).create(true);
        let mut file = self.dir.open_with(relative, &options)?;
        file.write_all(bytes)?;
        file.flush()?;
        file.sync_all()
    }

    /// 同句柄 rename：源与目标必然在同一文件系统内。
    pub fn rename(&self, from: &Path, to: &Path) -> io::Result<()> {
        Self::guard_io(from)?;
        Self::guard_io(to)?;
        self.dir.rename(from, &self.dir, to)
    }

    /// 删除（用于临时文件清理；发布后的目标不删）。
    pub fn remove_file(&self, relative: &Path) -> io::Result<()> {
        Self::guard_io(relative)?;
        self.dir.remove_file(relative)
    }

    /// 生成同目录、唯一且可判别的伴生临时路径。
    ///
    /// 固定后缀（如 `.tmp`）会让并发的两次生成互相覆盖，也会踩到别人留下的同名文件；
    /// 因此名字里带 `EntityId`（v7，单调且唯一）。同时**保留原扩展名**：
    /// `src/main.rs` 的临时文件是 `.main.rs.<tag>-<id>.tmp`，不是把 `rs` 换成 `tmp`
    /// ——后者会让备份文件丢掉语言标识，也让人误判它是可删的构建产物。
    pub fn sibling_temp(relative: &Path, tag: &str) -> DomainResult<PathBuf> {
        Self::guard(relative)?;
        let name = relative
            .file_name()
            .ok_or_else(|| {
                GenerationFailure::UnsafePath.error(
                    "RootedFs",
                    format!("目标没有文件名片段：{}", relative.display()),
                )
            })?
            .to_string_lossy()
            .to_string();
        let mut out = PathBuf::new();
        if let Some(parent) = relative.parent().filter(|p| !p.as_os_str().is_empty()) {
            out.push(parent);
        }
        out.push(format!(".{name}.{tag}-{}.tmp", EntityId::now_v7()));
        Ok(out)
    }

    /// 同步根目录项，确保 rename 后的目录内容落盘。
    ///
    /// cap-std 的 [`Dir`] 不暴露 `sync_all`，因此以只读方式重新打开根路径再 fsync；
    /// 这只触碰**已授权的根目录本身**，不会跨根解析路径。
    pub fn sync_root(&self) -> io::Result<()> {
        std::fs::File::open(&self.root)?.sync_all()
    }
}

/// 根目录约束文件操作的接缝（B06 第 7/8 条）。
///
/// [`RootedFs`] 是生产实现；测试可用包装器注入**真实粒度**的故障（备份写失败、
/// rename 失败、写前回读被外部改动），而不必依赖固定 `.tmp` 后缀之类的脆弱约定。
/// 接缝之所以是 `pub`：仓外集成测试（`tests/writer_faults.rs`）也要注入故障，
/// 私有的 `WriteOperations` 做不到这一点（B01 复核已列为缺陷）。
pub trait RootedOps {
    /// 目标形态。
    fn kind(&self, relative: &Path) -> io::Result<TargetKind>;
    /// 读取字节；不存在返回 `None`。
    fn read(&self, relative: &Path) -> io::Result<Option<Vec<u8>>>;
    /// 逐级建目录。
    fn create_dir_all(&self, relative: &Path) -> io::Result<()>;
    /// `create_new` 独占写入。
    fn create_new(&self, relative: &Path, bytes: &[u8]) -> io::Result<()>;
    /// 已授权路径的覆盖写入。
    fn write_over(&self, relative: &Path, bytes: &[u8]) -> io::Result<()>;
    /// 同句柄 rename。
    fn rename(&self, from: &Path, to: &Path) -> io::Result<()>;
    /// 删除。
    fn remove_file(&self, relative: &Path) -> io::Result<()>;
    /// 同步根目录项。
    fn sync_root(&self) -> io::Result<()>;
}

impl RootedOps for RootedFs {
    fn kind(&self, relative: &Path) -> io::Result<TargetKind> {
        RootedFs::kind(self, relative)
    }
    fn read(&self, relative: &Path) -> io::Result<Option<Vec<u8>>> {
        RootedFs::read(self, relative)
    }
    fn create_dir_all(&self, relative: &Path) -> io::Result<()> {
        RootedFs::create_dir_all(self, relative)
    }
    fn create_new(&self, relative: &Path, bytes: &[u8]) -> io::Result<()> {
        RootedFs::create_new(self, relative, bytes)
    }
    fn write_over(&self, relative: &Path, bytes: &[u8]) -> io::Result<()> {
        RootedFs::write_over(self, relative, bytes)
    }
    fn rename(&self, from: &Path, to: &Path) -> io::Result<()> {
        RootedFs::rename(self, from, to)
    }
    fn remove_file(&self, relative: &Path) -> io::Result<()> {
        RootedFs::remove_file(self, relative)
    }
    fn sync_root(&self) -> io::Result<()> {
        RootedFs::sync_root(self)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use std::fs;

    #[test]
    fn absolute_and_trailing_dotdot_targets_are_rejected_before_any_io() {
        let dir = tempfile::tempdir().unwrap();
        let fs = RootedFs::open(dir.path()).unwrap();
        for bad in ["/etc/passwd", "../outside.txt", "a/../../b.txt"] {
            let error = fs.kind(Path::new(bad)).unwrap_err();
            assert_eq!(error.kind(), io::ErrorKind::InvalidInput, "{bad}");
        }
    }

    #[test]
    fn symlinks_inside_the_root_are_reported_not_followed() {
        let dir = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        let outside_file = outside.path().join("victim.txt");
        fs::write(&outside_file, b"do not touch").unwrap();
        std::os::unix::fs::symlink(&outside_file, dir.path().join("link.txt")).unwrap();

        let fs = RootedFs::open(dir.path()).unwrap();
        assert_eq!(
            fs.kind(Path::new("link.txt")).unwrap(),
            TargetKind::Symlink,
            "根内符号链接必须可见为链接，而不是被跟成普通文件"
        );
        assert_eq!(
            fs.read(Path::new("link.txt")).unwrap_err().kind(),
            io::ErrorKind::InvalidInput
        );
        // 根外文件未被触碰
        assert_eq!(fs::read(&outside_file).unwrap(), b"do not touch");
    }

    #[test]
    fn reads_and_writes_stay_inside_the_root() {
        let dir = tempfile::tempdir().unwrap();
        let fs = RootedFs::open(dir.path()).unwrap();
        fs.create_dir_all(Path::new("src/generated")).unwrap();
        let target = Path::new("src/generated/main.rs");
        fs.create_new(target, b"fn main() {}").unwrap();
        assert_eq!(fs.read(target).unwrap().unwrap(), b"fn main() {}");
        // create_new 不截断已存在的目标
        assert!(fs.create_new(target, b"second").is_err());
        assert_eq!(fs.read(target).unwrap().unwrap(), b"fn main() {}");
        assert_eq!(
            fs.kind(Path::new("src/missing.rs")).unwrap(),
            TargetKind::Missing
        );
        assert_eq!(fs.read(Path::new("src/missing.rs")).unwrap(), None);
    }

    #[test]
    fn publish_by_rename_and_keep_extension_in_temp_names() {
        let dir = tempfile::tempdir().unwrap();
        let fs = RootedFs::open(dir.path()).unwrap();
        let target = Path::new("assets/app.config.json");
        let temp = RootedFs::sibling_temp(target, "tmp").unwrap();
        assert_eq!(temp.parent(), Some(Path::new("assets")));
        fs.create_dir_all(Path::new("assets")).unwrap();
        fs.create_new(&temp, b"{}").unwrap();
        fs.rename(&temp, target).unwrap();
        assert_eq!(fs.read(target).unwrap().unwrap(), b"{}");
        assert_eq!(fs.kind(&temp).unwrap(), TargetKind::Missing);
        // 临时名保留原扩展名，且两次生成不撞名
        let name = temp.file_name().unwrap().to_string_lossy().to_string();
        assert!(name.contains("app.config.json"), "{name}");
        assert_ne!(
            RootedFs::sibling_temp(target, "tmp").unwrap(),
            RootedFs::sibling_temp(target, "tmp").unwrap()
        );
    }

    #[test]
    fn missing_root_is_an_error_not_a_silent_creation() {
        let dir = tempfile::tempdir().unwrap();
        let absent = dir.path().join("nope");
        assert!(RootedFs::open(&absent).is_err());
        assert!(!absent.exists(), "打不开根目录时不得顺手创建空目录树");
    }
}
