//! IPFS gateway selection: the public trustless path (`@helia/verified-fetch`)
//! or a trusted HTTP gateway.
//!
//! The trusted gateway may be a local Kubo node (`http://localhost:8080`) or a
//! reachable remote gateway, for readers who do not run Kubo themselves.
//! Content read through it is deliberately not CID-verified: the user trusts
//! the gateway they configured. On a public host the default stays the
//! verified-fetch path.
//!
//! The choice is persisted in `localStorage` and re-read for every read, so a
//! saved choice cannot go stale: changing it in another tab, or clearing it
//! while a tab is open, takes effect immediately. Only explicit user choices
//! are persisted, so the host-based default remains the fallback on a fresh
//! browser. A trusted gateway that fails is retried after a short cooldown
//! (reads fall back to the public path meanwhile) without changing the saved
//! preference, so one transient gateway failure cannot silently downgrade the
//! whole session to upstream content delivery.

use std::cell::{Cell, RefCell};
use web_time::{Duration, Instant};

/// Gateway used when trusted mode is selected but no URL has been entered.
pub const DEFAULT_GATEWAY_URL: &str = "http://localhost:8080";

/// How long a failed trusted-gateway read keeps using the public path before
/// the gateway is tried again. A transient failure (Kubo restarting, one slow
/// or aborted read) must not divert the rest of the session to upstream.
pub const GATEWAY_RETRY_COOLDOWN_MS: u64 = 30_000;

const MODE_KEY: &str = "operator_ipfs_mode";
const URL_KEY: &str = "operator_ipfs_gateway";

/// Which IPFS backend operator reads through.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    /// Trustless retrieval via the verified-fetch shim (default off-host).
    Public,
    /// Plain HTTP against a trusted Kubo gateway; content is not verified.
    Trusted,
}

thread_local! {
    /// Last resolved mode. Used when `localStorage` is unavailable or holds no
    /// saved choice; a saved choice always wins and is read on demand.
    static SESSION_MODE: Cell<Mode> = const { Cell::new(Mode::Public) };
    /// Last explicitly selected URL, for browsers where `localStorage` writes
    /// are unavailable.
    static SESSION_URL: RefCell<Option<String>> = const { RefCell::new(None) };
    /// While set and in the future, reads take the public path after a recent
    /// gateway failure. It expires on its own, so the gateway is re-probed
    /// rather than abandoned for the rest of the session.
    static GATEWAY_RETRY_AT: Cell<Option<Instant>> = const { Cell::new(None) };
}

/// Whether a gateway failure still suppresses trusted reads at `now`.
fn cooldown_active(retry_at: Option<Instant>, now: Instant) -> bool {
    retry_at.is_some_and(|deadline| now < deadline)
}

/// Hostnames that imply a co-located `ma` runtime (and therefore Kubo).
fn is_local_host(host: &str) -> bool {
    matches!(host, "localhost" | "127.0.0.1" | "::1" | "[::1]")
}

/// The stored mode, if `localStorage` holds a recognisable choice.
fn stored_mode() -> Option<Mode> {
    parse_mode(storage_get(MODE_KEY).as_deref())
}

fn parse_mode(value: Option<&str>) -> Option<Mode> {
    match value {
        Some("public") => Some(Mode::Public),
        // `local` is the legacy stored value for trusted-gateway mode.
        Some("trusted" | "gateway" | "local") => Some(Mode::Trusted),
        _ => None,
    }
}

fn mode_key(mode: Mode) -> &'static str {
    match mode {
        Mode::Trusted => "trusted",
        Mode::Public => "public",
    }
}

/// Keep only a plausible `http(s)` gateway URL; anything else falls back to the
/// default rather than producing malformed requests.
fn normalise_url(url: &str) -> String {
    let trimmed = url.trim().trim_end_matches('/');
    let has_host = trimmed
        .strip_prefix("http://")
        .or_else(|| trimmed.strip_prefix("https://"))
        .is_some_and(|rest| !rest.is_empty());
    if has_host {
        trimmed.to_string()
    } else {
        DEFAULT_GATEWAY_URL.to_string()
    }
}

fn storage() -> Option<web_sys::Storage> {
    web_sys::window().and_then(|window| window.local_storage().ok().flatten())
}

fn storage_get(key: &str) -> Option<String> {
    storage()
        .and_then(|store| store.get_item(key).ok().flatten())
        .filter(|value| !value.is_empty())
}

fn storage_set(key: &str, value: &str) {
    if let Some(store) = storage() {
        let _ = store.set_item(key, value);
    }
}

/// The active gateway mode (the configured choice, not the transient fallback).
#[must_use]
pub fn mode() -> Mode {
    if trusted_gateway_url().is_some() {
        Mode::Trusted
    } else {
        Mode::Public
    }
}

/// The configured trusted gateway URL, or `None` when the public path is
/// active.
#[must_use]
pub fn trusted_gateway_url() -> Option<String> {
    let mode = stored_mode().unwrap_or_else(|| SESSION_MODE.with(Cell::get));
    match mode {
        Mode::Trusted => Some(preferred_url()),
        Mode::Public => None,
    }
}

/// The trusted gateway URL to use for a read right now: the configured URL, or
/// `None` when public mode is active or a recent gateway failure is still
/// cooling down.
#[must_use]
pub fn active_gateway_url() -> Option<String> {
    let cooling_down = GATEWAY_RETRY_AT.with(|at| cooldown_active(at.get(), Instant::now()));
    if cooling_down {
        return None;
    }
    trusted_gateway_url()
}

/// Record that the trusted gateway failed; reads fall back to the public path
/// for [`GATEWAY_RETRY_COOLDOWN_MS`], after which the gateway is tried again.
pub fn mark_gateway_unavailable() {
    let retry_at = Instant::now() + Duration::from_millis(GATEWAY_RETRY_COOLDOWN_MS);
    GATEWAY_RETRY_AT.with(|at| at.set(Some(retry_at)));
}

/// The gateway URL regardless of mode — the last selected URL, or the default.
/// Seeds the URL field in the config tab.
#[must_use]
pub fn preferred_url() -> String {
    storage_get(URL_KEY)
        .or_else(|| SESSION_URL.with(|url| url.borrow().clone()))
        .map_or_else(
            || DEFAULT_GATEWAY_URL.to_string(),
            |url| normalise_url(&url),
        )
}

/// Seed the default gateway from the serving hostname and report the effective
/// choice. Must run before the first IPFS read (for the log and the fallback).
pub fn init_from_environment() {
    let host = web_sys::window()
        .and_then(|window| window.location().hostname().ok())
        .unwrap_or_default();
    let default = if is_local_host(&host) {
        Mode::Trusted
    } else {
        Mode::Public
    };
    SESSION_MODE.with(|slot| slot.set(default));
    GATEWAY_RETRY_AT.with(|at| at.set(None));
    let stored = stored_mode();
    let mode = stored.unwrap_or(default);
    let source = if stored.is_some() {
        "saved choice"
    } else {
        "host default"
    };
    match mode {
        Mode::Trusted => {
            let url = preferred_url();
            log::info!("[gateway] IPFS backend: trusted gateway {url} ({source})");
        }
        Mode::Public => log::info!("[gateway] IPFS backend: public verified-fetch ({source})"),
    }
}

/// Apply and persist an explicit user choice.
pub fn select(mode: Mode, url: &str) {
    let url = normalise_url(url);
    SESSION_MODE.with(|slot| slot.set(mode));
    SESSION_URL.with(|slot| *slot.borrow_mut() = Some(url.clone()));
    GATEWAY_RETRY_AT.with(|at| at.set(None));
    storage_set(URL_KEY, &url);
    storage_set(MODE_KEY, mode_key(mode));
}

#[cfg(test)]
mod tests {
    use super::{
        cooldown_active, normalise_url, parse_mode, Mode, DEFAULT_GATEWAY_URL,
        GATEWAY_RETRY_COOLDOWN_MS,
    };
    use web_time::{Duration, Instant};

    #[test]
    fn cooldown_expires_after_the_deadline() {
        let now = Instant::now();
        assert!(!cooldown_active(None, now));
        assert!(cooldown_active(Some(now + Duration::from_millis(1)), now));
        let deadline = now + Duration::from_millis(GATEWAY_RETRY_COOLDOWN_MS);
        assert!(!cooldown_active(Some(deadline), deadline));
    }

    #[test]
    fn only_recognised_modes_are_accepted() {
        assert_eq!(parse_mode(Some("public")), Some(Mode::Public));
        assert_eq!(parse_mode(Some("trusted")), Some(Mode::Trusted));
        assert_eq!(parse_mode(Some("gateway")), Some(Mode::Trusted));
        // Legacy value written by earlier releases.
        assert_eq!(parse_mode(Some("local")), Some(Mode::Trusted));
        assert_eq!(parse_mode(Some("Trusted")), None);
        assert_eq!(parse_mode(Some("")), None);
        assert_eq!(parse_mode(None), None);
    }

    #[test]
    fn gateway_urls_must_be_http_or_https() {
        assert_eq!(
            normalise_url(" http://localhost:8080/ "),
            "http://localhost:8080"
        );
        assert_eq!(
            normalise_url("https://example.test/gw/"),
            "https://example.test/gw"
        );
        assert_eq!(normalise_url(""), DEFAULT_GATEWAY_URL);
        assert_eq!(normalise_url("localhost:8080"), DEFAULT_GATEWAY_URL);
        assert_eq!(normalise_url("http://"), DEFAULT_GATEWAY_URL);
        assert_eq!(normalise_url("ftp://example.test"), DEFAULT_GATEWAY_URL);
    }
}
