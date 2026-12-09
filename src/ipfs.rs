//! IPFS content/DID/IPNS retrieval.
//!
//! Two backends: the public trustless path via the lazily-loaded
//! `@helia/verified-fetch` shim (`www/ipfs.js`), which verifies every byte
//! against its CID, or a trusted Kubo HTTP gateway (see [`crate::gateway`]),
//! which is trusted and does not verify. ma-core carries no IPFS backend on
//! wasm, so the browser supplies its own here.
//!
//! The heavy shim bundle (~1.3 MB) is loaded on demand only when the public
//! path is actually used. Trusted-gateway sessions skip it for ordinary reads;
//! the login path may load it to compare the gateway's IPNS view with the
//! network (see `resolve_profile_document` in `landing.rs`).

use ma_core::DidDocumentResolver;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = ["window", "maIpfs"], js_name = "fetchBytes")]
    fn js_fetch_bytes(resource: &str, nocache: bool) -> js_sys::Promise;

    #[wasm_bindgen(js_namespace = ["window", "maIpfs"], js_name = "fetchText")]
    fn js_fetch_text(resource: &str, nocache: bool) -> js_sys::Promise;

    #[wasm_bindgen(js_namespace = ["window", "maIpfs"], js_name = "resolveIpns")]
    fn js_resolve_ipns(resource: &str, nocache: bool) -> js_sys::Promise;

    /// Lazily loads `www/ipfs.js` if it is not already present (see index.html).
    #[wasm_bindgen(js_namespace = ["window"], js_name = "maIpfsLoad", catch)]
    fn js_ma_ipfs_load() -> Result<js_sys::Promise, JsValue>;

    /// Deletes every Cache Storage entry without loading the verified-fetch
    /// shim. Defined inline in `index.html`.
    #[wasm_bindgen(js_namespace = ["window"], js_name = "maIpfsClearCaches", catch)]
    fn js_ma_ipfs_clear_caches() -> Result<js_sys::Promise, JsValue>;
}

/// Normalize a user-facing content path into a verified-fetch resource string.
///
/// Accepts `ipfs://…` / `ipns://…` (passed through), `/ipfs/…` / `/ipns/…` /
/// `/ipld/…` (converted to `…://…`), or a bare CID / IPNS key (treated as
/// `ipfs://…`).
#[must_use]
pub fn to_verified_resource(path: &str) -> String {
    let trimmed = path.trim();
    if trimmed.starts_with("ipfs://") || trimmed.starts_with("ipns://") {
        return trimmed.to_string();
    }
    let trimmed = trimmed.trim_start_matches('/');
    for (prefix, scheme) in [
        ("ipfs/", "ipfs://"),
        ("ipns/", "ipns://"),
        ("ipld/", "ipfs://"),
    ] {
        if let Some(rest) = trimmed.strip_prefix(prefix) {
            return format!("{scheme}{rest}");
        }
    }
    format!("ipfs://{trimmed}")
}

async fn js_value(promise: js_sys::Promise) -> Result<JsValue, String> {
    JsFuture::from(promise).await.map_err(|e| format!("{e:?}"))
}

/// Render a public-path failure, naming the trusted-gateway attempt when there
/// was one. Without this a gateway problem (missing block, wrong gateway URL) is
/// reported only as an opaque upstream error, which hides why the trusted
/// gateway was skipped.
fn public_failure(gateway: Option<&str>, public: &str) -> String {
    gateway.map_or_else(
        || public.to_string(),
        |gateway| format!("{gateway}; public verified-fetch failed: {public}"),
    )
}

thread_local! {
    /// Whether the public verified-fetch shim has finished loading.
    static PUBLIC_SHIM_READY: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Ensure the public verified-fetch shim (`www/ipfs.js`) is loaded before any
/// `window.maIpfs` call. Idempotent; only used on the public path.
async fn ensure_public_shim() -> Result<(), String> {
    if PUBLIC_SHIM_READY.with(std::cell::Cell::get) {
        return Ok(());
    }
    let promise = js_ma_ipfs_load().map_err(|error| format!("{error:?}"))?;
    js_value(promise).await?;
    PUBLIC_SHIM_READY.with(|ready| ready.set(true));
    Ok(())
}

/// Start loading the public shim in the background when public mode is active,
/// so the first public fetch does not wait for the ~1.3 MB bundle. No-op in
/// trusted-gateway mode; the login path loads it only if its freshness probe
/// actually runs.
pub fn preload_public_shim() {
    if crate::gateway::mode() == crate::gateway::Mode::Public {
        if let Err(error) = js_ma_ipfs_load() {
            log::warn!("[ipfs] could not start loading the public shim: {error:?}");
        }
    }
}

/// Fetch raw bytes (no JSON round-tripping) for a content resource.
pub async fn fetch_bytes(resource: &str) -> Result<Vec<u8>, String> {
    fetch_bytes_with(resource, false).await
}

/// Fetch raw bytes, optionally forcing fresh IPNS resolution (`nocache`).
pub async fn fetch_bytes_with(resource: &str, nocache: bool) -> Result<Vec<u8>, String> {
    let mut gateway_failure = None;
    if let Some(gateway) = crate::gateway::active_gateway_url() {
        match crate::http::fetch_gateway_bytes(&gateway, resource).await {
            Ok(bytes) => return Ok(bytes),
            Err(crate::http::GatewayError::Unreachable(detail)) => {
                log::warn!("[ipfs] trusted gateway unreachable ({detail}); falling back to public");
                crate::gateway::mark_gateway_unavailable();
                gateway_failure = Some(format!("trusted gateway {gateway} unreachable ({detail})"));
            }
            Err(crate::http::GatewayError::Failed(detail)) => {
                log::warn!(
                    "[ipfs] trusted gateway failed for {resource} ({detail}); trying public"
                );
                gateway_failure = Some(format!("trusted gateway {gateway} failed ({detail})"));
            }
        }
    }
    public_fetch_bytes(resource, nocache)
        .await
        .map_err(|detail| public_failure(gateway_failure.as_deref(), &detail))
}

/// Fetch raw bytes through the public verified-fetch path, ignoring any
/// configured trusted gateway.
async fn public_fetch_bytes(resource: &str, nocache: bool) -> Result<Vec<u8>, String> {
    ensure_public_shim().await?;
    let value = js_value(js_fetch_bytes(resource, nocache)).await?;
    Ok(js_sys::Uint8Array::new(&value).to_vec())
}

/// Fetch UTF-8 text for a content resource.
pub async fn fetch_text(resource: &str) -> Result<String, String> {
    fetch_text_with(resource, false).await
}

/// Fetch UTF-8 text, optionally forcing fresh IPNS resolution (`nocache`).
pub async fn fetch_text_with(resource: &str, nocache: bool) -> Result<String, String> {
    let mut gateway_failure = None;
    if let Some(gateway) = crate::gateway::active_gateway_url() {
        match crate::http::fetch_gateway_text(&gateway, resource).await {
            Ok(text) => return Ok(text),
            Err(crate::http::GatewayError::Unreachable(detail)) => {
                log::warn!("[ipfs] trusted gateway unreachable ({detail}); falling back to public");
                crate::gateway::mark_gateway_unavailable();
                gateway_failure = Some(format!("trusted gateway {gateway} unreachable ({detail})"));
            }
            Err(crate::http::GatewayError::Failed(detail)) => {
                log::warn!(
                    "[ipfs] trusted gateway failed for {resource} ({detail}); trying public"
                );
                gateway_failure = Some(format!("trusted gateway {gateway} failed ({detail})"));
            }
        }
    }
    ensure_public_shim()
        .await
        .map_err(|detail| public_failure(gateway_failure.as_deref(), &detail))?;
    let value = js_value(js_fetch_text(resource, nocache))
        .await
        .map_err(|detail| public_failure(gateway_failure.as_deref(), &detail))?;
    value
        .as_string()
        .ok_or_else(|| public_failure(gateway_failure.as_deref(), "ipfs response is not a string"))
}

/// Drop verified-fetch's persisted delegated-routing caches so the next
/// resolution fetches fresh routing/IPNS records. Best-effort: resolves to
/// `Ok(())` when the Cache Storage API is unavailable.
///
/// This must also run in trusted-gateway mode: the public path is the
/// fallback whenever the gateway cannot answer, and a stale delegated-routing
/// entry there would otherwise shadow a freshly published DID document. The
/// inline helper clears Cache Storage without loading the verified-fetch
/// shim.
pub async fn clear_caches() -> Result<(), String> {
    let promise = js_ma_ipfs_clear_caches().map_err(|error| format!("{error:?}"))?;
    js_value(promise).await.map(|_| ())
}

/// Which retrieval backend a resolver may use.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Backend {
    /// Trusted gateway when configured, otherwise public (normal reads).
    Auto,
    /// Public verified-fetch only, ignoring any configured trusted gateway.
    Public,
}

/// DID/IPNS resolver — the browser's [`DidDocumentResolver`]: DID documents are
/// fetched via IPNS (through the selected backend) and verified with
/// `Document::decode` / `validate` / `verify`.
pub struct JsVerifiedResolver {
    /// When set, IPNS resolution bypasses verified-fetch's in-memory IPNS
    /// record cache and re-resolves from routing. Used on the login path so a
    /// freshly published DID document is not shadowed by a cached record.
    fresh: bool,
    backend: Backend,
}

impl JsVerifiedResolver {
    /// Resolver that may serve cached IPNS records (the default, fast path).
    #[must_use]
    pub const fn new() -> Self {
        Self {
            fresh: false,
            backend: Backend::Auto,
        }
    }

    /// Resolver that forces fresh IPNS resolution for every DID lookup.
    #[must_use]
    pub const fn fresh() -> Self {
        Self {
            fresh: true,
            backend: Backend::Auto,
        }
    }

    /// Resolver that always uses the public verified-fetch path. The profile
    /// lookup queries this in addition to the trusted gateway, because a
    /// gateway's IPNS view can lag the network.
    #[must_use]
    pub const fn public_fresh() -> Self {
        Self {
            fresh: true,
            backend: Backend::Public,
        }
    }

    /// Resolve an `/ipns/<name>` reference to its current `/ipfs/<cid>` path.
    ///
    /// Best-effort: relies on the shim exposing the resolved path. Use
    /// [`DidDocumentResolver::resolve`] for full document resolution.
    pub async fn resolve_ipns_path(&self, path: &str) -> ma_core::Result<String> {
        if !path.starts_with("/ipns/") || path.len() <= "/ipns/".len() {
            return Err(ma_core::Error::IpnsResolution {
                path: path.to_string(),
                detail: "expected a non-empty /ipns/<name> path".to_string(),
            });
        }
        let resource = to_verified_resource(path);
        let mut gateway_failure = None;
        if self.backend == Backend::Auto {
            if let Some(gateway) = crate::gateway::active_gateway_url() {
                match crate::http::gateway_resolve_ipns(&gateway, &resource).await {
                    Ok(resolved) => return Ok(resolved),
                    Err(crate::http::GatewayError::Unreachable(detail)) => {
                        log::warn!(
                            "[ipfs] trusted gateway unreachable ({detail}); falling back to public"
                        );
                        crate::gateway::mark_gateway_unavailable();
                        gateway_failure =
                            Some(format!("trusted gateway {gateway} unreachable ({detail})"));
                    }
                    Err(crate::http::GatewayError::Failed(detail)) => {
                        log::warn!(
                            "[ipfs] trusted gateway IPNS resolve failed for {path} ({detail}); trying public"
                        );
                        gateway_failure =
                            Some(format!("trusted gateway {gateway} failed ({detail})"));
                    }
                }
            }
        }
        ensure_public_shim()
            .await
            .map_err(|detail| ma_core::Error::IpnsResolution {
                path: path.to_string(),
                detail: public_failure(gateway_failure.as_deref(), &detail),
            })?;
        match js_value(js_resolve_ipns(&resource, self.fresh)).await {
            Ok(value) => value
                .as_string()
                .ok_or_else(|| ma_core::Error::IpnsResolution {
                    path: path.to_string(),
                    detail: public_failure(
                        gateway_failure.as_deref(),
                        "resolved path is not a string",
                    ),
                }),
            Err(detail) => Err(ma_core::Error::IpnsResolution {
                path: path.to_string(),
                detail: public_failure(gateway_failure.as_deref(), &detail),
            }),
        }
    }
}

impl Default for JsVerifiedResolver {
    fn default() -> Self {
        Self::new()
    }
}

/// Decode, validate, and verify a DID document from raw DAG-CBOR bytes.
#[cfg(target_arch = "wasm32")]
fn parse_document(bytes: &[u8]) -> Result<ma_core::Document, String> {
    let document = ma_core::Document::decode(bytes).map_err(|e| e.to_string())?;
    document.validate().map_err(|e| e.to_string())?;
    document.verify().map_err(|e| e.to_string())?;
    Ok(document)
}

#[cfg_attr(target_arch = "wasm32", async_trait::async_trait(?Send))]
#[cfg_attr(not(target_arch = "wasm32"), async_trait::async_trait)]
impl DidDocumentResolver for JsVerifiedResolver {
    async fn resolve(&self, did: &str) -> ma_core::Result<ma_core::Document> {
        resolve_document(did, self.fresh, self.backend).await
    }
}

/// Browser-side DID resolution. Wasm-only because it awaits `JsFuture`, which
/// is `!Send` and therefore cannot satisfy the native `DidDocumentResolver`
/// (`Send`) bound. The native build exists only for unit tests.
#[cfg(target_arch = "wasm32")]
async fn resolve_document(
    did: &str,
    fresh: bool,
    backend: Backend,
) -> ma_core::Result<ma_core::Document> {
    let parsed = ma_core::Did::try_from(did).map_err(ma_core::Error::Validation)?;
    let did_key = parsed.base_id();
    let resource = format!("ipns://{}", parsed.ipns);
    let fetched = match backend {
        Backend::Auto => fetch_bytes_with(&resource, fresh).await,
        Backend::Public => public_fetch_bytes(&resource, fresh).await,
    };
    let bytes = fetched.map_err(|detail| ma_core::Error::Resolution {
        did: did_key.clone(),
        detail,
    })?;
    parse_document(&bytes).map_err(|detail| ma_core::Error::Resolution {
        did: did_key,
        detail,
    })
}

/// Native stub: the operator only resolves DIDs in the browser. Returns an
/// already-resolved error future so the `Send` trait bound holds without
/// touching `JsFuture` (which is `!Send`).
#[cfg(not(target_arch = "wasm32"))]
fn resolve_document(
    did: &str,
    _fresh: bool,
    _backend: Backend,
) -> std::future::Ready<ma_core::Result<ma_core::Document>> {
    std::future::ready(Err(ma_core::Error::Resolution {
        did: did.to_string(),
        detail: "verified-fetch resolution is browser-only".to_string(),
    }))
}

#[cfg(test)]
mod tests {
    use super::{public_failure, to_verified_resource};

    #[test]
    fn verified_resource_passthrough_and_conversion() {
        assert_eq!(to_verified_resource("ipfs://bafy"), "ipfs://bafy");
        assert_eq!(to_verified_resource("ipns://k51abc"), "ipns://k51abc");
        assert_eq!(to_verified_resource("/ipfs/bafy"), "ipfs://bafy");
        assert_eq!(
            to_verified_resource("/ipfs/bafy/child"),
            "ipfs://bafy/child"
        );
        assert_eq!(to_verified_resource("/ipns/k51abc"), "ipns://k51abc");
        assert_eq!(to_verified_resource("/ipld/bafy"), "ipfs://bafy");
        assert_eq!(to_verified_resource("bafy"), "ipfs://bafy");
    }

    #[test]
    fn public_failure_names_a_skipped_gateway_attempt() {
        assert_eq!(public_failure(None, "public boom"), "public boom");
        assert_eq!(
            public_failure(Some("gateway boom"), "public boom"),
            "gateway boom; public verified-fetch failed: public boom"
        );
    }
}
