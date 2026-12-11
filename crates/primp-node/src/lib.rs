#![allow(clippy::too_many_arguments)]

use std::sync::{Arc, OnceLock};

use ::primp::Client as PrimpClient;
use napi::bindgen_prelude::Result;
use napi_derive::napi;
use tokio::runtime::{self, Runtime};

mod client_builder;
pub use client_builder::ClientOptions;
use client_builder::{configure_client_builder, ClientState};

mod error;
mod impersonate;
mod response;
mod response_shared;
mod traits;
mod utils;

mod r#async;

pub use r#async::client::RequestOptions;
pub use r#async::response::Response as AsyncResponse;
pub use response::Response;

/// Shared runtime for the blocking module-level helpers.
static RUNTIME: OnceLock<Runtime> = OnceLock::new();

fn block_on<F: std::future::Future>(future: F) -> F::Output {
    RUNTIME
        .get_or_init(|| {
            runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .expect("failed to create Tokio runtime")
        })
        .block_on(future)
}

/// HTTP client that can impersonate web browsers.
#[napi]
pub struct Client {
    pub(crate) inner: Arc<PrimpClient>,
    pub(crate) state: ClientState,
}

#[napi]
impl Client {
    #[napi(constructor)]
    pub fn new(options: Option<ClientOptions>) -> Result<Self> {
        let opts = options.unwrap_or_default();
        let inner = configure_client_builder(&opts)?;
        Ok(Self {
            inner,
            state: ClientState::from_options(&opts),
        })
    }

    // ---- client-scoped state ----

    #[napi(getter)]
    pub fn base_url(&self) -> Option<String> {
        self.state.base_url.clone()
    }
    #[napi(setter)]
    pub fn set_base_url(&mut self, value: Option<String>) {
        self.state.base_url = value;
    }

    #[napi(getter)]
    pub fn timeout(&self) -> Option<f64> {
        self.state.timeout
    }
    #[napi(setter)]
    pub fn set_timeout(&mut self, value: Option<f64>) {
        self.state.timeout = value;
    }

    #[napi(getter)]
    pub fn read_timeout(&self) -> Option<f64> {
        self.state.read_timeout
    }
    #[napi(setter)]
    pub fn set_read_timeout(&mut self, value: Option<f64>) {
        self.state.read_timeout = value;
    }

    #[napi(getter)]
    pub fn follow_redirects(&self) -> Option<bool> {
        self.state.follow_redirects
    }
    #[napi(setter)]
    pub fn set_follow_redirects(&mut self, value: Option<bool>) {
        self.state.follow_redirects = value;
    }

    #[napi(getter)]
    pub fn headers(&self) -> Option<std::collections::HashMap<String, String>> {
        self.state.headers.clone()
    }
    #[napi(setter)]
    pub fn set_headers(&mut self, value: Option<std::collections::HashMap<String, String>>) {
        self.state.headers = value;
    }

    #[napi(getter)]
    pub fn params(&self) -> Option<std::collections::HashMap<String, String>> {
        self.state.params.clone()
    }
    #[napi(setter)]
    pub fn set_params(&mut self, value: Option<std::collections::HashMap<String, String>>) {
        self.state.params = value;
    }

    #[napi(getter)]
    pub fn cookies(&self) -> Option<std::collections::HashMap<String, String>> {
        self.state.cookies.clone()
    }
    #[napi(setter)]
    pub fn set_cookies(&mut self, value: Option<std::collections::HashMap<String, String>>) {
        self.state.cookies = value;
    }

    #[napi(getter)]
    pub fn auth(&self) -> Option<Vec<String>> {
        self.state.auth.clone()
    }
    #[napi(setter)]
    pub fn set_auth(&mut self, value: Option<Vec<String>>) {
        self.state.auth = value;
    }

    #[napi(getter)]
    pub fn auth_bearer(&self) -> Option<String> {
        self.state.auth_bearer.clone()
    }
    #[napi(setter)]
    pub fn set_auth_bearer(&mut self, value: Option<String>) {
        self.state.auth_bearer = value;
    }

    #[napi]
    pub fn headers_update(
        &mut self,
        new_headers: Option<std::collections::HashMap<String, String>>,
    ) {
        let mut merged = self.state.headers.clone().unwrap_or_default();
        if let Some(headers) = new_headers {
            for (k, v) in headers {
                merged.insert(k, v);
            }
        }
        self.state.headers = Some(merged);
    }

    #[napi]
    pub fn get_cookies(&self, _url: String) -> std::collections::HashMap<String, String> {
        self.state.cookies.clone().unwrap_or_default()
    }

    #[napi]
    pub fn set_cookies_for_url(
        &mut self,
        _url: String,
        cookies: Option<std::collections::HashMap<String, String>>,
    ) {
        let mut merged = self.state.cookies.clone().unwrap_or_default();
        if let Some(c) = cookies {
            for (k, v) in c {
                merged.insert(k, v);
            }
        }
        self.state.cookies = Some(merged);
    }

    // ---- verbs ----

    #[napi]
    pub async fn request(
        &self,
        method: String,
        url: String,
        options: Option<RequestOptions>,
    ) -> Result<Response> {
        r#async::client::execute(self, &method, &url, options).await
    }

    #[napi]
    pub async fn get(&self, url: String, options: Option<RequestOptions>) -> Result<Response> {
        r#async::client::execute(self, "GET", &url, options).await
    }

    #[napi]
    pub async fn head(&self, url: String, options: Option<RequestOptions>) -> Result<Response> {
        r#async::client::execute(self, "HEAD", &url, options).await
    }

    #[napi]
    pub async fn options(&self, url: String, options: Option<RequestOptions>) -> Result<Response> {
        r#async::client::execute(self, "OPTIONS", &url, options).await
    }

    #[napi]
    pub async fn delete(&self, url: String, options: Option<RequestOptions>) -> Result<Response> {
        r#async::client::execute(self, "DELETE", &url, options).await
    }

    #[napi]
    pub async fn post(&self, url: String, options: Option<RequestOptions>) -> Result<Response> {
        r#async::client::execute(self, "POST", &url, options).await
    }

    #[napi]
    pub async fn put(&self, url: String, options: Option<RequestOptions>) -> Result<Response> {
        r#async::client::execute(self, "PUT", &url, options).await
    }

    #[napi]
    pub async fn patch(&self, url: String, options: Option<RequestOptions>) -> Result<Response> {
        r#async::client::execute(self, "PATCH", &url, options).await
    }
}

// ---------------------------------------------------------------------------
// Module-level convenience functions (throwaway client)
// ---------------------------------------------------------------------------

fn throwaway(client_options: Option<ClientOptions>) -> Result<Client> {
    Client::new(client_options)
}

#[napi]
pub fn get(
    url: String,
    client_options: Option<ClientOptions>,
    request_options: Option<RequestOptions>,
) -> Result<Response> {
    let client = throwaway(client_options)?;
    block_on(r#async::client::execute(
        &client,
        "GET",
        &url,
        request_options,
    ))
}

#[napi]
pub fn head(
    url: String,
    client_options: Option<ClientOptions>,
    request_options: Option<RequestOptions>,
) -> Result<Response> {
    let client = throwaway(client_options)?;
    block_on(r#async::client::execute(
        &client,
        "HEAD",
        &url,
        request_options,
    ))
}

#[napi]
pub fn options(
    url: String,
    client_options: Option<ClientOptions>,
    request_options: Option<RequestOptions>,
) -> Result<Response> {
    let client = throwaway(client_options)?;
    block_on(r#async::client::execute(
        &client,
        "OPTIONS",
        &url,
        request_options,
    ))
}

#[napi]
pub fn delete(
    url: String,
    client_options: Option<ClientOptions>,
    request_options: Option<RequestOptions>,
) -> Result<Response> {
    let client = throwaway(client_options)?;
    block_on(r#async::client::execute(
        &client,
        "DELETE",
        &url,
        request_options,
    ))
}

#[napi]
pub fn post(
    url: String,
    client_options: Option<ClientOptions>,
    request_options: Option<RequestOptions>,
) -> Result<Response> {
    let client = throwaway(client_options)?;
    block_on(r#async::client::execute(
        &client,
        "POST",
        &url,
        request_options,
    ))
}

#[napi]
pub fn put(
    url: String,
    client_options: Option<ClientOptions>,
    request_options: Option<RequestOptions>,
) -> Result<Response> {
    let client = throwaway(client_options)?;
    block_on(r#async::client::execute(
        &client,
        "PUT",
        &url,
        request_options,
    ))
}

#[napi]
pub fn patch(
    url: String,
    client_options: Option<ClientOptions>,
    request_options: Option<RequestOptions>,
) -> Result<Response> {
    let client = throwaway(client_options)?;
    block_on(r#async::client::execute(
        &client,
        "PATCH",
        &url,
        request_options,
    ))
}

#[napi]
pub fn request(
    method: String,
    url: String,
    client_options: Option<ClientOptions>,
    request_options: Option<RequestOptions>,
) -> Result<Response> {
    let client = throwaway(client_options)?;
    block_on(r#async::client::execute(
        &client,
        &method,
        &url,
        request_options,
    ))
}
