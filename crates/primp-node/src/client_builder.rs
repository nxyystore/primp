//! Construction of the underlying primp client and the client-scoped state
//! kept on the binding side.

use std::collections::HashMap;
use std::sync::Arc;

use crate::error::{generic, invalid_arg};
use crate::impersonate::{parse_impersonate, parse_impersonate_os};
use crate::traits::HeadersTraits;
use crate::utils::{load_ca_certs, timeout_duration};
use ::primp::redirect::Policy;
use ::primp::Client as PrimpClient;
use napi::bindgen_prelude::Result;
use napi_derive::napi;

/// Options accepted by `new Client(options)` and the module-level helpers.
#[napi(object)]
#[derive(Clone, Default)]
pub struct ClientOptions {
    /// `[username, password?]` for HTTP basic auth.
    pub auth: Option<Vec<String>>,
    /// Bearer token.
    pub auth_bearer: Option<String>,
    /// Query params merged into every request.
    pub params: Option<HashMap<String, String>>,
    /// Default headers (ignored when impersonation supplies its own).
    pub headers: Option<HashMap<String, String>>,
    /// Client-level cookies sent on every request.
    pub cookies: Option<HashMap<String, String>>,
    pub proxy: Option<String>,
    pub timeout: Option<f64>,
    pub connect_timeout: Option<f64>,
    pub read_timeout: Option<f64>,
    pub dns_timeout: Option<f64>,
    pub impersonate: Option<String>,
    pub impersonate_os: Option<String>,
    pub follow_redirects: Option<bool>,
    pub max_redirects: Option<u32>,
    pub verify: Option<bool>,
    pub ca_cert_file: Option<String>,
    pub https_only: Option<bool>,
    pub http2_only: Option<bool>,
    pub base_url: Option<String>,
}

/// Client-scoped settings applied per request (without rebuilding the client).
pub struct ClientState {
    pub base_url: Option<String>,
    pub params: Option<HashMap<String, String>>,
    pub headers: Option<HashMap<String, String>>,
    pub cookies: Option<HashMap<String, String>>,
    pub auth: Option<Vec<String>>,
    pub auth_bearer: Option<String>,
    pub timeout: Option<f64>,
    pub read_timeout: Option<f64>,
    pub follow_redirects: Option<bool>,
    pub max_redirects: u32,
    pub impersonate: Option<String>,
    pub impersonate_os: Option<String>,
}

impl Default for ClientState {
    fn default() -> Self {
        Self {
            base_url: None,
            params: None,
            headers: None,
            cookies: None,
            auth: None,
            auth_bearer: None,
            timeout: None,
            read_timeout: None,
            follow_redirects: None,
            max_redirects: 20,
            impersonate: None,
            impersonate_os: None,
        }
    }
}

impl ClientState {
    pub fn from_options(opts: &ClientOptions) -> Self {
        Self {
            base_url: opts.base_url.clone(),
            params: opts.params.clone(),
            headers: opts.headers.clone(),
            cookies: opts.cookies.clone(),
            auth: opts.auth.clone(),
            auth_bearer: opts.auth_bearer.clone(),
            timeout: opts.timeout,
            read_timeout: opts.read_timeout,
            follow_redirects: opts.follow_redirects,
            max_redirects: opts.max_redirects.unwrap_or(20),
            impersonate: opts.impersonate.clone(),
            impersonate_os: opts.impersonate_os.clone(),
        }
    }
}

/// Build a primp client from the JS-facing options.
pub fn configure_client_builder(opts: &ClientOptions) -> Result<Arc<PrimpClient>> {
    let mut builder = PrimpClient::builder();

    if let Some(ref s) = opts.impersonate {
        builder = builder.impersonate(parse_impersonate(s).map_err(invalid_arg)?);
    }
    if let Some(ref s) = opts.impersonate_os {
        builder = builder.impersonate_os(parse_impersonate_os(s).map_err(invalid_arg)?);
    }
    if let Some(headers) = &opts.headers {
        builder = builder.default_headers(headers.to_headermap()?);
    }
    if let Some(proxy) = &opts.proxy {
        let proxy = ::primp::Proxy::all(proxy.as_str()).map_err(generic)?;
        builder = builder.proxy(proxy);
    }
    if let Some(t) = opts.timeout {
        builder = builder.timeout(timeout_duration(t)?);
    }
    if let Some(t) = opts.connect_timeout {
        builder = builder.connect_timeout(timeout_duration(t)?);
    }
    if let Some(t) = opts.read_timeout {
        builder = builder.read_timeout(timeout_duration(t)?);
    }
    if let Some(t) = opts.dns_timeout {
        builder = builder.dns_timeout(timeout_duration(t)?);
    }
    if let Some(follow) = opts.follow_redirects {
        builder = if follow {
            builder.redirect(Policy::limited(opts.max_redirects.unwrap_or(20) as usize))
        } else {
            builder.redirect(Policy::none())
        };
    }
    if let Some(false) = opts.verify {
        builder = builder.danger_accept_invalid_certs(true);
    }
    if let Some(certs) = load_ca_certs(opts.ca_cert_file.as_deref())? {
        for cert in certs {
            builder = builder.add_root_certificate(cert);
        }
    }
    if let Some(true) = opts.https_only {
        builder = builder.https_only(true);
    }
    if let Some(true) = opts.http2_only {
        builder = builder.http2_prior_knowledge();
    }
    builder = builder.cookie_store(true);

    let client = builder.build().map_err(generic)?;
    Ok(Arc::new(client))
}

/// Rebuild a client from an existing state (used after a setter changes a
/// construction-time option). Currently unused but mirrors the Python module.
#[allow(dead_code)]
pub fn rebuild(state: &ClientState) -> Result<Arc<PrimpClient>> {
    let opts = ClientOptions {
        auth: state.auth.clone(),
        auth_bearer: state.auth_bearer.clone(),
        params: state.params.clone(),
        headers: state.headers.clone(),
        cookies: state.cookies.clone(),
        proxy: None,
        timeout: state.timeout,
        connect_timeout: None,
        read_timeout: state.read_timeout,
        dns_timeout: None,
        impersonate: state.impersonate.clone(),
        impersonate_os: state.impersonate_os.clone(),
        follow_redirects: state.follow_redirects,
        max_redirects: Some(state.max_redirects),
        verify: None,
        ca_cert_file: None,
        https_only: None,
        http2_only: None,
        base_url: state.base_url.clone(),
    };
    configure_client_builder(&opts)
}
