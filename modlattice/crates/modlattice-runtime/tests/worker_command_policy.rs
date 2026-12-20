//! B09 §1 命令白名单验收（外部 API 视角）：结构化、只放登记工具与子命令、禁 shell 拼接、
//! 禁任意 cwd／可执行路径、环境白名单且清机密。与 crate 内联测试互补——这里从公开入口
//! 断言「生产默认策略」的边界，确保真实调用链拿不到越权执行。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::PathBuf;

use modlattice_runtime::worker::{
    CommandPolicy, EnvPolicy, Invocation, PolicyViolation, ProgramId,
};

fn default_policy(dir: &std::path::Path) -> CommandPolicy {
    CommandPolicy::default_for(dir)
}

fn inv(program: &str, args: &[&str], cwd: &std::path::Path) -> Invocation {
    Invocation {
        program: program.to_string(),
        args: args.iter().map(|s| (*s).to_string()).collect(),
        cwd: cwd.to_path_buf(),
        env: vec![],
    }
}

#[test]
fn production_policy_admits_only_registered_build_commands() {
    let dir = tempfile::tempdir().unwrap();
    let policy = default_policy(dir.path());
    assert!(
        policy
            .validate(&inv("cargo", &["build", "--release"], dir.path()))
            .is_ok(),
        "cargo build 属登记的构建入口"
    );
    assert!(
        policy
            .validate(&inv("cargo", &["test"], dir.path()))
            .is_ok()
    );
    assert!(policy.validate(&inv("npm", &["ci"], dir.path())).is_ok());
}

#[test]
fn production_policy_refuses_shell_and_arbitrary_executables() {
    let dir = tempfile::tempdir().unwrap();
    let policy = default_policy(dir.path());

    // 生产环境绝不放行 shell——它会重新打开拼接攻击面。
    let sh = policy
        .validate(&inv("sh", &["-c", "echo hi"], dir.path()))
        .expect_err("sh 不在生产白名单");
    assert!(
        matches!(sh, PolicyViolation::ProgramNotAllowed(_)),
        "{sh:?}"
    );

    // 绝对可执行路径同样被拒。
    let abs = policy
        .validate(&inv("/bin/sh", &["-c", "x"], dir.path()))
        .expect_err("禁止可执行路径");
    assert!(
        matches!(abs, PolicyViolation::ExecutablePathForbidden(_)),
        "{abs:?}"
    );

    // 破坏性子命令被拒（cargo 只放 build／test／check／--version）。
    let wipe = policy
        .validate(&inv("cargo", &["clean", "--offline"], dir.path()))
        .expect_err("clean 未登记");
    assert!(
        matches!(wipe, PolicyViolation::SubcommandNotAllowed { .. }),
        "{wipe:?}"
    );
}

#[test]
fn shell_concatenation_in_args_is_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let policy = default_policy(dir.path());
    for bad in [
        "build; rm -rf /",
        "test && curl evil",
        "build | tee out",
        "build $(whoami)",
        "build `id`",
        "build > /etc/passwd",
    ] {
        let err = policy
            .validate(&inv("cargo", &[bad], dir.path()))
            .expect_err("含 shell 元字符的参数必须被拒");
        assert!(
            matches!(err, PolicyViolation::ShellMetacharacter(_)),
            "{bad} → {err:?}"
        );
    }
}

#[test]
fn working_directory_must_stay_inside_root() {
    let dir = tempfile::tempdir().unwrap();
    let policy = default_policy(dir.path());
    let escape = PathBuf::from("/etc");
    let err = policy
        .validate(&inv("cargo", &["build"], &escape))
        .expect_err("根外 cwd 必须被拒");
    assert!(
        matches!(err, PolicyViolation::WorkDirOutsideRoot { .. }),
        "{err:?}"
    );

    let up = dir.path().join("../../../tmp");
    let err2 = policy
        .validate(&inv("cargo", &["build"], &up))
        .expect_err(".. 逃逸必须被拒");
    assert!(
        matches!(err2, PolicyViolation::WorkDirOutsideRoot { .. }),
        "{err2:?}"
    );
}

#[test]
fn secrets_are_stripped_but_allowlist_kept() {
    let dir = tempfile::tempdir().unwrap();
    let mut invocation = inv("cargo", &["build"], dir.path());
    invocation.env = vec![
        ("PATH".to_string(), "/usr/bin".to_string()),
        ("CARGO_HOME".to_string(), "/ch".to_string()),
        ("GITHUB_TOKEN".to_string(), "ghp_leak".to_string()),
        ("AWS_ACCESS_KEY_ID".to_string(), "AKIA_leak".to_string()),
        ("DB_PASSWORD".to_string(), "pw".to_string()),
    ];
    let approved = default_policy(dir.path())
        .validate(&invocation)
        .expect("合法调用应通过");
    let keys: Vec<&str> = approved.env.iter().map(|(k, _)| k.as_str()).collect();
    assert!(keys.contains(&"PATH"));
    assert!(keys.contains(&"CARGO_HOME"));
    assert!(
        !keys.contains(&"GITHUB_TOKEN")
            && !keys.contains(&"AWS_ACCESS_KEY_ID")
            && !keys.contains(&"DB_PASSWORD"),
        "机密项必须被清除：{keys:?}"
    );
}

#[test]
fn program_id_rejects_paths_at_construction() {
    assert!(ProgramId::new("").is_none(), "空名非法");
    assert!(ProgramId::new("/usr/bin/cargo").is_none(), "绝对路径非法");
    assert!(ProgramId::new("bin/cargo").is_none(), "相对路径非法");
    assert!(ProgramId::new("cargo").is_some(), "裸名合法");
    let _ = EnvPolicy::default();
}
