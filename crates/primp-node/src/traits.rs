//! Conversions between JS-friendly maps and `http` header structures.
//!
//! Mirrors `primp-python/src/traits.rs`, but for JS `Record<string, string>`
//! maps instead of Python dicts.

use std::collections::HashMap;

use crate::error::invalid_arg;
use ::primp::header::{HeaderMap, HeaderName, HeaderValue};
use napi::bindgen_prelude::Result;

pub trait HeadersTraits {
    fn to_headermap(&self) -> Result<HeaderMap>;
    fn to_record(&self) -> HashMap<String, String>;
}

impl HeadersTraits for HashMap<String, String> {
    fn to_headermap(&self) -> Result<HeaderMap> {
        let mut hm = HeaderMap::new();
        for (k, v) in self {
            let name = k.parse::<HeaderName>().map_err(invalid_arg)?;
            let value = v.parse::<HeaderValue>().map_err(invalid_arg)?;
            hm.insert(name, value);
        }
        Ok(hm)
    }

    fn to_record(&self) -> HashMap<String, String> {
        self.clone()
    }
}

impl HeadersTraits for HeaderMap {
    fn to_headermap(&self) -> Result<HeaderMap> {
        Ok(self.clone())
    }

    /// Collapse duplicate header values into a single comma-joined string.
    fn to_record(&self) -> HashMap<String, String> {
        let mut out = HashMap::new();
        for (name, value) in self.iter() {
            let key = name.as_str().to_string();
            let val = value.to_str().unwrap_or("").to_string();
            out.entry(key)
                .and_modify(|existing: &mut String| {
                    existing.push_str(", ");
                    existing.push_str(&val);
                })
                .or_insert(val);
        }
        out
    }
}

/// Pull `Set-Cookie` pairs off a response header map.
///
/// Only the first `name=value` pair per header is taken; attributes
/// (`Path`, `HttpOnly`, ...) are ignored, matching `primp-python`.
pub fn extract_cookies(headers: &HeaderMap) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for cookie_header in headers.get_all(::primp::header::SET_COOKIE).iter() {
        if let Ok(s) = cookie_header.to_str() {
            if let Some((name, rest)) = s.split_once('=') {
                let value = rest.split(';').next().unwrap_or("").trim();
                map.insert(name.trim().to_string(), value.to_string());
            }
        }
    }
    map
}
