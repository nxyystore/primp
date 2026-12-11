//! Request/body/URL helpers that live in the binding layer.
//!
//! This is the "not just a thin primp wrapper" part: the Node crate owns body
//! selection, URL joining, encoding sniffing and multipart assembly itself,
//! mirroring `primp-python/src/utils.rs`.

use std::time::Duration;

use crate::error::{generic, invalid_arg};
use ::primp::header::{HeaderMap, CONTENT_TYPE};
use napi::bindgen_prelude::Result;

// ---------------------------------------------------------------------------
// Mime / encoding
// ---------------------------------------------------------------------------

/// Encoding declared by the response `Content-Type`, or UTF-8 if absent.
pub fn extract_encoding(headers: &HeaderMap) -> &'static encoding_rs::Encoding {
    headers
        .get(CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .and_then(|s| {
            s.parse::<mime::Mime>().ok().and_then(|mime| {
                mime.get_param("charset")
                    .and_then(|c| encoding_rs::Encoding::for_label(c.as_str().as_bytes()))
            })
        })
        .unwrap_or(encoding_rs::UTF_8)
}

// ---------------------------------------------------------------------------
// Timeouts
// ---------------------------------------------------------------------------

/// Seconds -> `Duration`, rejecting NaN/negative/infinite.
pub fn timeout_duration(seconds: f64) -> Result<Duration> {
    Duration::try_from_secs_f64(seconds).map_err(|_| {
        invalid_arg(format!(
            "timeout must be a finite, non-negative number of seconds, got {seconds}"
        ))
    })
}

// ---------------------------------------------------------------------------
// URL resolution
// ---------------------------------------------------------------------------

/// Join `url` onto `base_url`, keeping the base path for a leading `/`.
///
/// Mirrors `primp-python`, including the "base without trailing slash keeps
/// its last segment" behaviour (unlike raw RFC 3986 resolution).
pub fn resolve_url(base_url: Option<&str>, url: &str) -> String {
    if let Some(base) = base_url {
        let lower = url.to_ascii_lowercase();
        if !(lower.starts_with("http://") || lower.starts_with("https://")) {
            if url.starts_with('/') {
                let base = base
                    .split(['?', '#'])
                    .next()
                    .unwrap_or(base)
                    .trim_end_matches('/');
                let path = url.trim_start_matches('/');
                let joined = format!("{base}/{path}");
                if let Ok(u) = url::Url::parse(&joined) {
                    return u.to_string();
                }
                return joined;
            }
            let normalized = if let Ok(mut b) = url::Url::parse(base) {
                b.set_query(None);
                b.set_fragment(None);
                let mut s = b.to_string();
                if !s.ends_with('/') {
                    s.push('/');
                }
                s
            } else if base.ends_with('/') {
                base.to_string()
            } else {
                format!("{base}/")
            };
            if let Ok(base_url) = url::Url::parse(&normalized) {
                if let Ok(joined) = base_url.join(url) {
                    return joined.to_string();
                }
            }
            let base = base.trim_end_matches('/');
            let path = url.trim_start_matches('/');
            return format!("{base}/{path}");
        }
    }
    url.to_string()
}

// ---------------------------------------------------------------------------
// CA certificates
// ---------------------------------------------------------------------------

/// Load a PEM bundle into primp certificates. `None` means "use system roots".
pub fn load_ca_certs(path: Option<&str>) -> Result<Option<Vec<::primp::Certificate>>> {
    let Some(path) = path else {
        return Ok(None);
    };
    let bytes = std::fs::read(path).map_err(generic)?;
    let certs = ::primp::Certificate::from_pem_bundle(&bytes).map_err(generic)?;
    Ok(Some(certs))
}

// ---------------------------------------------------------------------------
// Body resolution (`requests`/`httpx` priority)
// ---------------------------------------------------------------------------

/// One body winner per request: `content` > `files`+`data` > `data` > `json`.
#[derive(Debug)]
pub enum ResolvedBody {
    None,
    Content(Vec<u8>),
    Multipart {
        files: indexmap::IndexMap<String, String>,
        data: Option<serde_json::Value>,
    },
    Form(serde_json::Value),
    RawBody(String),
    Json(serde_json::Value),
}

/// Serialize a non-object JSON scalar for a raw body.
pub fn body_value_to_string(v: &serde_json::Value) -> String {
    match v {
        serde_json::Value::String(s) => s.clone(),
        serde_json::Value::Number(n) => n.to_string(),
        serde_json::Value::Bool(b) => b.to_string(),
        serde_json::Value::Null => String::new(),
        serde_json::Value::Array(_) | serde_json::Value::Object(_) => {
            serde_json::to_string(v).unwrap_or_default()
        }
    }
}

fn body_value_present(v: &serde_json::Value) -> bool {
    match v {
        serde_json::Value::Null => false,
        serde_json::Value::String(s) => !s.is_empty(),
        serde_json::Value::Array(a) => !a.is_empty(),
        serde_json::Value::Object(m) => !m.is_empty(),
        _ => true,
    }
}

/// Pick exactly one body; empty values count as absent.
pub fn resolve_body(
    content: Option<Vec<u8>>,
    data: Option<serde_json::Value>,
    json: Option<serde_json::Value>,
    files: Option<indexmap::IndexMap<String, String>>,
) -> ResolvedBody {
    let content = content.filter(|c| !c.is_empty());
    let data = data.filter(body_value_present);
    let json = json.filter(body_value_present);
    let files = files.filter(|f| !f.is_empty());

    if let Some(b) = content {
        return ResolvedBody::Content(b);
    }
    if let Some(f) = files {
        return ResolvedBody::Multipart { files: f, data };
    }
    if let Some(d) = data {
        if d.is_object() {
            return ResolvedBody::Form(d);
        }
        return ResolvedBody::RawBody(body_value_to_string(&d));
    }
    if let Some(j) = json {
        return ResolvedBody::Json(j);
    }
    ResolvedBody::None
}

/// Build a multipart form from `files` (field -> path) and optional `data`.
pub async fn build_multipart_form(
    files: indexmap::IndexMap<String, String>,
    data: Option<serde_json::Value>,
) -> Result<::primp::multipart::Form> {
    let mut form = ::primp::multipart::Form::new();

    if let Some(serde_json::Value::Object(map)) = data {
        for (k, v) in map {
            form = form.text(k, body_value_to_string(&v));
        }
    } else if let Some(other) = data {
        return Err(invalid_arg(format!(
            "data must be a mapping of form fields when files are provided (got {})",
            json_type_name(&other)
        )));
    }

    for (field_name, file_path) in files {
        let file = tokio::fs::File::open(&file_path).await.map_err(generic)?;
        let stream = tokio_util::codec::FramedRead::new(file, tokio_util::codec::BytesCodec::new());
        let file_body = ::primp::Body::wrap_stream(stream);
        let filename = std::path::Path::new(&file_path)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or(&field_name)
            .to_string();
        let part = ::primp::multipart::Part::stream(file_body).file_name(filename);
        form = form.part(field_name, part);
    }

    Ok(form)
}

fn json_type_name(v: &serde_json::Value) -> &'static str {
    match v {
        serde_json::Value::Null => "null",
        serde_json::Value::Bool(_) => "boolean",
        serde_json::Value::Number(_) => "number",
        serde_json::Value::String(_) => "string",
        serde_json::Value::Array(_) => "array",
        serde_json::Value::Object(_) => "object",
    }
}
