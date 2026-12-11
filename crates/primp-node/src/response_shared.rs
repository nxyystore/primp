//! State and decoding shared by the response types.

use std::collections::HashMap;

use crate::error::generic;
use crate::traits::{extract_cookies, HeadersTraits};
use crate::utils::extract_encoding;
use napi::bindgen_prelude::Result;

/// The transport-independent payload backing `Response`.
pub struct ResponseData {
    pub status: u16,
    pub url: String,
    pub body: Vec<u8>,
    pub headers: HashMap<String, String>,
    pub cookies: HashMap<String, String>,
    pub encoding: String,
}

impl ResponseData {
    /// Drain a primp response into owned binding state.
    pub async fn from_primp(resp: ::primp::Response) -> Result<Self> {
        let status = resp.status().as_u16();
        let url = resp.url().to_string();
        let headers = resp.headers().to_record();
        let cookies = extract_cookies(resp.headers());
        let encoding = extract_encoding(resp.headers()).name().to_string();
        let body = resp.bytes().await.map_err(generic)?.to_vec();

        Ok(Self {
            status,
            url,
            body,
            headers,
            cookies,
            encoding,
        })
    }

    /// Decode the body using the response charset (UTF-8 fallback).
    pub fn text(&self) -> String {
        let enc = encoding_rs::Encoding::for_label(self.encoding.as_bytes())
            .unwrap_or(encoding_rs::UTF_8);
        let (cow, _, _) = enc.decode(&self.body);
        cow.into_owned()
    }

    /// Decode the body as UTF-8, replacing invalid sequences.
    pub fn text_lossy(&self) -> String {
        String::from_utf8_lossy(&self.body).into_owned()
    }

    /// Parse the body as JSON.
    pub fn json(&self) -> Result<serde_json::Value> {
        serde_json::from_slice(&self.body).map_err(generic)
    }
}
