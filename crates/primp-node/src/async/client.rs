//! Per-request options and the async execution path.

use std::collections::HashMap;

use crate::error::{generic, invalid_arg};
use crate::response::Response;
use crate::response_shared::ResponseData;
use crate::traits::HeadersTraits;
use crate::utils::{
    build_multipart_form, resolve_body, resolve_url, timeout_duration, ResolvedBody,
};
use ::primp::header::HeaderValue;
use ::primp::{Method, RedirectOverride};
use napi::bindgen_prelude::{Buffer, Result};
use napi_derive::napi;

/// Per-request options. Every field is optional and overrides the client.
#[napi(object)]
#[derive(Default)]
pub struct RequestOptions {
    pub params: Option<HashMap<String, String>>,
    pub headers: Option<HashMap<String, String>>,
    pub cookies: Option<HashMap<String, String>>,
    /// Raw body bytes.
    pub content: Option<Buffer>,
    /// Form (object) or raw (scalar) body.
    pub data: Option<serde_json::Value>,
    /// JSON body.
    pub json: Option<serde_json::Value>,
    /// Multipart files: field name -> file path.
    pub files: Option<HashMap<String, String>>,
    /// `[username, password?]` basic auth override.
    pub auth: Option<Vec<String>>,
    pub auth_bearer: Option<String>,
    pub timeout: Option<f64>,
    pub read_timeout: Option<f64>,
    pub follow_redirects: Option<bool>,
}

/// Send one request through `client.inner`, applying `state` then `options`.
pub async fn execute(
    client: &crate::Client,
    method: &str,
    url: &str,
    options: Option<RequestOptions>,
) -> Result<Response> {
    let state = &client.state;
    let opts = options.unwrap_or_default();

    // ---- body selection ----
    let content = opts.content.map(|b| b.to_vec());
    let files = opts.files.map(|m| {
        let mut im = indexmap::IndexMap::new();
        for (k, v) in m {
            im.insert(k, v);
        }
        im
    });
    let body = resolve_body(content, opts.data, opts.json, files);

    // ---- merged settings (request wins over client) ----
    let timeout = opts.timeout.or(state.timeout);
    let read_timeout = opts.read_timeout.or(state.read_timeout);
    let follow_redirects = opts.follow_redirects.or(state.follow_redirects);

    let params = opts.params.or_else(|| state.params.clone());

    let mut headers_map = state.headers.clone().unwrap_or_default();
    if let Some(h) = opts.headers {
        for (k, v) in h {
            headers_map.insert(k, v);
        }
    }

    let cookies = opts.cookies.or_else(|| state.cookies.clone());
    let auth = opts.auth.or_else(|| state.auth.clone());
    let auth_bearer = opts.auth_bearer.or_else(|| state.auth_bearer.clone());

    let resolved_url = resolve_url(state.base_url.as_deref(), url);

    let method_parsed =
        Method::from_bytes(method.as_bytes()).map_err(|e| invalid_arg(e.to_string()))?;

    let mut rb = client.inner.request(method_parsed, &resolved_url);

    if let Some(follow) = follow_redirects {
        let policy = if follow {
            RedirectOverride::Follow(state.max_redirects as usize)
        } else {
            RedirectOverride::Disabled
        };
        rb = rb.redirect_override(policy);
    }

    if let Some(p) = params {
        if !p.is_empty() {
            rb = rb.query(&p);
        }
    }

    if let Some(c) = cookies {
        if !c.is_empty() {
            let cookie_str = c
                .iter()
                .map(|(k, v)| format!("{k}={v}"))
                .collect::<Vec<_>>()
                .join("; ");
            if let Ok(hv) = HeaderValue::from_str(&cookie_str) {
                rb = rb.header(::primp::header::COOKIE, hv.clone());
                rb = rb.one_shot_cookies(hv);
            }
        }
    }

    if !headers_map.is_empty() {
        rb = rb.headers(headers_map.to_headermap()?);
    }

    match body {
        ResolvedBody::None => {}
        ResolvedBody::Content(b) => {
            rb = rb.body(b);
        }
        ResolvedBody::Multipart { files, data } => {
            let form = build_multipart_form(files, data).await?;
            rb = rb.multipart(form);
        }
        ResolvedBody::Form(d) => {
            rb = rb.form(&d);
        }
        ResolvedBody::RawBody(s) => {
            rb = rb.body(s);
        }
        ResolvedBody::Json(j) => {
            rb = rb.json(&j);
        }
    }

    if let Some(a) = auth {
        if !a.is_empty() {
            let password = a.get(1).cloned();
            rb = rb.basic_auth(&a[0], password.as_deref());
        }
    } else if let Some(token) = auth_bearer {
        rb = rb.bearer_auth(token);
    }

    if let Some(seconds) = timeout {
        rb = rb.timeout(timeout_duration(seconds)?);
    }
    if let Some(seconds) = read_timeout {
        rb = rb.try_read_timeout(timeout_duration(seconds)?);
    }

    let resp = rb.send().await.map_err(generic)?;
    let data = ResponseData::from_primp(resp).await?;
    Ok(Response::from_data(data))
}
