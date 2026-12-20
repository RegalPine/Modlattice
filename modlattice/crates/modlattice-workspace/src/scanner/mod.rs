//! 文件扫描与哈希（MLT-ARCH-010 §7.3~§7.4）。

pub mod hash;
pub mod scan;

pub use hash::ContentHasher;
pub use scan::{FileScanner, ScanError, ScanResult, ScannedFile, SkipReason, SkippedEntry};
