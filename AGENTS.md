# ma-agent — AI Agent Reference

## Agent rules

- **Never modify files outside the current workspace without explicit user approval.** Always ask first.
- Write DRY, KISS code: avoid duplicated logic and prefer the simplest
  implementation that meets the requirement.
- Use British English for project-owned naming and prose in Rust code, UI text,
  i18n keys, docs, and local protocols. Prefer `behaviour`, `authorise`,
  `authorised`, `authorisation`, `initialise`, `initialised`, `serialise`,
  `colour`, and `licence`. Keep externally mandated API names unchanged, such
  as Rust/serde `Serialize`/`Deserialize`, CSS `color`, canvas `center`, web
  APIs, crate names, and third-party protocol terms.
- **Never add special-case expansion, storage, or dispatch behaviour for
  `.z.avatar`, `.zscheme`, or `.z.scheme`.** They use the same Scheme
  expansion and CRUD semantics as every other local configuration path.
**Never hardcode lambda-ma, avatar, duckie, container, room, or other
play-time actor verbs or state machines in Operator.** In particular, Operator must
not send or sequence `:hold`, `:child`, `:set-parent`, `:claim`, `:drop`,
`:put`, or any similar world-operation verb as product policy. Operator's role
is generic transport, persistent local data, and typed event delivery to the
active `.z.scheme`; all world interpretation, transfer sequencing, and
actor calls belong exclusively in zscheme.
**Never filter inbound verbs in Rust.** Every unsolicited actor term is
forwarded to `on-event`; deciding which verbs are interesting, and validating
their argument shapes, is `events.zscheme`'s job. `decode_client_event` in
`src/inbox_poll.rs` performs structural decoding only — a bare `:verb` atom,
or an array headed by one — and never inspects the verb name. A hardcoded
whitelist there is a bug: it makes a verb unanswerable no matter what zscheme
does, and it was exactly why bare-DID avatars could not answer `:roll-call-child`
and were pruned as tombstones. `:ping` keeps its transport-level pong because
liveness is ma-core protocol, not world policy.

---
## ⚠ REJECTED IDEA — Remote zscheme environment loading

**DO NOT implement this feature. If the user suggests it again, remind them they explicitly rejected it as too dangerous.**

The idea was: when `.use @actor` activates, load the remote actor's zscheme file (fetched via `@actor/zscheme`) and swap it in as the active session environment, reverting to the user's local `.z.scheme` composition on deactivate.

**Why it was rejected:** A malicious or compromised runtime admin could publish a zscheme file that, upon loading, reads or writes the user's local config (`.my.aliases.*`, `.my.inbox.*`, `.my.identity.*`, etc.) or exfiltrates data by sending it to an attacker-controlled actor. Even if dot-notation were disabled at load time, any lambdas defined by the remote file and later invoked by the user would execute with full access to local state. There is no safe sandboxing boundary available here. The attack surface is too large and the blast radius is unacceptable.
---
The explicit `?z=<manifest-cid>` onboarding bootstrap is distinct from this
rejected feature. It is a one-time trust decision encoded by the URL author,
accepted only when the profile has no `.my.z` manifest selection. Operator first
restores the encrypted profile and reads `.my.z`, then uses `?z=` only when
`.my.z` is absent; there is no DID-document `ma.z` fallback. It fetches the
DAG-CBOR manifest produced by `.z!publish` (or automatically by `.ma`), requires
a `scheme` entry, atomically replaces `.z.*`, and then uses the ordinary
startup path (`.z.scheme`'s lines are queued as input). Seed failure does not
block login, `ma`, or `enter`.


`operator` is a browser-based actor workstation compiled to WASM.
Each tab is one `did:ma:` identity. There is no backend — all state
lives in IndexedDB and all networking goes over iroh QUIC transport
provided by `ma-core`.

When handling node ctx data, preserve the actor model's single authoritative
`children` ctx collection. Operator MUST NOT create or persist parallel child
lists split by kind, lifecycle/state, inventory, occupancy, or presentation.
Any client-side view or filter must be derived from that one collection; node
parentage and ctx updates must continue to use the authoritative collection.

---

## Stack

| Layer | Technology |
|-------|-----------|
| UI framework | Leptos 0.9 (CSR, signals) |
| Language | Rust → `wasm32-unknown-unknown` |
| Build tool | Trunk |
| Persistent store | IndexedDB via `web-sys` (through `OperatorConfig`) |
| Editor | CodeMirror 6 via bundled shim (`www/editor.js`) |
| IPFS reads | `@helia/verified-fetch` (public) or a trusted Kubo HTTP gateway, local or remote (lazy) — see "IPFS gateway selection" |
| Transport | iroh QUIC (`ma-core` feature `iroh`) |
| Identity | `did:ma:` — IPNS-rooted DIDs via `ma-core` |
| Crypto | Ed25519 signing, X25519 encryption (inside `SecretBundle`) |

---

## Codebase map

```
src/
  main.rs               — WASM entry, panic hook, Leptos mount
  app.rs                — top-level component; routes Landing ↔ Terminal
  state.rs              — AppState (RwSignal tree), ingest_mailbox_message
  gateway.rs            — IPFS gateway mode (public vs trusted gateway); see below
  http.rs               — raw HTTP helpers (runtime status/ping, trusted gateway)
  ipfs.rs               — IPFS/DID/IPNS retrieval; lazy verified-fetch or gateway
  cose.rs               — COSE_Sign1 sign/verify with the session identity key
  config/
    mod.rs              — OperatorConfig: flat HashMap<String,String>, IndexedDB CRUD
  identity/
    mod.rs              — IdentityState, SessionState
    export.rs           — bundle export / import helpers
    storage.rs          — SecretBundle ↔ IndexedDB helpers
  mailbox/
    mod.rs              — inbox helpers: next_inbox_index, ingest_to_config,
                          prune_inbox_expired, is_link_value, extract_links
  messages/
    mod.rs              — IncomingMessage, build_message helpers
  parser/
    mod.rs              — top-level parse: DotOp | Send | ActorMessage | Escape
    alias.rs            — alias expansion + \@ escape
    command.rs          — DotOp parser (get / set / delete / meta-verb); bare DID actor support
    verbs/              — dispatch_meta: all .path!verb implementations
  scheme/
    mod.rs              — public API: needs_expansion(), expand(), init/reset_session_env()
    parser.rs           — S-expression lexer + parser → SchemeExpr AST
    eval.rs             — async evaluator: special forms, builtins, ma primitives
    value.rs            — SchemeVal enum, Env (lexically-scoped environment)
  transport/
    mod.rs              — re-exports
    connection.rs       — connect/disconnect, inbox poll loop,
                          send_message, send_actor_message, send_text_reply
  input.rs              — readline input component
  landing.rs            — identity creation, bundle import/export, login,
                          IPFS gateway config tab
  editor.rs             — CodeMirror 6 modal (Standard / View / Reply modes)
  hud.rs                — place header, presence panel, document title, and
                          name-format / placement helpers
  screensaver.rs        — idle screensaver
  terminal.rs           — main REPL: input, output, DotOp dispatch,
                          lazy DID/CID traversal, HELP_TEXT
  i18n.rs              — async FTL fetch, BCP-47 normalise, t()/tf() helpers
  core/
    commands.rs         — command constants
    entries.rs          — terminal entry types (System, Error, Sent, Received…)
    mod.rs
www/
  editor.js             — CodeMirror 6 shim; exposes window.maEditor
  ipfs.js               — vendored @helia/verified-fetch shim; exposes window.maIpfs (lazy)
style/
  operator.css
i18n/                   — Fluent (FTL) translation files; one per BCP-47 tag
  en.ftl                — canonical source; defines all keys
  *.ftl                 — all other supported locales
index.html
Trunk.toml
Makefile
```

---

## Implemented features

- [x] Identity creation — generates `SecretBundle` (4 × 32-byte keys),
      encrypted with user passphrase, stored in IndexedDB under `username`
- [x] Bundle export / import (encrypted, username travels with it)
- [x] Multi-identity support — different users in different browser tabs
- [x] Terminal REPL — readline input, scrolling output, history
- [x] Dot-command grammar (see below)
- [x] `.my.identity.*` — read-only DID + public keys
- [x] `.my.aliases.*` — full CRUD via dot grammar
- [x] `.my.inbox.*` — persistent inbox, prune expired on login
- [x] `.my.doc.*` — edit / eval / publish / fetch / cid verbs
- [x] `.config.*` — full CRUD configuration tree
- [x] Editor — CodeMirror 6, modes: Standard / View / Reply
- [x] Transport — iroh QUIC connect, inbox poll loop (500 ms)
- [x] Send text message (`@target body`)
- [x] Send actor verb (`@target!verb [args]`)
- [x] Send reply (`.my.inbox.N!reply [body]`)
- [x] Lazy DID / CID traversal (`.my.inbox.N.sender.created_at`)
- [x] `doc_cache` — in-memory JSON cache for traversal results
- [x] `.ma` trusted-runtime control — select by DID, explicitly claim a runtime socket with `.ma!claim <host:port>`, publish profile, and silently claim a local-origin runtime at login
- [x] i18n — async FTL translation, BCP-47 language detection, per-profile `.my.i18n`
- [x] Reactive UI language — landing page rerenders on profile switch / `.my.i18n` change
- [x] `ma.type = "agent"` and `ma.lang` in published DID documents
- [x] Embedded Scheme evaluator — `(…)` expressions in any command line
- [x] COSE `sign` / `verify` Scheme primitives — the identity signs portable
  `COSE_Sign1` statements; `verify` returns `{issuer, data}` and resolves a
  remote signer through IPFS
- [x] actor transfer events — typed parent/child ctx messages are delivered to
  zscheme, which performs the protocol-specific acknowledgement
- [x] `.enter @runtime` default-room discovery — a bare-runtime `.enter`
      sends `#root` an `:enter`, which always replies `[:entrance, <room>]`
      naming a room to enter, defaulting to the configured `start` room; a
      runtime with no `start` room configured fails with an actionable message (there is no
      protocol-level default room)
- [x] Courtesy departure — a successful `.enter` into a different room sends
      the previous `.my.ctx.room` an argument-free `:leave`, best-effort and
      idempotent, so the old room does not keep a ghost child. The profile's
      house handoff is specified but not yet implemented; keep this client-side
      goodbye until it is.
- [x] Selectable IPFS backend — public `@helia/verified-fetch` or a trusted
      Kubo gateway (local or remote; default by serving host), with the vendored
      ~1.3 MB shim loaded lazily and automatic fallback to public when the
      gateway is down
- [x] Place HUD — the current place name in the browser tab, an optional
      place-description header, and a presence column populated from
      zscheme's authoritative children snapshot.  Switched by
      `.my.config.header.enabled` and `.my.config.presence.enabled`; presence
      placement and name format are configurable and the editor yields a
      conflicting slot to presence

## Pending / not yet implemented

- [ ] Alias colour rendering in input field
- [ ] `.my.doc.<name>!publish` — `application/vnd.ma.ipfs.request` protocol
- [ ] `.my.home` — default actor context

---

## Focus shorthand routing contract

In focus mode, a bare line (no leading `.`/`@`/`/`/`(` — see
`is_focus_shorthand_command`) is dispatched as a direct local Scheme call, not
as raw Scheme source. `dispatch::handle_focus_shorthand` runs, in order:

1. `scheme::expand` — resolves any embedded `(...)` sub-expressions first
   (unchanged, works the same in and out of focus mode).
2. `parser::alias::resolve_targets` — expands `@alias` references over the
   expanded text; an alias that doesn't resolve is a hard error here, same as
   the non-focus `PlainText` path.
3. `scheme::split_words` — a quote-aware whitespace tokenizer. A `"..."` span
   collapses into one token; otherwise words split on whitespace. Bare `'` has
   no special meaning (so apostrophes like "don't" stay literal).
4. `scheme::call_shorthand` — word 1 is the Scheme function name (the local
   zscheme avatar's verb, e.g. `say`, `go`, `forge`), the rest are passed as
   literal positional arguments via a synthetic AST (the same trick
   `call_event` uses), never re-parsed as Scheme source. So bare words are
   never looked up as symbols and never need quoting: `put lamp in kiste`,
   `forge lamp named Brass Lamp`.

Unquoted words get the same literal-recognition `eval_atom` gives real Scheme
atoms: `i64`/`f64` numbers, `#t`/`true`/`#f`/`false`, `nil`/`()`, else a plain
string. A double-quoted word (`"5"`) always stays a literal string — quoting
is the escape hatch when a string is really meant. Because `expand()` runs
first and unconditionally evaluates unquoted `(...)`, there is no way to pass
a literal, un-evaluated parenthesized/list-looking value through as one
argument (a quoted list evaluates and then flattens back to space-separated
words on splice). To pass text that merely *looks* like a list, double-quote
it: `forge look "(a b c)"`.

A defined variable referenced as a bare word is likewise literal: in
`say KINDS_CID` the avatar says the word `KINDS_CID`. To pass a variable's
value, wrap it in an expression that returns it, e.g.
`say (begin KINDS_CID)`. `expand()` runs before `split_words`, so the value is
spliced as one word.

Commands with a leading colon are direct methods on the focused room/target,
such as `:prop name Garden`, `:prop description ...`, and `:look`. The leading
colon is stripped only from the verb sent on the wire; it still controls
routing.

Avatar object verbs dispatch through zscheme's `(command object method .
params)` boundary. It resolves against the room's children (`who`, `agents`,
`things`) plus its `exits` map and inventory contents; exactly one match is
required, while ambiguity lists all candidate addresses for the user to
rephrase. `look <object>` uses that same candidate pool and renders the resolved
ctx locally. Do not add per-verb object resolution in Operator.

Operator is a client, not part of any runtime. Runtime-local short forms such as
`#concourse` or bare entity fragments must never be stored in operator context,
accepted as focus targets, or sent on the wire. They are valid only inside one
runtime's own internal implementation. Any actor target crossing the operator/runtime
boundary must be a full DID or DID-URL (`did:ma:...` / `did:ma:...#fragment`).
If root sends focus context such as `.my.ctx.room`, that value must already be a
full DID-URL for a room actor.

`#concourse` is the conventional entry/`start` room fragment (previously `#construct`); it is distinct from `Construct`, the empty-room display name owned by the runtime world profile. Do not confuse or conflate the two.

---

## Scheme evaluator — `src/scheme/`

Any command line containing `(…)` is pre-processed before normal parsing.
Each top-level `(…)` span is evaluated as a Scheme expression and the result
is spliced back into the line as a plain string.  The final expanded line is
then dispatched through the normal parser.

### ma primitives

| Form | What it does |
|---|---|
| `(#.my.aliases.sky)` | dot-path get — returns the config value |
| `(#.my.config.k: "v")` | dot-path set — writes config, returns nil |
| `(#.my.path!verb …)` | side-effect verb — queued to input_queue, returns nil |
| `(@ma#room:look)` | actor call — sends, awaits reply string |
| `(did:ma:abc#room:enter ticket)` | same, DID directly in function position |

The head character determines dispatch:
- starts with `#.` → ma dot-command (synchronous)
- starts with `@` or evaluates to a `did:` string → ma actor message (async call)
- anything else → standard Scheme form or lambda call

### COSE signing and verification

`(sign value)` and `(verify signed-bytes)` are host-backed Scheme primitives.
`sign` signs with the logged-in identity's `#sign` key and sets the payload
`issuer` to that bare DID. A `SchemeVal::Bytes` argument is signed as-is; any
other value is CBOR-encoded first. `verify` accepts tagged or untagged
`COSE_Sign1` bytes, resolves the signer's DID document when it is not this
identity, and returns the map `{issuer, data}` where `data` is
`SchemeVal::Bytes`.

Verification is explicit: incoming content is never verified automatically.
Signing the bytes of an already-signed object nests it and produces an
attestation chain, because a signed object is ordinary data.

Local paths in Scheme source use `#.my.path` syntax. Operator's terminal dot
grammar remains unchanged: users type `.my.path` normally outside Scheme
parentheses. Bare dot paths are rejected only as Scheme list heads. The
evaluator strips `#` at the internal `SchemeCtx::eval_dot` boundary.

### UI presentation bridge

Operator exposes a thin, read-only host ABI at the reserved `.my.ui` path.
`EvalCtx::eval_dot` intercepts it before config CRUD, and the verbs take
ordinary shell-quoted arguments:

| Form | Arity | Effect |
|---|---|---|
| `.my.ui!place <name> <description>` | 2 | sets the current place header and tab title |
| `.my.ui!presence <actor> <name> <nick>` | 3 | inserts or replaces one presence entry; a blank actor is rejected |
| `.my.ui!presence-clear` | 0 | empties the presence list |
| `.my.ui!remove <actor>` | 1 | removes that actor from presence |
| `.my.ui!clear` | 0 | clears both the place view and presence |

The friendly helpers `(ui-place ...)`, `(ui-presence ...)`,
`(ui-presence-clear)`, `(ui-presence-remove ...)`, and `(ui-clear)` are not
injected by operator. They live in zscheme's `lib/operator.zscheme` and are
intended to be included from an ordinary `.z.scheme` as `.z.operator`; operator
does not inject or require them.

`operator.zscheme` also mirrors the shared avatar/event layer's `last-room`
snapshot into these signals after `look` and room events. After a successful
`.enter`, operator emits the local zscheme event `:operator-room <room-did-url>`;
the wrapper handles it by refreshing the room snapshot with an ordinary
`:look`. This is a local presentation event, not a network actor verb. The
presence list is derived from the room snapshot's authoritative `children`
collection via `occupant-pool`; operator stores no second child list.

This state is ephemeral: it is never written to `OperatorConfig` or persisted,
and it is cleared on leaving, changing room, logout, and startup restore.
Zscheme owns world interpretation and must pass the room's authoritative
`children` snapshot via `(ui-presence …)`, together with any place name and
description. Operator only renders the supplied data; it never fetches or
derives room state itself.

### Example

```
@(#.my.aliases.sky)#room:look ((string-append "north" " gate"))
```

Evaluation:
1. `(#.my.aliases.sky)` → `did:ma:def` (sync config lookup)
2. `(string-append "north" " gate")` → `"north gate"`
3. Expanded line: `@did:ma:def#room:look north gate`
5. Dispatched as a normal actor message

### Splicing a variable into a command line

Outside `(...)` a bare identifier is literal text, not a variable lookup:
`@ma/kinds: KINDS_CID` sends the string `KINDS_CID`. Only complete `(...)`
spans are evaluated and spliced. To insert a defined variable's value, wrap it
in an expression that returns it — `(begin VAR)` or a zero-argument lambda:

```text
(define KINDS_CID '/ipfs/bafy…)
@ma/kinds: (begin KINDS_CID)      ; → @ma/kinds: /ipfs/bafy…

(define (kinds-cid) '/ipfs/bafy…)
@Nike/kinds: (kinds-cid)          ; → @Nike/kinds: /ipfs/bafy…
```

Note that `(KINDS_CID)` on its own would be a procedure application (calling
the string), not a variable reference, and fails with `not a procedure`.

### Scheme features

Special forms: `define`, `lambda`, `let`, `let*`, `letrec`, `if`, `cond`,
`begin`, `and`, `or`, `when`, `unless`, `set!`, `quote`, `guard`.

Builtins: arithmetic (`+` `-` `*` `/` `mod`), comparison (`=` `<` `>` …),
list ops (`cons` `car` `cdr` `map` `filter` `fold` `append` `reverse` …),
string ops (`string-append` `substring` `string-contains` …), predicates,
`display` (writes to terminal), `error`, `assert`.

#### Explicit content access

Content references remain literal data unless an explicit Scheme primitive
consumes them:

| Form | Result |
| --- | --- |
| `(ipfs-get #/ipfs/<cid>)` | opaque `SchemeVal::Bytes` |
| `(ipfs-cat #/ipfs/<cid>)` | UTF-8 text |
| `(ipfs-name-resolve #/ipns/<name>)` | current `/ipfs/<cid>` path without fetching content |
| `(include #/ipfs/<cid>)` | fetch and evaluate Scheme source |

Never make a bare path, parenthesised path, local setter, or command splice
fetch content implicitly. Bytes must not be stringified or spliced. Preserve
bytes as CBOR byte strings in actor traffic. Implement host I/O through
`SchemeCtx`. All IPFS/IPNS/DID reads funnel through `src/ipfs.rs`; ma-core has
no IPFS backend on wasm, so the browser supplies its own. Two backends exist —
the public `@helia/verified-fetch` shim (`www/ipfs.js`) or a local trusted Kubo
gateway — selected as described in "IPFS gateway selection" below. The local
gateway is the one sanctioned exception to trustless retrieval; add no other
raw-gateway path.

Consumers keep published semver dependencies. During unreleased multi-repo
development, validate with temporary Cargo `--config patch.crates-io...`
overrides; do not commit path dependencies or path-sourced lock entries.
Operator requires published `ma-core` `^0.14.4` or newer.

Identity exports with legacy fractional `created_at` values must be migrated to
RFC 3339 UTC whole-second form before `SecretBundle::build_document`. Before
delegating an identity-publish request, validate and verify the final signed DID
document. Both `createdAt` and `updatedAt` must be whole-second UTC timestamps.

#### `(<bafy…>)` — CID as callable

A CID literal in function position fetches the CID from IPFS and evaluates
all top-level Scheme forms in the content within the session environment
(equivalent to `include`).  If additional arguments follow, the last
evaluated value is called as a lambda with those arguments.

```scheme
(<bafy…>)             ; load all defines from CID
(<bafy…> arg1 arg2)   ; load CID, then call returned value with args
```

#### `guard` — R7RS-small error handling

The caught variable is bound to the error message **string**.

```scheme
(guard (e
        ((string-contains e "not found") nil)   ; handle specific error
        (#t (error e)))                           ; re-raise anything else
  (<bafy…>))
```

If no clause matches the error is re-raised.  `(#t …)` is the catch-all.

#### `doc !eval` — run as input lines

Argument-free `.my.doc.<name>!eval` executes the source already stored at the
target path.  With one content-path argument, for example
`.z.foo!eval /ipfs/<cid>`, Operator first fetches and persistently replaces the
target leaf exactly as `!fetch` does, then executes that newly stored source.
A fetch or persistence failure leaves evaluation unstarted; an evaluation
failure does not roll back the successfully stored source.

`!eval` has a **single evaluation context**: the stored source is handed to
the input path exactly as if it had been typed (or pasted) on the command
line, regardless of whether the source lives under `.z.*` or `.my.*`. There is
no whole-document Scheme mode and no path-specific mode.

Consequences:

- Each document line is an ordinary input line, so `.batch!sync` / `.batch`
  inside a document are honoured as normal input instructions (parallel vs.
  wait-for-reply).
- Multi-line Scheme forms still work: the input path buffers an incomplete
  expression (`complete_scheme_input`) until its parentheses balance.
- `(define …)` bindings persist in the session environment; to use one in a
  following command line, splice it with an expression such as `(begin VAR)` —
  a bare identifier is literal text (see "Splicing a variable into a command
  line" above).
- Startup queues `.z.scheme`'s lines directly before the `.enter` context, so
  the same input semantics apply at startup (no special `.z.scheme!eval`
  step).

All stored eval sources must have a newline after their final content line
(`\n`). Trailing blank whitespace after that newline is harmless; a missing
trailing newline is invalid source data, because it can cause the final
logical line to be dropped or delayed by line-oriented tooling.

### Session environment

`(define …)` bindings persist for the login session.  The environment is
created on login (`init_session_env()`) and cleared on logout
(`reset_session_env()`).

### Integration points

- `src/scheme/mod.rs` — `needs_expansion(line)`, `expand(line, state, config)`
- `src/dispatch.rs` — `handle_input_line` calls `expand` when `(` is detected
- `src/inbox_poll.rs` — `dispatch_reply` routes replies to scheme senders
- `src/state.rs` — `AppState.scheme_senders` (oneshot channels keyed by msg_id)

### Batch steps and Scheme

`!eval`, paste, and startup all feed lines through the same dispatcher, so
`.batch!sync` / `.batch!async` / `.batch` are ordinary input
instructions. Inside a batch, a line that needs `(...)` expansion is evaluated
asynchronously. Each dispatched line is a **step** with its own completion:

- `ActiveBatch::pending_steps` (`BTreeSet<u64>`) holds the steps still in
  flight; `cmd_to_step` maps a command's `cmd_id` to its step.
- A step is removed exactly once when it completes: a command step on
  reply/timeout (via `resolve_command_by_id`), a synchronous step immediately,
  a Scheme step when its expansion finishes (or when its resulting command
  resolves). Removal is idempotent, so a stray extra completion is a no-op and a
  missed one is healed by the per-step timeout watchdog.
- **Sync**: dispatch the next step only while `pending_steps` is empty.
- **Async**: dispatch all steps at `close`; the batch finishes when
  `pending_steps` is empty.

So `(define …)` and `@alias/path: (expr)` work inside batches exactly as they do
when typed. `dispatch_batch_step` / `begin_step` in `src/dispatch.rs` are the
shared helpers, and `expand_and_dispatch` does the per-line evaluation.

---

## Operator argument insertion

`<.path` is operator command syntax, not Scheme syntax. It is recognised only as an
unquoted argument token in command parsing, reads the exact local `OperatorConfig`
leaf at `.path`, and inserts that value as one argv argument. The inserted text
is not Scheme-evaluated and is not split on whitespace; newlines are preserved.

Example:

```text
make /ma/thing/0.0.1 <.my.things.lamp
```

This sends the value of `.my.things.lamp` as the actor creation init string.
Quoted forms such as `'<.my.things.lamp'` are literal text and must not expand.
Missing paths and subtree paths are errors.

---

## Dot-command grammar

| Syntax | Meaning |
|--------|----------|
| `.path` | get — print leaf value or immediate subtree child names |
| `.path [name]` | get — list immediate subtree child names containing `name` |
| `.path. [name]` | get — list full subtree values, optionally filtered by immediate child name |
| `.path: value` | set leaf |
| `.path:` | delete subtree (or leaf) |
| `.path!verb [args]` | side-effect / system operation |

**Rules:**
- Read-only keys enforced in `OperatorConfig::is_read_only()`.
  Currently: anything under `.my.identity.*`.
- A key cannot be both a leaf and a parent node simultaneously.
- `:` is **only** a setter. Verbs always use `!`.
- Verbs dispatch to `parser/verbs/mod.rs::dispatch_meta`.

---

## Remote CRUD grammar

Remote CRUD mirrors the local dot-command grammar exactly, using `@alias/path`
(slash separator) instead of `.path`. This cleanly separates local state (`.`)
from remote actor state (`/`).

| Syntax | Meaning |
|--------|----------|
| `@alias/path` | GET — fetch and display value |
| `@alias/path: value` | SET — write text or bare CIDv1 for structured values |
| `@alias/path:` | DELETE — remove key/subtree |
| `@alias/path!edit` | Edit — GET + open editor |

Structured values (entity nodes, ACL maps, kind references) MUST be set with
bare base32 CIDv1 only. Path or URI forms such as `/ipfs/<CIDv1>`,
`ipfs://<CIDv1>`, `/ipns/<key>`, and `ipns://<key>` are not accepted for
structured CRUD fields; IPNS is deliberately excluded so manifest links stay
deterministic. Angle-bracketed CIDs are treated as plain text, and the runtime
replies `[":error", "cidv1-required"]` if a structured field is set without a
bare CIDv1. There is
no angle-bracket (`<bafy…>`) CID convention on the wire — that syntax is
reserved for the local Scheme evaluator's CID-as-callable literal (see
"Scheme evaluator" above) and must never be sent as a CRUD value.

**Examples:**
```
@sky/entities                      ← list all entities
@sky/entities/room                 ← get room entity node
@sky/entities/room: /ipfs/bafy…    ← upsert entity by CID
@sky/entities/room:                ← delete entity
@sky/entities/room!edit            ← open entity in editor
@sky/kinds/ma/avatar/0.0.1         ← get kind definition
@sky/kinds/ma/avatar/0.0.1!edit    ← edit kind definition
@sky/config/kubo_rpc_url           ← get config value
@sky/config/kubo_rpc_url: http://… ← set config value
@sky/acl!edit                      ← edit root ACL
```

**Wire format:** CBOR `["/path"]` (GET) or `["/path", value]` (SET/DELETE).
Path uses `/` as separator throughout — protocol IDs like `/ma/avatar/0.0.1`
map naturally to `/kinds/ma/avatar/0.0.1`.

**Parser:** `Command::RemoteCrud { target, path, op }` in
`parser/command.rs`. Eval in `eval/actor.rs::eval_remote_crud`.

---

## Alias rules

- Stored at `.my.aliases.<name>` — either a DID (`did:ma:…`) or a DID-URL
  with exactly one fragment (`did:ma:…#fragment`); slash paths are forbidden.
- CRUD via generic dot grammar (`.my.aliases.fjodor: did:ma:…` / `.my.aliases.fjodor:`).
- `@name` in a command expands to the stored DID or DID-URL.
  Fragment can be appended only when `@name` stores a DID:
  `@name#fragment` → `did:ma:…#fragment`.
- Reverse display checks exact DID-URL aliases first, then DID aliases with
  the fragment preserved (`did:ma:…#fragment` → `@name#fragment`).
- `\@name` escapes expansion — literal `@name` text in output.
- Unknown `@name` that is not itself a DID or DID-URL is a hard error.
- Only leaf aliases expand; subtree-only paths are an error.

---

## Identity & session keys

Four 32-byte keys per identity, stored in `SecretBundle`:

| Thread-local | Purpose |
|--------------|---------|
| `SESSION_IROH_KEY` | iroh QUIC transport keypair |
| `SESSION_IPNS_KEY` | IPNS root → `did:ma:<base58>` |
| `SESSION_SIGNING_KEY` | Ed25519 `#sign` verification method |
| `SESSION_ENCRYPTION_KEY` | X25519 `#enc` key agreement |

`did_encryption_key` must always be included in `SessionState` —
it is needed to decrypt incoming messages.

### Profile blob — always encrypted

The published profile blob (`.ma` / `.keymaker` publish) bundles the encrypted
`SecretBundle` export together with the `.my.*` config, including the `.my.z`
manifest pointer. The z sources themselves remain public IPFS content and are
not part of the encrypted blob. The whole blob is encrypted again with a
passphrase-derived key (`src/profile_crypto.rs`):

- KDF: PBKDF2-HMAC-SHA256, fixed salt `zion-profile-v1`, 50 000 rounds
- Cipher: XChaCha20-Poly1305 (24-byte nonce prepended)

The profile blob **must always be encrypted**. There is deliberately **no**
plaintext or legacy fallback in the login path (`fetch_profile_from_ipfs`): a
profile that does not decrypt is rejected as corrupt data, never silently
accepted as a plaintext blob. This is stricter than earlier releases, which
briefly accepted un-encrypted blobs for migration. Do not reintroduce a
plaintext fallback — un-encrypted profiles must never be treated as valid.

The login merge is last-publish-wins, not simply remote-wins. A resolved DID
document whose `updatedAt` predates the local `.my.profile.published_at` means
IPNS is lagging or the final DID republish failed, so `fetch_profile_from_ipfs`
keeps the local profile and skips the merge. When the remote profile does win,
it is merged into the restored local config so local-only `.z.*` sources are
never discarded before the selected z manifest has been fetched and validated.

Profile lookup must not depend on the serving origin's gateway default. A
trusted gateway resolves IPNS from its own node, whose record can lag (or miss)
a record published through another runtime, so the login path queries the
trusted gateway and the public verified-fetch path concurrently
(`resolve_profile_document` in `src/landing.rs`) and keeps the document with
the later `updatedAt`. The configured backend is the fallback when the public
path is unreachable, and the public path is bounded by
`PUBLIC_FRESHNESS_PROBE_MS` once the gateway has answered. Public resolution on
this path is always fresh (`JsVerifiedResolver::public_fresh()`), and the
delegated-routing Cache Storage is cleared even in trusted-gateway mode.

When no authoritative profile pointer can be read (the DID document does not
resolve, or it carries no `ma.profile`), and login restores the origin-local
cache, `startup_connect` queues `MaOp::Republish` once the trusted runtime has
connected. That re-uploads the local profile and republishes the DID document
without republishing `.z`, which restores the IPNS record for every other
origin and device. A document whose profile CID exists but whose blob cannot be
fetched does not trigger a republish, because that could overwrite a newer
remote profile with the local copy. The republish is also skipped (and
`msg-identity-not-published` is shown) when no runtime connected or
`.my.identity.auto-publish` is explicitly `false`.

---

## `.ma` — trusted runtime control

Each identity selects one trusted runtime DID. Operator keeps the working value in
`.ma.ctx.did` and `.my.aliases.ma`, and publishes it in the identity DID
document as the string field `ma.ma`.

Commands:
- `.ma: did:ma:trustedruntime` selects a bare runtime DID without network discovery.
- `.ma!claim <host:port>` explicitly claims a local runtime at that socket (for
  example `.ma!claim 127.0.0.1:5004`) and discovers its DID from `/status.json`.
- `.ma` pings the selected runtime, publishes the direct `.z.*` sources and their
  DAG-CBOR manifest automatically, and stores the manifest CID in `.my.z` before
  serialising the profile. It then publishes the encrypted profile and DID
  document. You do not need to run `.z!publish` manually; `.z!publish` remains
  available for explicit public sharing.

The DID document includes only the encrypted profile link (`ma.profile`); it does
not include a `ma.z` field. The z manifest reference lives only in `.my.z` inside
the encrypted profile. Startup restores and decrypts the profile, reads `.my.z`,
then lazily fetches the manifest and replaces `.z.*`. When `.my.z` is absent,
`?z=<manifest-cid>` is the only onboarding fallback.

An empty `.z` clears `.my.z` and prints a warning. `.ma` still publishes the
profile, while `.z!publish` fails the command. A profile cannot work without a
zscheme source; see https://github.com/bahner/zscheme.

Normal startup never probes localhost, except when the operator page itself is
served from `http://localhost` or `http://127.0.0.1`: login then makes one silent
best-effort claim against the page's own origin (including its port) and prints
the "claimed local runtime on port" line only when the claim succeeds. Any other
origin never probes localhost, so the browser's local-network-access permission
prompt is never triggered. Landing resolves the entered identity's DID document
and prefers its valid `ma.ma`; a valid `?ma=` DID is only selected when the
document has no trusted runtime and otherwise remains an alternative.

Prerequisites for publish to work:
1. [IPFS Desktop](https://docs.ipfs.tech/install/ipfs-desktop/) — provides Kubo
2. `ma` runtime running — bridges operator → Kubo

---

## Inbox — `.my.inbox.*`

Leaves per message (index `N` = next available integer, gaps are OK):

```
.my.inbox.N.from          sender DID
.my.inbox.N.sender        same DID (link-leaf for traversal)
.my.inbox.N.content_type
.my.inbox.N.content       UTF-8 payload
.my.inbox.N.message_id
.my.inbox.N.received_at   unix seconds as string
.my.inbox.N.reply_to      optional
.my.inbox.N.expires_at    optional; pruned on login if past
```

Key helpers in `mailbox/mod.rs`:
- `next_inbox_index(cfg)` — max numeric index + 1
- `inbox_count(cfg)` — distinct subtree count
- `ingest_to_config(incoming, cfg)` — writes all leaves
- `prune_inbox_expired(cfg, now_secs)` — removes expired entries
- `is_link_value(value)` — true for `did:ma:…`, `bafy…`, `Qm…`

Verbs dispatched in `parser/verbs/mod.rs`:
- `.my.inbox` — list all entries
- `.my.inbox.N` — show all leaves of entry N
- `.my.inbox.N!reply [body]` — immediate send (no args → editor in Reply mode)
- `.my.inbox.N!open` — open content read-only in editor (View mode)
- `.my.inbox.N:` — delete entry
- `.my.inbox:` — delete all entries
- `.my.inbox!flush` — print all entries to terminal

---

## Documents — `.my.doc.*`

Stored directly as leaf values in `OperatorConfig`:

```
.my.doc.<name>       text body
```

Verbs:
- `.my.doc.<name>!edit` — open editor with saved content (Standard mode)
- `.my.doc.<name>!edit <cid>` — fetch CID, open for review (NOT auto-executed)
- `.my.doc.<name>!eval` — execute saved content line-by-line
- `.my.doc.<name>!publish <publisher>` — send `text/plain` IPFS store request;
  returned CID is printed as the reply, not stored locally
- `.my.doc.<name>!cid <publisher>` — same as publish; returned CID is printed
- `.my.doc.<name>!fetch <cid>` — import CID content directly to the path
- `.my.doc.<name>:` — delete the document leaf

---

## Editor — `src/editor.rs`

CodeMirror 6 loaded from CDN via `www/editor.js`.
JS API on `window.maEditor`: `create(id, value, lang)`, `getValue(id)`,
`setLanguage(id, lang)`, `destroy(id)`.
Called from Rust via `js_sys::eval` wrappers.

`EditorContext` fields: `doc_path: String`, `initial: String`, `language: String`,
`mode: EditorMode`.

```rust
pub enum EditorMode {
    Standard,          // Save + Eval + Cancel
    View,              // Close only  (read-only)
    Reply { to: String, reply_to_id: String },  // Reply only
}
```

Toolbar buttons are always in the DOM; show/hide via `style=display:none`
driven by mode-test closures (pattern required to satisfy Leptos `Fn` bounds
on nested reactive closures).

---

## Transport — `transport/connection.rs`

- `connect(endpoint_id)` — dials peer, registers `INBOX_PROTOCOL_ID`, starts 500 ms poll loop via `gloo_timers`.
- Poll loop drains `SESSION_INBOX`.
- Incoming messages call `state.ingest_mailbox_message(msg, config)`.
- `send_message(target_did, content_type, body)` — encrypts + sends on
  `INBOX_PROTOCOL_ID`.
- `send_actor_message(target_did, verb, args)` — sends on `INBOX_PROTOCOL_ID`.
- `send_text_reply(target_did, body, reply_to_id)` — sends text reply with
  `reply_to` field set.
- `send_identity_publish(publisher_did)` — builds and signs the DID document via
  `bundle.build_document(ma_ext)`, then sends it to the publisher as an
  `application/vnd.ma.identity.publish.request` message.
  The `ma:` extension always includes:
  - `ma.type = "agent"` (via `MaExtension::kind("agent")`)
  - `ma.lang = <lang>` — from `SESSION_LANG`, only if set
  - `ma.services` — iroh transport strings for inbox
  - no `ma.z` field — the z manifest reference is carried only in `.my.z` inside
    the encrypted profile

---

## Internationalisation — `src/i18n.rs` + `i18n/`

Translation strings use a lightweight subset of Fluent (FTL): `key = value`
lines, `{ $var }` substitutions, `#`-prefixed comments. No attributes or
selectors.

### Runtime API

```rust
pub async fn init(lang: &str)          // fetch + parse FTL for a BCP-47 tag
pub async fn init_from_browser()       // detect navigator.language and call init()
pub fn t(key: &str) -> String          // look up key; returns key name on miss
pub fn tf(key: &str, vars: &[(&str, &str)]) -> String  // look up with substitutions
pub fn lang() -> String                // current active language code
```

### BCP-47 normalisation

`normalize(lang)` splits on `-` / `_` and classifies each part by
capitalisation:

| Part form | Classification |
|-----------|---------------|
| all-lowercase | language subtag (e.g. `zh`, `nb`) |
| Title-case 4 letters | script subtag (e.g. `Hans`, `Latn`) |
| ALL-CAPS | region subtag (e.g. `TW`, `NO`) |

Special case: `no` → `nb`.

Returns a fallback candidate list from most- to least-specific, e.g.
`zh-Hans-TW` → `["zh-Hans-TW", "zh-Hans", "zh"]`.
The loader tries each candidate in order; falls back to `en` if none resolve.

### Language preference

- `SESSION_LANG` thread-local holds the active code for the current session.
- `.my.i18n` in `OperatorConfig` persists the preference per profile.
- On login: reads `.my.i18n`; if absent, seeds it from `navigator.language`
  and persists the config.
- Profile click on landing page: reads `.my.i18n` from the profile's config
  and calls `i18n::init()` immediately, then updates `AppState.lang` signal.
- Setting `.my.i18n: <tag>` in the terminal takes effect immediately.

### Reactivity in Leptos views

`t()` returns a plain `String` evaluated once — it is **not** reactive by
itself. To make UI text update when the language changes, read the
`AppState.lang: RwSignal<String>` signal inside a closure:

```rust
let lang = state.lang;
// In view!:
{move || { let _ = lang.get(); t("some-key") }}
```

`AppState.lang` is updated after every `i18n::init()` call via
`state.lang.set(crate::i18n::lang())`.

### FTL file conventions

- `i18n/en.ftl` is the **canonical source** — it defines every key.
- All other `i18n/*.ftl` files mirror the same key set with translated values.
- **When adding or changing any `t()` / `tf()` call**, update `en.ftl` first,
  then add/update the same key in every other `i18n/*.ftl` that exists.
  Missing keys silently fall back to the key name string — never leave gaps.
- Do not add attributes or selectors — the parser only handles `key = value`.
- Variable placeholders use Fluent syntax: `{ $varname }`.

### `lang-name` key

Every `i18n/*.ftl` file **must** contain a `lang-name` key whose value is the
language's own name for itself (autonym), e.g. `lang-name = Norsk bokmål`.
This is displayed by `.my.i18n:list` and by `t("lang-name")` in the UI.

### Adding a new language

1. Create `i18n/<code>.ftl` with all keys from `i18n/en.ftl` translated,
   including `lang-name = <autonym>` and `lang-list-header = <translated>`.
2. Rebuild (`trunk build` / `cargo check`). `build.rs` scans `i18n/*.ftl`,
   reads the `lang-name` key from each file, and regenerates `SUPPORTED_LANGS`
   automatically — no manual code change required.

`SUPPORTED_LANGS` is written to `$OUT_DIR/supported_langs.rs` and
`include!`-ed into `src/i18n.rs`. The list is kept sorted alphabetically
by language code.

### `.my.i18n!list`

Dispatch lives in `src/parser/verbs/mod.rs` at path `.my.i18n`, verb `list`.
It iterates `crate::i18n::SUPPORTED_LANGS` (auto-generated at build time)
and prints each entry as `  <code padded to 20>  <autonym>`.
The header line comes from `t("lang-list-header")`.

### BCP-47 private-use tags

Tags containing `-x-` (e.g. `art-x-lyaric`) are passed through verbatim by
`normalize()` in `src/i18n.rs` instead of being split part-by-part.
When adding such a language, use the full tag as both the filename stem
and the entry in `SUPPORTED_LANGS`.

### Notable constructed / special languages

| Code | Language | Notes |
|------|----------|---------|
| `art-x-lyaric` | Dread Talk (Rasta) | BCP-47 private-use tag for Lyaric / Rastafarian Iyaric dialect |
| `qbc` | Belter Creole | The conlang from *The Expanse* (Belter lang); ISO 639-3 code `qbc` |

---

## Lazy DID / CID traversal

In `terminal.rs`, when a `.path` lookup misses a key, the code walks
ancestor paths backward. If any ancestor leaf `is_link_value`, it calls
`spawn_local(resolve_and_traverse(link, subpath, state, cache))`.

`resolve_and_traverse`:
1. Checks `doc_cache` (RwSignal<HashMap<String, serde_json::Value>>).
2. If miss, fetches: DID → resolved through the IPNS resolver (`src/ipfs.rs`);
   CID → fetched by CID. Both follow the active gateway mode (public
   verified-fetch or a trusted Kubo gateway — see "IPFS gateway selection").
3. Parses JSON, traverses sub-path, pushes result as terminal entry.
4. Stores parsed JSON in `doc_cache` for subsequent lookups.

---

## IPFS gateway selection

Operator reads IPFS/IPNS/DID content through one of two backends, chosen at
runtime and held in `src/gateway.rs`:

| Mode | Backend | Verification |
|------|---------|--------------|
| `public` | `@helia/verified-fetch` shim (`www/ipfs.js`) | every byte verified against its CID |
| `trusted` | plain HTTP to a Kubo gateway (local or remote; default `http://localhost:8080`) | none — the configured gateway is trusted |

### Rules

- The choice is **per device, not per profile**. It lives in `localStorage`
  (`operator_ipfs_mode`, `operator_ipfs_gateway`) because the profile blob is
  itself fetched over IPFS, so the choice must exist before login. The saved
  choice is re-read for every read, so changing it in another tab takes effect
  without a reload. `local`, written by earlier releases, is accepted as the
  legacy value for `trusted`.
- The **default derives from the serving hostname**: `localhost`, `127.0.0.1`,
  `::1` → `trusted`; anything else → `public`.
- **Only an explicit choice is persisted.** The host-based default is never
  written to `localStorage`, so a fresh browser still follows its host.
- The landing-page **config tab is always visible**. Its two options are a
  required, mutually exclusive radio group, in this order: **1. `public`**,
  **2. gateway URL** with a URL field (default `http://localhost:8080`).
  Choosing a radio or editing the URL applies immediately and persists it. The
  gateway URL may be a local Kubo node or a reachable remote gateway, so readers
  without a local Kubo can still use the site.
- Trusted-gateway reads are plain HTTP (`GET <url>/ipfs/<cid>` /
  `<url>/ipns/<name>`) and are deliberately **not** CID-verified. DID documents
  are still decoded/validated/verified in `src/ipfs.rs` after fetch.
- **Fallback:** when the trusted gateway is *unreachable* (transport error or
  timeout), `gateway::mark_gateway_unavailable()` puts gateway reads on a short
  cooldown (`GATEWAY_RETRY_COOLDOWN_MS`, 30 s) and the read falls back to public;
  the next read after the cooldown re-probes the gateway. The cooldown
  deliberately expires instead of lasting for the session, so one transient
  failure cannot silently divert the whole session to upstream. The saved
  preference is untouched, and re-selecting the gateway resets the cooldown. A
  gateway that answers with a non-success status (e.g. 404) falls back for that
  read only and does not disable the gateway. Gateway reads have a
  deadline (`GATEWAY_TIMEOUT_MS`, 30 s) so a cold CID fetch has time to complete;
  a hung or misconfigured gateway must still not stall startup resolution
  indefinitely.
- **Errors name both attempts.** When the gateway was tried and the public path
  then fails too, the reported error includes the gateway failure
  (`trusted gateway <url> failed (…); public verified-fetch failed: …`). A
  gateway problem must never be surfaced only as an opaque upstream error.
- The effective backend is logged once at startup (`[gateway] IPFS backend: …`).

### Lazy verified-fetch bundle

`www/ipfs.js` (~1.3 MB) is **not** loaded eagerly. An inline script in
`index.html` defines `window.maIpfsLoad()`, which appends the module script on
first use; `src/ipfs.rs`'s `ensure_public_shim()` awaits it before any
`window.maIpfs` call, and `preload_public_shim()` warms it at startup only in
public mode. A trusted-gateway session never loads it for ordinary reads, but
login probes the public path for a newer DID document, so it may be loaded
there when that probe runs. The same inline script defines
`window.maIpfsClearCaches()`, which deletes Cache Storage without loading the
bundle; the login path calls it in every gateway mode so a stale
delegated-routing entry cannot shadow a fresh DID document.
`make js-bundle` stamps the `?v=` cache-busting hash onto the loader's `.src` in
`index.html` (there is no `<script src>` tag for `ipfs.js`).

The shim creates its own `createVerifiedFetch` instance with the gateway pair
Helia's HTTP transport recommends (`trustless-gateway.link` and
`4everland.io`), plus `gateway.pinata.cloud`, rather than verified-fetch's
single default gateway. One unavailable recursive gateway must not take down
every public read.

It also filters exactly one benign unhandled rejection:
`@helia/delegated-routing-v1-http-api-client` calls `body.cancel()` on an
already-locked routing stream when its timeout fires. The real failure still
reaches the caller through the returned promise; do not widen this filter to
other errors.

### Single funnel

All content reads go through `src/ipfs.rs`'s `fetch_bytes[_with]`,
`fetch_text[_with]`, and `JsVerifiedResolver::resolve_ipns_path`, which pick the
backend. The thin wrappers (`fetch_cid_bytes[_retrying]`, `fetch_cid_text`,
`fetch_path_bytes`, `fetch_path_text`) live in `src/http.rs`. Add new reads
there — never call `window.maIpfs` or a gateway URL directly from elsewhere.

### Adding or changing a backend

1. Backend selection lives only in `src/gateway.rs`: add a `Mode` variant, its
   `localStorage` key handling, and the serving-host default there.
2. Implement the read: a plain-HTTP helper in `src/http.rs` returning
   `Result<_, GatewayError>` (`Unreachable` = gateway gone, `Failed` = answered
   but the read failed), or a shim function in `js-src/ipfs-entry.js` (rebuild
   with `make js-bundle`).
3. Wire it into `src/ipfs.rs`'s `fetch_bytes_with`, `fetch_text_with`, and
   `resolve_ipns_path` — one branch each — keeping the public fallback and
   `ensure_public_shim()` behaviour intact.
4. Add the label strings to `i18n/en.ftl` first, then every `i18n/*.ftl`.
5. Never bypass `src/ipfs.rs`: no direct `window.maIpfs` or gateway URL calls
   from anywhere else.

---

## Security rules

**NEVER execute fetched content without an explicit eval action.**
`!edit <cid>` MUST open the editor for human review first, and `!fetch <path>`
MUST only store the fetched source.  The **Eval** editor button, argument-free
`!eval`, and `!eval <content-path>` may trigger execution; the parameterised
form is the user's explicit request to fetch, persist, and execute.  This must
never be inferred from a fetched value or bypassed.

All secret key material lives in `SecretBundle`, encrypted with the
user's passphrase. Keys are decrypted into thread-locals at login and
never written out again.

`.z.*` content is public but not DID-linked: the DID document contains no `ma.z`,
so resolving the DID and fetching the encrypted profile does not reveal the
manifest CID. It is not secret, however. The trusted runtime sees `from=did:…`
alongside each stored CID, and IPFS providers or network observers can correlate
traffic. Never store passwords, keys, or other secrets in `.z`; use `.my.*`.
An empty `.z` clears `.my.z` and prints a warning linking to
https://github.com/bahner/zscheme.

---

## Config tree conventions

`.config.*` is free-form. Known sub-trees used by the UI:

```
.config.colour.alias        hex colour for alias tokens in input
.config.colour.background   terminal background
.config.poll_interval_ms    inbox poll interval (default 500)
```

`.my.config.ma.timeout` is the maximum `.ma` publication wait in seconds
(default `120`). `.ma` prints the effective duration before publishing.

Place HUD keys:

```
.my.config.header.enabled          "true" default; trimmed, case-insensitive "true" shows the header
.my.config.presence.enabled        "true" default; same parsing controls the presence panel
.my.config.presence.placement      "right" default; right | left | bottom (anything else -> right)
.my.config.presence.name_format    "nick" default; nick | name | nick-name | name-nick
                                   also accepts "nick (name)" and "name (nick)"; unknown -> nick
```

Presence flags an actor only when `.my.aliases.*` contains an exact alias for
the child's full DID-URL, including any fragment. A bare-DID alias is not
applied to a fragment address. When an exact alias exists, the alias takes
precedence over the room-provided name and nick and is displayed as `@alias`;
`name_format` applies only to entries without an alias. With `name_format`, empty fields are shown
without parentheses, equal fields are not repeated, and two empty fields fall
back to the actor DID/DID-URL.
The header renders only the place description; the place name is used for the
browser tab title.  Presence wins its placement slot: when the visible
presence panel has the same placement as `.my.config.editor.placement`, the
editor moves to `left` for a bottom presence or `bottom` for a left/right
presence.  An invalid editor placement falls back to `bottom`.

`.my.i18n` — BCP-47 language tag for this profile (e.g. `nb`, `zh-Hans`).
Auto-seeded from `navigator.language` on first login if absent.
Changing it (`.my.i18n: sv`) takes effect immediately and persists.
Also included in the published DID document as `ma.lang`.

Transfer commands use the actor-provided ctx and parent/child handshake; Operator
does not store transfer state.

---

## Build & deploy

```sh
make dev          # trunk serve --port 8000 (hot reload)
make dist         # trunk build --release → dist/
make serve        # dist + python3 http.server on :8000
make js-bundle    # rebuild www/editor.js + www/ipfs.js from js-src/ (needs bun)
```

`www/editor.js` and `www/ipfs.js` are **generated and committed**. Edit
`js-src/*.js`, run `make js-bundle`, and commit the rebuilt bundle: the target
also re-stamps the `?v=<hash>` cache-buster in `index.html` — for `editor.js`
on its `<script src>`, and for `ipfs.js` on the inline `maIpfsLoad` loader's
`.src` (there is no `<script src>` tag for `ipfs.js`; it is fetched on demand).

---

## Key constraints

- No backend. Everything is static files + IndexedDB + iroh P2P.
- Do not duplicate logic already in `ma-core` or `ma-did`.
- Keep modules small and single-purpose. No giant files.
- **When adding or changing any user-visible string** (any `t()` / `tf()` call),
  update `i18n/en.ftl` first (canonical source), then propagate the key with a
  translated value to **every** `i18n/*.ftl` file that exists at that time.
  Never leave a key missing from any locale file — missing keys fall back to
  the key name, not to English.

---

## Inbound ACL — `.my.acl`

operator enforces a client-side inbound ACL stored at `.my.acl` in `OperatorConfig`
(a plain YAML string). It is evaluated on every poll tick before a message
is delivered to the terminal.

### ma-core integration

```rust
use ma_core::{check_cap, AclMap, CAP_INBOX};
```

Load and check:

```rust
// src/acl.rs
pub fn load_operator_acl(cfg: &OperatorConfig) -> AclMap {
    cfg.get(ACL_KEY)
        .and_then(|s| serde_norway::from_str(&s).ok())
        .unwrap_or_else(open_acl)
}

pub fn check_operator_acl(cfg: &OperatorConfig, from: &str, cap: &str) -> bool {
    check_cap(&load_operator_acl(cfg), from, cap)
}
```

`open_acl()` returns `{"*": [inbox]}` (fully open).

### Poll-loop gate

In `src/terminal.rs`, before delivering an incoming message:

```rust
if incoming.reply_to.is_none() {
    let cap = CAP_INBOX;
    if !check_operator_acl(&cfg, &incoming.from, cap) {
        // push a "blocked" system entry and continue
        continue;
    }
}
```

Replies (`reply_to.is_some()`) bypass the ACL entirely — they are matched
by message ID, not filtered by sender.

### Editing

`.my.acl!edit` opens `EditorMode::ConfigEdit { key: ACL_KEY.to_string() }`
in YAML mode. On save the value is written directly to `OperatorConfig` (not via
the document `.content` path). Takes effect on the next poll tick.

---

## Transfer protocol

Transfer commands use actor-provided ctx values and the ordinary
`:parent`/`:child` handshake. Operator stores no hold, pending, queued, or
follow-up transfer state and does not implement transfer policy. Zscheme uses
the ctx received with each event when acknowledging the actor; `:set-parent`
requests carry the target parent and optional ctx required by the actor.

