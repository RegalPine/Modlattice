//! 类型化查询参数提取器（B11 剩余 §2：REST 契约收口）。
//!
//! ## 为什么要换掉 `axum::extract::Query`
//!
//! 默认 `Query<T>` 在解析失败时回 **400 纯文本**（`text/plain`），绕过 ARCH-014 §8
//! 规定的统一 `ErrorResponse` 体。于是同一个服务里出现两种错误形状：业务错误是
//! JSON（带稳定码），非法查询参数是裸文本——调用方必须靠 `Content-Type` 分支才能
//! 读到失败原因，非数值 `page` 这类最常见的手误拿不到 `error_code`。
//!
//! [`TypedQuery`] 包装 axum 的 `Query`（复用其解码与上限策略，不另写一份
//! query 解析器），只把拒绝路径改写成 `RestError::BadRequest` → 同一个
//! `ErrorResponse` 体 + `INVALID_ARGUMENT` 稳定码。
//!
//! ## 纪律
//!
//! 只改**响应形状**，不放宽校验：非法数字仍然被拒（见
//! [`crate::pagination`] 的 `deserialize_opt_u32`——空白读作未提供，其余一律报错），
//! 绝不静默回落默认值，因为「把 page=abc 当 page=1」会让调用方以为自己看到了第一页。

use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use serde::de::DeserializeOwned;

use crate::error_handler::RestError;

/// 查询参数提取器：解析失败回统一 `ErrorResponse` 契约体（400）。
pub struct TypedQuery<T>(pub T);

impl<T, S> FromRequestParts<S> for TypedQuery<T>
where
    T: DeserializeOwned,
    S: Send + Sync,
{
    type Rejection = RestError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        axum::extract::Query::<T>::from_request_parts(parts, state)
            .await
            .map(|axum::extract::Query(value)| Self(value))
            .map_err(RestError::from)
    }
}
