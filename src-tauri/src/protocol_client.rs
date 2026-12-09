use crate::storage::GroupMediaAttachment;
use base64::Engine as _;
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

pub const CHROME_UA: &str = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/136.0.0.0 Safari/537.36";

static PROTOCOL_CLIENT_CACHE: OnceLock<Mutex<HashMap<(String, u64), reqwest::Client>>> = OnceLock::new();

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DirectUploadAttachment {
  pub name: String,
  pub mime_type: String,
  pub data_base64: String,
  #[serde(default)]
  pub size: usize,
}

#[derive(Debug)]
pub enum ProtocolOutcome<T> {
  Ok(T),
  NeedsAuth(String),
  NeedsApproval {
    partial_text: String,
    thread_url: Option<String>,
    approval: crate::storage::DirectApprovalRequest,
  },
  FallbackWebView(String),
}

#[derive(Debug, Clone)]
pub struct ProtocolReply {
  pub text: String,
  pub media: Vec<GroupMediaAttachment>,
  pub thread_url: Option<String>,
}

pub fn build_fresh_protocol_http_client(
  proxy_url: Option<&url::Url>,
  timeout_secs: u64,
) -> Result<reqwest::Client, String> {
  let mut builder = crate::platform::new_reqwest_client_builder()
    .user_agent(CHROME_UA)
    .connect_timeout(Duration::from_secs(10))
    .timeout(Duration::from_secs(timeout_secs))
    .pool_idle_timeout(Duration::from_secs(30))
    .pool_max_idle_per_host(4)
    .tcp_keepalive(Duration::from_secs(30));

  if let Some(upstream) = proxy_url {
    let effective = crate::proxy_bridge::resolve_local_http_proxy(upstream)?;
    let proxy = reqwest::Proxy::all(effective.as_str())
      .map_err(|e| format!("Gagal membuat proxy protokol: {e}"))?;
    builder = builder.proxy(proxy);
  }

  builder
    .build()
    .map_err(|e| format!("Gagal menginisialisasi klien HTTP protokol: {e}"))
}

pub fn evict_protocol_http_client(proxy_url: Option<&url::Url>) {
  let Some(upstream) = proxy_url else {
    return;
  };
  let effective = crate::proxy_bridge::resolve_local_http_proxy(upstream).ok();
  if let Some(cache) = PROTOCOL_CLIENT_CACHE.get() {
    if let Ok(mut guard) = cache.lock() {
      guard.retain(|(k, _), _| {
        k != upstream.as_str() && effective.as_ref().is_none_or(|e| k != e.as_str())
      });
    }
  }
}

pub fn classify_transport_hint(chain: &str, is_timeout: bool, is_connect: bool) -> Option<&'static str> {
  let lower = chain.to_ascii_lowercase();
  if lower.contains("503") || lower.contains("tunnel") {
    Some("Terowongan proxy tidak tersedia, periksa proxy akun atau node proxy sistem")
  } else if lower.contains("407") {
    Some("Autentikasi proxy gagal (HTTP 407)")
  } else if is_timeout || lower.contains("timed out") || lower.contains("timeout") {
    Some("Koneksi habis waktu")
  } else if is_connect {
    Some("Koneksi jaringan gagal, periksa proxy atau jaringan")
  } else {
    None
  }
}

pub fn format_reqwest_error(err: &reqwest::Error) -> String {
  use std::error::Error as _;
  let mut parts = vec![err.to_string()];
  let mut cur = err.source();
  while let Some(src) = cur {
    let s = src.to_string();
    if !parts.last().is_some_and(|p| p == &s) {
      parts.push(s);
    }
    cur = src.source();
  }
  let chain = parts.join(": ");
  match classify_transport_hint(&chain, err.is_timeout(), err.is_connect()) {
    Some(hint) => format!("{hint} ({chain})"),
    None => chain,
  }
}

pub fn build_protocol_http_client(
  proxy_url: Option<&url::Url>,
  timeout_secs: u64,
) -> Result<reqwest::Client, String> {
  let Some(upstream) = proxy_url else {
    return build_fresh_protocol_http_client(None, timeout_secs);
  };
  let effective = crate::proxy_bridge::resolve_local_http_proxy(upstream)?;
  let cache_key = (effective.as_str().to_string(), timeout_secs);
  let cache = PROTOCOL_CLIENT_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
  if let Ok(guard) = cache.lock() {
    if let Some(existing) = guard.get(&cache_key) {
      return Ok(existing.clone());
    }
  }

  let built = build_fresh_protocol_http_client(Some(upstream), timeout_secs)?;
  if let Ok(mut guard) = cache.lock() {
    if guard.len() > 32 {
      guard.clear();
    }
    guard.insert(cache_key, built.clone());
  }
  Ok(built)
}

pub fn is_downloadable_file_ext(url_or_name: &str) -> bool {
  let path = url_or_name
    .trim()
    .split(['?', '#'])
    .next()
    .unwrap_or("")
    .to_ascii_lowercase();
  [
    ".pdf", ".zip", ".7z", ".rar", ".gz", ".tar", ".tgz", ".docx", ".doc", ".xlsx", ".xls",
    ".pptx", ".ppt", ".csv", ".tsv", ".json", ".txt", ".md", ".epub", ".rtf", ".xml", ".sql",
    ".py", ".js", ".ts", ".html", ".css", ".apk", ".exe", ".dmg",
  ]
  .iter()
  .any(|ext| path.ends_with(ext))
}

pub fn classify_media_kind(mime: Option<&str>, name_or_url: &str) -> &'static str {
  if let Some(m) = mime {
    let ml = m.trim().to_ascii_lowercase();
    if ml.starts_with("image/") {
      return "image";
    }
    if ml.starts_with("video/") {
      return "video";
    }
    if ml.starts_with("audio/") {
      return "audio";
    }
  }
  let trimmed = name_or_url.trim().to_ascii_lowercase();
  if trimmed.starts_with("data:image/") {
    return "image";
  }
  if trimmed.starts_with("data:video/") {
    return "video";
  }
  if trimmed.starts_with("data:audio/") {
    return "audio";
  }
  let path = trimmed.split(['?', '#']).next().unwrap_or("");
  if [".png", ".jpg", ".jpeg", ".webp", ".gif", ".bmp", ".svg", ".avif"]
    .iter()
    .any(|ext| path.ends_with(ext))
  {
    "image"
  } else if [".mp4", ".webm", ".mov", ".m4v", ".mkv", ".ogv"]
    .iter()
    .any(|ext| path.ends_with(ext))
  {
    "video"
  } else if [".mp3", ".wav", ".ogg", ".m4a", ".aac", ".flac", ".opus", ".oga"]
    .iter()
    .any(|ext| path.ends_with(ext))
  {
    "audio"
  } else {
    "file"
  }
}

pub fn infer_media_filename(url: &str, name: Option<&str>) -> Option<String> {
  if let Some(n) = name.map(str::trim).filter(|s| !s.is_empty()) {
    return Some(n.to_string());
  }
  let clean = url.trim().split(['?', '#']).next().unwrap_or("");
  if clean.starts_with("data:") {
    return None;
  }
  let seg = clean.rsplit('/').next().unwrap_or("").trim();
  if !seg.is_empty() && seg.contains('.') && seg.len() <= 140 {
    Some(seg.to_string())
  } else {
    None
  }
}

pub fn extract_markdown_media(text: &str) -> Vec<GroupMediaAttachment> {
  let mut out = Vec::new();
  let mut seen = std::collections::HashSet::new();
  let bytes = text.as_bytes();
  let mut i = 0usize;
  while i + 3 < bytes.len() {
    let is_img_syntax = bytes[i] == b'!' && bytes[i + 1] == b'[';
    let is_link_syntax = bytes[i] == b'[' && (i == 0 || bytes[i - 1] != b'!');
    if is_img_syntax || is_link_syntax {
      let label_start = if is_img_syntax { i + 2 } else { i + 1 };
      if let Some(close_bracket) = text[label_start..].find("](") {
        let label_end = label_start + close_bracket;
        if !text[label_start..label_end].contains('\n') {
          let url_start = label_end + 2;
          if let Some(close_paren) = text[url_start..].find(')') {
            let label = text[label_start..label_end].trim();
            let raw_target = text[url_start..url_start + close_paren].trim();
            let url = raw_target
              .split_whitespace()
              .next()
              .unwrap_or("")
              .trim_matches(['<', '>']);
            let is_valid_scheme = url.starts_with("https://")
              || url.starts_with("http://")
              || url.starts_with("data:image/")
              || url.starts_with("data:audio/")
              || url.starts_with("data:video/");
            if is_valid_scheme {
              let detected = classify_media_kind(None, url);
              let include = if is_img_syntax {
                true
              } else {
                detected == "audio"
                  || detected == "video"
                  || (detected == "file" && is_downloadable_file_ext(url))
              };
              if include && seen.insert(url.to_string()) {
                let kind = if is_img_syntax && detected == "file" {
                  "image"
                } else {
                  detected
                };
                out.push(GroupMediaAttachment {
                  kind: kind.to_string(),
                  url: url.to_string(),
                  mime_type: None,
                  name: infer_media_filename(
                    url,
                    if label.is_empty() { None } else { Some(label) },
                  ),
                });
              }
            }
            i = url_start + close_paren + 1;
            continue;
          }
        }
      }
    }
    i += 1;
  }
  out
}

pub async fn fetch_media_as_data_url(
  client: &reqwest::Client,
  cookie_header: &str,
  media_url: &str,
  fallback_mime: &str,
  max_bytes: usize,
) -> Option<String> {
  let mut req = client.get(media_url);
  if !cookie_header.trim().is_empty() {
    req = req.header(reqwest::header::COOKIE, cookie_header);
  }
  let resp = req.send().await.ok()?;
  if !resp.status().is_success() {
    return None;
  }
  let content_type = resp
    .headers()
    .get(reqwest::header::CONTENT_TYPE)
    .and_then(|v| v.to_str().ok())
    .map(|s| s.split(';').next().unwrap_or(s).trim().to_string())
    .filter(|s| !s.is_empty())
    .unwrap_or_else(|| fallback_mime.to_string());
  if let Some(len) = resp.content_length() {
    if len as usize > max_bytes {
      return None;
    }
  }
  let bytes = resp.bytes().await.ok()?;
  if bytes.is_empty() || bytes.len() > max_bytes {
    return None;
  }
  let b64 = base64::engine::general_purpose::STANDARD.encode(&bytes);
  Some(format!("data:{content_type};base64,{b64}"))
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn extract_markdown_media_deduplicates_and_classifies() {
    let md = "Lihat gambar ![img](https://cdn.example.com/a.png), ![vid](https://cdn.example.com/b.mp4), [suara](https://cdn.example.com/c.mp3), [laporan](https://cdn.example.com/d.pdf) serta duplikat ![dup](https://cdn.example.com/a.png)";
    let list = extract_markdown_media(md);
    assert_eq!(list.len(), 4);
    assert_eq!(list[0].kind, "image");
    assert_eq!(list[0].url, "https://cdn.example.com/a.png");
    assert_eq!(list[1].kind, "video");
    assert_eq!(list[2].kind, "audio");
    assert_eq!(list[3].kind, "file");
    assert_eq!(list[3].name.as_deref(), Some("laporan"));
  }

  #[test]
  fn classify_transport_hint_identifies_proxy_tunnel_and_timeout() {
    assert_eq!(
      classify_transport_hint("hyper::Error(Connect, TunnelUnsuccessful): 503", false, true),
      Some("Terowongan proxy tidak tersedia, periksa proxy akun atau node proxy sistem")
    );
    assert_eq!(
      classify_transport_hint("proxy authentication required: 407", false, true),
      Some("Autentikasi proxy gagal (HTTP 407)")
    );
    assert_eq!(
      classify_transport_hint("operation timed out", true, false),
      Some("Koneksi habis waktu")
    );
    assert_eq!(
      classify_transport_hint("connection refused", false, true),
      Some("Koneksi jaringan gagal, periksa proxy atau jaringan")
    );
    assert_eq!(classify_transport_hint("unexpected eof", false, false), None);
  }
}
