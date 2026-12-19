//! 模型解析（MLT-IMPL-05 §7.1/§7.2）。
//!
//! | 文件 | §N | 职责 |
//! |---|---|---|
//! | `model_parser` | §7.1 | 五阶段解析流水与产物（解析成功 ≠ 验证通过） |

mod model_parser;

pub use model_parser::{
    ModelParser, ParseBinding, ParseStage, ParsedModel, StageOutcome, StageRecord,
};
