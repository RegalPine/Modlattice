//! 根命令定义（ARCH-014 §5.2 / MLT-14-03 §4 命令结构）。
//!
//! 命令分组体现领域能力，不机械复制内部模块目录（ARCH-014 §5.2）。

use clap::{Parser, Subcommand, ValueEnum};

/// Modlattice：AI-Native 模型驱动软件工程平台（MLT-10-01 §2）。
///
/// 统一根命令 `modlattice`，命令分组体现领域能力。
#[derive(Parser, Debug)]
#[command(name = "modlattice", version, about, long_about = None)]
pub struct Cli {
    /// 输出格式。
    #[arg(long, short = 'o', default_value = "human", global = true)]
    pub output: OutputArg,

    /// 静默模式（减少输出，仅输出结构化结果）。
    #[arg(long, short = 'q', global = true)]
    pub quiet: bool,

    /// 宿主 REST 服务基址（B08 §6：CLI 作为真实 HTTP 客户端调用平台服务）。
    ///
    /// 未提供（也未设 `MODLATTICE_URL`）时，业务命令因无可达宿主按错误模型
    /// 返回 `RESOURCE_UNAVAILABLE`（退出码 10），绝不伪造成功。
    #[arg(long, env = "MODLATTICE_URL", global = true)]
    pub base_url: Option<String>,

    /// 子命令。
    #[command(subcommand)]
    pub command: Commands,
}

/// 输出格式参数（ARCH-014 §5.4）。
#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum OutputArg {
    /// 人类可读格式。
    Human,
    /// JSON 结构化输出。
    Json,
    /// Markdown 格式。
    Markdown,
}

/// 子命令分组（MLT-14-03 §4 的 18 个命令组，P0 首批实现标注 *）。
#[derive(Subcommand, Debug)]
pub enum Commands {
    /// 显示版本信息 *。
    Version,
    /// 环境检查与诊断 *。
    Doctor,
    /// 初始化工作目录 *。
    Init(InitArgs),
    /// 配置管理 *。
    Config(ConfigArgs),

    /// 模型操作。
    Model(ModelArgs),
    /// Schema 操作。
    Schema(SchemaArgs),
    /// Prototype 操作。
    Prototype(PrototypeArgs),
    /// 工程生成。
    Generate(GenerateArgs),
    /// 项目操作。
    Project(ProjectArgs),
    /// 执行记录查询。
    Execution(ExecutionArgs),
    /// 工程验证。
    Verify(VerifyArgs),
}

/// `modlattice init`：初始化工作目录。
#[derive(Parser, Debug)]
pub struct InitArgs {
    /// 目标目录（默认当前目录）。
    #[arg(default_value = ".")]
    pub directory: String,
}

/// `modlattice config`：配置管理。
#[derive(Parser, Debug)]
pub struct ConfigArgs {
    /// 配置子命令。
    #[command(subcommand)]
    pub action: ConfigAction,
}

/// 配置操作。
#[derive(Subcommand, Debug)]
pub enum ConfigAction {
    /// 显示当前配置。
    Show,
    /// 设置配置项。
    Set {
        /// 配置键。
        key: String,
        /// 配置值。
        value: String,
    },
    /// 获取配置项。
    Get {
        /// 配置键。
        key: String,
    },
}

/// `modlattice model`：模型操作。
#[derive(Parser, Debug)]
pub struct ModelArgs {
    /// 模型子命令。
    #[command(subcommand)]
    pub action: ModelAction,
}

/// 模型操作子命令。
#[derive(Subcommand, Debug)]
pub enum ModelAction {
    /// 检查模型详情。
    Inspect {
        /// 模型 ID。
        model_id: String,
    },
    /// 验证模型。
    Validate {
        /// 模型 ID。
        model_id: String,
    },
    /// 比较两个模型。
    Compare {
        /// 左侧模型 ID。
        left: String,
        /// 右侧模型 ID。
        right: String,
    },
    /// 创建 Baseline。
    Baseline {
        /// 模型 ID。
        model_id: String,
        /// Baseline 名称。
        #[arg(long)]
        name: Option<String>,
    },
}

/// `modlattice schema`：Schema 操作。
#[derive(Parser, Debug)]
pub struct SchemaArgs {
    /// Schema 子命令。
    #[command(subcommand)]
    pub action: SchemaAction,
}

/// Schema 操作子命令。
#[derive(Subcommand, Debug)]
pub enum SchemaAction {
    /// 列出可用 Schema。
    List,
    /// 检查 Schema 详情。
    Inspect {
        /// Schema ID。
        schema_id: String,
    },
    /// 验证模型是否符合 Schema。
    Validate {
        /// 模型 ID。
        model_id: String,
        /// Schema ID。
        #[arg(long)]
        schema_id: String,
    },
}

/// `modlattice prototype`：Prototype 操作。
#[derive(Parser, Debug)]
pub struct PrototypeArgs {
    /// Prototype 子命令。
    #[command(subcommand)]
    pub action: PrototypeAction,
}

/// Prototype 操作子命令。
#[derive(Subcommand, Debug)]
pub enum PrototypeAction {
    /// 列出可用 Prototype。
    List,
    /// 检查 Prototype 详情。
    Inspect {
        /// Prototype ID。
        prototype_id: String,
    },
    /// 验证 Prototype。
    Validate {
        /// Prototype ID。
        prototype_id: String,
    },
}

/// `modlattice generate`：工程生成。
#[derive(Parser, Debug)]
pub struct GenerateArgs {
    /// 生成子命令。
    #[command(subcommand)]
    pub action: GenerateAction,
}

/// 工程生成子命令。
#[derive(Subcommand, Debug)]
pub enum GenerateAction {
    /// 生成计划（Dry Run）。
    Plan {
        /// 项目 ID。
        #[arg(long)]
        project_id: String,
    },
    /// 执行生成。
    Run {
        /// 项目 ID。
        #[arg(long)]
        project_id: String,
    },
    /// 差异比较。
    Diff {
        /// 项目 ID。
        #[arg(long)]
        project_id: String,
    },
}

/// `modlattice project`：项目操作。
#[derive(Parser, Debug)]
pub struct ProjectArgs {
    /// 项目子命令。
    #[command(subcommand)]
    pub action: ProjectAction,
}

/// 项目操作子命令。
#[derive(Subcommand, Debug)]
pub enum ProjectAction {
    /// 检查项目详情。
    Inspect {
        /// 项目 ID。
        project_id: String,
    },
    /// 同步项目。
    Sync {
        /// 项目 ID。
        project_id: String,
    },
}

/// `modlattice execution`：执行记录查询。
#[derive(Parser, Debug)]
pub struct ExecutionArgs {
    /// 执行子命令。
    #[command(subcommand)]
    pub action: ExecutionAction,
}

/// 执行记录子命令。
#[derive(Subcommand, Debug)]
pub enum ExecutionAction {
    /// 列出执行记录。
    List,
    /// 提交能力执行（B08 §6：经共享可信入口异步受理，返回 202 回执）。
    Run {
        /// 能力 ID。
        #[arg(long)]
        capability: String,
        /// 能力版本（非法版本不得成功退出，B08 §6）。
        #[arg(long, default_value = "1.0.0")]
        version: String,
        /// JSON 输入载荷（内联字符串，默认 `{}`）。
        #[arg(long, default_value = "{}")]
        input: String,
        /// 幂等键（可选，缺失时由服务端生成）。
        #[arg(long)]
        idempotency_key: Option<String>,
    },
    /// 检查执行详情。
    Inspect {
        /// 执行 ID。
        execution_id: String,
    },
    /// 查看执行日志。
    Logs {
        /// 执行 ID。
        execution_id: String,
    },
    /// 取消执行。
    Cancel {
        /// 执行 ID。
        execution_id: String,
    },
}

/// `modlattice verify`：工程验证。
#[derive(Parser, Debug)]
pub struct VerifyArgs {
    /// 验证子命令。
    #[command(subcommand)]
    pub action: VerifyAction,
}

/// 工程验证子命令。
#[derive(Subcommand, Debug)]
pub enum VerifyAction {
    /// 执行验证。
    Run {
        /// 项目 ID。
        #[arg(long)]
        project_id: String,
    },
    /// 查看验证报告。
    Report {
        /// 项目 ID。
        #[arg(long)]
        project_id: String,
    },
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use clap::CommandFactory;

    #[test]
    fn cli_parses_version_command() {
        let cli = Cli::parse_from(["modlattice", "version"]);
        assert!(matches!(cli.command, Commands::Version));
    }

    #[test]
    fn cli_parses_model_inspect() {
        let cli = Cli::parse_from(["modlattice", "model", "inspect", "model-001"]);
        match cli.command {
            Commands::Model(args) => match args.action {
                ModelAction::Inspect { ref model_id } => assert_eq!(model_id, "model-001"),
                _ => panic!("expected Inspect"),
            },
            _ => panic!("expected Model"),
        }
    }

    #[test]
    fn cli_parses_output_format() {
        let cli = Cli::parse_from(["modlattice", "--output", "json", "version"]);
        assert!(matches!(cli.output, OutputArg::Json));
    }

    #[test]
    fn cli_help_does_not_panic() {
        // CommandFactory::debug_assert 验证命令结构完整性。
        Cli::command().debug_assert();
    }

    #[test]
    fn all_command_groups_are_present() {
        let cmd = Cli::command();
        let subcommand_names: Vec<&str> = cmd.get_subcommands().map(|c| c.get_name()).collect();
        // P0 命令组必须存在。
        for expected in [
            "version",
            "doctor",
            "init",
            "config",
            "model",
            "schema",
            "prototype",
            "generate",
            "project",
            "execution",
            "verify",
        ] {
            assert!(
                subcommand_names.contains(&expected),
                "缺少命令组: {expected}"
            );
        }
    }
}
