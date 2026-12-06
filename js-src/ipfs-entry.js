/**
 * @helia/verified-fetch shim for operator — SOURCE file.
 *
 * Bundled by `bun build` into `www/ipfs.js` (which is committed and is what
 * actually ships). Do not edit `www/ipfs.js` directly — edit this file and
 * re-run `make js-bundle`.
 *
 * Exposes `window.maIpfs` with:
 *   fetchBytes(resource, nocache?)  -> Promise<ArrayBuffer>  raw bytes, no JSON round-trip
 *   fetchText(resource, nocache?)   -> Promise<string>       UTF-8 text
 *   resolveIpns(resource, nocache?) -> Promise<string>       best-effort /ipfs/<cid> path
 *   clearCaches()                   -> Promise<void>         drop persisted routing caches
 *
 * `resource` is a normalized `ipfs://<cid>[/path]` or `ipns://<name>[/path]`.
 *
 * `nocache` forces fresh IPNS resolution: it skips verified-fetch's in-memory
 * IPNS record cache (the resolver's `nocache` option) so a DID document is
 * re-resolved from routing instead of being served from a stale cached record.
 * It does NOT bypass verified-fetch's persistent delegated-routing Cache
 * Storage (5-minute TTL) — call `clearCaches()` for that.
 *
 * verified-fetch retrieves content trustlessly (verifying every byte against
 * its CID) via Bitswap/WebRTC providers and trustless gateways, falling back
 * to delegated routing. It is vendored (bundled at build time) so there is no
 * CDN runtime dependency.
 */
import { createVerifiedFetch } from "@helia/verified-fetch";

// `@helia/delegated-routing-v1-http-api-client` cancels an already-locked
// response stream when its routing timeout fires. The routing request has
// already failed by then and verified-fetch reports the real error through the
// returned promise, so this specific rejection is benign console noise. Keep
// the filter deliberately narrow — everything else must still surface.
window.addEventListener("unhandledrejection", (event) => {
    const reason = event.reason;
    if (
        reason instanceof TypeError &&
        typeof reason.message === "string" &&
        reason.message.includes("Cannot cancel a locked stream")
    ) {
        event.preventDefault();
    }
});

// verified-fetch's singleton defaults to a single recursive gateway
// (`https://trustless-gateway.link`). One unavailable gateway must not take the
// whole public path down, so use Helia's recommended pair plus Pinata's
// trustless gateway and let the block broker race them.
const PUBLIC_GATEWAYS = [
    "https://trustless-gateway.link",
    "https://4everland.io",
    "https://gateway.pinata.cloud",
];

let fetchImpl;

async function publicFetch(resource, opts) {
    if (fetchImpl == null) {
        fetchImpl = createVerifiedFetch({ gateways: PUBLIC_GATEWAYS });
    }
    let fetch;
    try {
        fetch = await fetchImpl;
    } catch (error) {
        // Do not pin a failed initialisation: the next read may succeed.
        fetchImpl = undefined;
        throw error;
    }
    return fetch(resource, opts);
}

async function checked(resource, opts) {
    const res = await publicFetch(resource, opts);
    if (!res.ok) {
        throw new Error(`verified-fetch failed (HTTP ${res.status}) for ${resource}`);
    }
    return res;
}

// Raw bytes, no JSON round-tripping — Rust owns decode/verify (e.g. DAG-CBOR
// DID documents and raw content blocks).
async function fetchBytes(resource, nocache = false) {
    const opts = { headers: { accept: "application/octet-stream" } };
    if (nocache) opts.nocache = true;
    const res = await checked(resource, opts);
    return await res.arrayBuffer();
}

async function fetchText(resource, nocache = false) {
    const res = await checked(resource, nocache ? { nocache: true } : undefined);
    return await res.text();
}

// Resolve an IPNS name to its current /ipfs/<cid> path. Best-effort: verified-
// fetch resolves the name internally while fetching; if it exposes the resolved
// path on the response URL we return it, otherwise this fails.
async function resolveIpns(resource, nocache = false) {
    const res = await checked(resource, nocache ? { nocache: true } : undefined);
    const url = res.url || "";
    if (url.startsWith("ipfs://")) {
        return "/" + url.slice("ipfs://".length);
    }
    if (url.startsWith("/ipfs/")) {
        return url;
    }
    throw new Error(`verified-fetch did not expose a resolved /ipfs path for ${resource}`);
}

// Drop verified-fetch's persisted delegated-routing cache so the next resolve
// fetches fresh routing/IPNS records instead of a stale cached response. This
// is the Cache Storage layer (5-minute TTL); the in-memory IPNS record cache is
// bypassed with `nocache`. verified-fetch is the only Cache Storage user here.
async function clearCaches() {
    if (typeof caches === "undefined") return;
    const names = await caches.keys();
    await Promise.all(names.map((name) => caches.delete(name)));
}

window.maIpfs = { fetchBytes, fetchText, resolveIpns, clearCaches };
