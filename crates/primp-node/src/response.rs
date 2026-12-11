//! The `Response` class exposed to JS.

use std::collections::HashMap;

use crate::response_shared::ResponseData;
use napi::bindgen_prelude::{Buffer, Result};
use napi_derive::napi;

#[napi]
pub struct Response {
    pub(crate) data: ResponseData,
}

impl Response {
    pub fn from_data(data: ResponseData) -> Self {
        Self { data }
    }
}

#[napi]
impl Response {
    #[napi(getter)]
    pub fn status(&self) -> u16 {
        self.data.status
    }

    #[napi(getter)]
    pub fn url(&self) -> String {
        self.data.url.clone()
    }

    #[napi(getter)]
    pub fn body(&self) -> Buffer {
        Buffer::from(self.data.body.clone())
    }

    #[napi(getter)]
    pub fn headers(&self) -> HashMap<String, String> {
        self.data.headers.clone()
    }

    #[napi(getter)]
    pub fn cookies(&self) -> HashMap<String, String> {
        self.data.cookies.clone()
    }

    #[napi(getter)]
    pub fn encoding(&self) -> String {
        self.data.encoding.clone()
    }

    /// Body decoded with the response charset.
    #[napi]
    pub fn text(&self) -> String {
        self.data.text()
    }

    /// Body decoded as UTF-8, lossily.
    #[napi]
    pub fn text_lossy(&self) -> String {
        self.data.text_lossy()
    }

    /// Body parsed as JSON.
    #[napi]
    pub fn json(&self) -> Result<serde_json::Value> {
        self.data.json()
    }
}
