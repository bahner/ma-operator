# operator — you're the Operator and this is your tool

You are browsing the web right now with an identity that belongs to someone else.
Your browser vendor, your platform, your search engine — they all know who you are,
and you have no key to any of it.

**operator** gives you your own cryptographic identity, right in your browser tab,
with no account, no server, and no one in the middle.
Think of it as owning a small piece of the internet — one that is *yours*,
that you can pack up and take with you, and that no one can take away.

---

## What is it, really?

operator is a messaging workstation — a bit like those old text-based MUD games,
but instead of slaying dragons, you are talking to other identities on the
[間 (ma) network](https://docs.rs/ma-core).

You type commands into a prompt at the bottom of the screen.
Replies appear above. Your identity, your messages, and your documents
are stored locally in your browser (IndexedDB), encrypted with your passphrase.
Nothing leaves your machine without your permission.

---

## Getting started

You will need [Rust](https://rustup.rs), [Trunk](https://trunkrs.dev),
and the WASM target:

```sh
rustup target add wasm32-unknown-unknown
cargo install trunk
```

Then:

```sh
git clone <this repo>
cd ma-agent
make dev          # opens on http://localhost:8088
```

Or just open [https://operator.bahner.com/](https://operator.bahner.com/)
— a live build is hosted there.
You can also open the latest IPFS build directly in a compatible browser
(Brave works out of the box).

---

## Your first identity

When you open operator for the first time you will see a landing page.
Pick a username — this is just a local label, not a handle visible to anyone else.
Choose a strong passphrase. Click **Create**.

Four cryptographic keys are generated in your browser and locked with your passphrase.
Together they form your *secret bundle*. Lose the passphrase, lose the identity —
there is no recovery. Export the bundle to a file somewhere safe.

You can import that file on any other device or browser to restore your identity.
Different browser tabs can hold different identities — useful for testing.

---

## The terminal

Once you are logged in you are looking at the terminal.
There is a text field at the bottom and a scrolling output area above.
Type `.help` and press Enter to see what is available.

Everything revolves around three ideas:

| Syntax | What it does |
|--------|-------------|
| `.path` | Read a value or list a subtree |
| `.path: value` | Set a value |
| `.path:verb [args]` | Run an action |

Your data lives under `.my.*`:

```
.my.identity.did          your public DID — share this freely
.my.aliases               short names for long DIDs
.my.inbox                 incoming messages
.my.doc                   your notes and drafts
.my.config                appearance and behaviour settings
```

---

## Sending a message

You need someone to talk to. Give them your DID (`.my.identity.did`),
get theirs, and save it as an alias:

```
.my.aliases.alice: did:ma:Qm...
```

Aliases may store either a DID or a DID-URL with a fragment:

```
.my.aliases.home: did:ma:Qm...#room
```

Now sending is simple:

```
@alice Hello!
```

That sends an encrypted message directly to Alice over a
peer-to-peer connection —
no email server, no platform.

To send an RPC (a verb, not just text):

```
@alice:ping
```

To target a specific entity fragment while still using an alias:

```
@alice#fortune:fortune
```

Appending a fragment is only valid when the alias stores a DID. If an alias
already stores a DID-URL, use the alias directly.

---

## Your inbox

When messages arrive a counter appears in the output.
Browse them:

```
.my.inbox              list all messages
.my.inbox.3            read message 3
.my.inbox.3!reply      open the editor to write a reply
.my.inbox.3!reply Hi!  reply immediately, no editor
.my.inbox.3:           delete message 3
```

Messages from known identities support lazy traversal — if message 3 came from
someone whose DID document is published on IPFS, you can look up fields from it:

```
.my.inbox.3.sender.service
```

---

## Documents and notes

operator has a built-in text editor (CodeMirror 6) for writing and storing notes.
Documents are stored in your local config tree and survive browser restarts:

```
.my.doc.notes!edit          open the editor
.my.doc.notes!eval          run the document as terminal commands
.my.doc.notes!fetch <cid>   import a document from IPFS by CID
```

`!eval` has one evaluation context: the document is run exactly as if you had
typed (or pasted) it on the command line — every line goes through the ordinary
input path, including multi-line Scheme forms (buffered until balanced) and
`.batch!sync` / `.batch!async` / `.batch` if you use them. Batch steps also run
`(...)` expansion, so defines and interpolation work inside a batch just like on
an ordinary line. Inside a command line a bare identifier is literal text; to
use a Scheme variable's value, splice it — e.g. `(begin VAR)` or a zero-arg
lambda:

```
(define KINDS_CID '/ipfs/bafy…)
@ma/kinds: (begin KINDS_CID)
```

---

## Privacy and keys

Your passphrase never leaves your device. Your secret bundle is encrypted
at rest in IndexedDB. The private keys are decrypted only for the duration
of your session and are never written back to storage in plaintext.

All messages are end-to-end encrypted using X25519 key agreement.
The operator app itself is static HTML + WebAssembly — there is no server that
could log your traffic even if it wanted to.

---

## Publishing your identity

Your DID (`did:ma:…`) is a key, not a URL. For anyone to send you a message
they need to resolve it — fetch your public keys and your iroh endpoint from
IPFS. That means your *DID document* must be published to IPFS at least once,
and refreshed whenever your endpoint changes.

You need access to two services:

1. **IPFS Desktop** — installs a local [Kubo](https://docs.ipfs.tech/install/ipfs-desktop/)
   node that stores and serves content on IPFS.
   Download from [https://docs.ipfs.tech/install/ipfs-desktop/](https://docs.ipfs.tech/install/ipfs-desktop/).
   *(Brave no longer bundles Kubo, so this is the easiest path.)*

1. **`ma`** — a trusted 間 runtime daemon that handles publish requests on
   your behalf. It may run locally or elsewhere.
   Source and releases: [github.com/bahner/ma-runtime](https://github.com/bahner/ma-runtime).

### ma-space

Select a trusted runtime by DID:

```
.ma: did:ma:trustedruntime
```

To claim a local runtime explicitly, give its `host:port` socket:

```
.ma!claim 127.0.0.1:5004
```

When the operator page itself is served from `http://localhost` or
`http://127.0.0.1`, login makes a silent best-effort claim against the same
origin (including its port) and reports only a successful claim. Any other
origin never probes localhost.

Publish your `.z` manifest, encrypted profile, and DID document through the
selected runtime with:

```
.ma
```

Running `.ma` publishes your `.z.*` script collection and its DAG-CBOR manifest
automatically, then stores the new manifest CID in `.my.z` before serialising the
profile. The DID document links only the encrypted profile (`ma.profile`); the z
manifest reference lives exclusively in `.my.z` inside that encrypted profile.
The selected runtime is included as `ma.ma`, so another browser can recover the
correct per-identity runtime before login.

The final `間` output is a completion receipt: local profile metadata has been
persisted, every IPFS store request has succeeded, and the DID document has
been resolved back with the new `ma.profile` link. Any failure in that sequence
is reported instead of printing `間`.

### What is ma-space?

ma-space is where your operator identity becomes reachable. The local `ma` daemon
is the bridge between your browser identity and the wider ma network. The name
is the kanji for the project itself (間, *ma*, meaning interval or space).

Once your identity is published, you can enter the room through your runtime:

```
.enter @ma
```

Running `.enter` again toggles room focus off without logging you out or
changing your identity. Run `.enter` once more to return to the saved context.

## Scheme startup convention

`.z.*` is Operator's explicitly publishable script collection and is still
stored publicly on IPFS. Do not store passwords, keys, or other secrets there.
`.my.*` remains private profile state: the encrypted profile stores only `.my.z`,
the selected z manifest reference, and identity publication does not repeat that
reference in the DID document.

- `.z!publish <publisher>` publishes the direct `.z.*` source leaves and their
   DAG-CBOR manifest, then stores its reference in `.my.z`. It remains available
   for explicit public sharing.
- `.ma` publishes the `.z.*` sources and their DAG-CBOR manifest automatically,
   so you do not need to run `.z!publish` yourself. It writes the manifest CID to
   `.my.z` before serialising the profile.
- On login Operator restores and decrypts the encrypted profile first, reads
   `.my.z`, then lazily fetches the manifest and replaces `.z.*`. Local `.z.*`
   sources survive that merge; they are only replaced once the selected manifest
   has been fetched and validated.
- The DID document lookup queries both the configured trusted gateway and the
   public verified-fetch path and keeps the newer `updatedAt`. A gateway's IPNS
   record can lag (or miss) a record published through another runtime, so the
   restored profile no longer depends on which origin served the operator.
- If the profile has to be restored from the local cache, Operator republishes
   it through the trusted runtime after connecting, restoring the DID document
   and IPNS record. Set `.my.identity.auto-publish` to `false` to disable this.
- If the resolved DID document's `updatedAt` predates the local
   `.my.profile.published_at`, IPNS is lagging (or the final DID publish
   failed): the local profile is kept instead of being overwritten by the older
   remote copy.
- If `.my.z` is absent, an explicit `?z=<manifest-cid>` is the only onboarding
   fallback; there is no DID-document `ma.z` fallback. The manifest is fetched
   whether or not the trusted runtime answers; only the `.z.scheme` source is
   queued (as ordinary input lines) and waits for a ready runtime.
- Operator fetches the selected manifest and atomically replaces `.z.*` only after
   every entry is valid. The manifest must contain a non-empty `scheme` source.
- An empty `.z` clears `.my.z` and prints a warning. A profile cannot work
   without a zscheme source; see https://github.com/bahner/zscheme.
- Before room entry, Operator queues `.z.scheme`'s lines once when that source
   exists.
- There is no automatic `.z.avatar` execution and no special parser mode for
   `.z.scheme`; it is treated as ordinary input lines, the same path as `!eval`.

The z content remains publicly retrievable by anyone who learns the manifest CID.
Omitting `ma.z` from the DID document means a party who can only resolve the DID
and fetch the encrypted profile cannot see the manifest CID. However, the trusted
runtime sees `from=did:…` alongside each stored CID, and IPFS providers or network
observers can correlate traffic. `.z` is therefore not a secret store: never put
passwords, keys, or other secrets in `.z`; keep them in `.my.*`.

A `z=` link author is asking a new user to execute code with access to that
user's local Operator state. Only use bootstrap links from a source you trust. The
parameter may be combined with `ma=` and `enter=` for complete onboarding, but
it can also be used independently. An invalid seed reports an error without
blocking login, runtime connection, or room entry.

This keeps startup customisation explicit and user-owned. If you want layered
startup scripts, compose them directly in `.z.scheme`, for example:

```text
.z.stdlib!eval
.z.irc!eval
.z.avatar!eval
```

---

## Status

operator is early-stage but usable. These things work today:

- Create, export, and import identities
- Send and receive encrypted messages and RPC verbs
- Full inbox with reply, open, and delete
- Local documents with a code editor
- Peer-to-peer transport via [iroh QUIC](https://github.com/n0-computer/iroh)
- Focus mode for runtime worlds via `.enter @runtime` / `.enter`
- Everything persists across browser restarts

Coming soon: alias colour rendering in the input field and a publish workflow
for pushing documents to IPFS.

---

## Building and publishing

```sh
make dev        # hot-reload dev server on :8088
make dist       # production build → dist/
make serve      # serve dist/ with Python on :8000
make publish    # publish to IPFS, prints CID
make cid        # print the last published CID
```

---

## Inbound ACL

You can gate who is allowed to deliver messages to your operator session.
The ACL lives at `.my.acl` and is a standard `AclMap` YAML string
(same format used everywhere in the ma protocol — see
[ma-runtime-v1 §15](../ma-spec/runtime/ma-runtime-v1.md)).

Edit it in the built-in YAML editor:

```
.my.acl:edit
```

The ACL is evaluated for every incoming message before it is delivered
to the terminal. Two capabilities apply:

| Capability | Guards |
|------------|--------|
| `inbox` | Messages via `/ma/inbox/0.0.1` |
| `rpc` | Unsolicited RPC calls via `/ma/rpc/0.0.1` |

Replies to your own outgoing messages bypass the ACL — they are matched
by `reply_to` message ID, not by sender.

If `.my.acl` is absent, access is fully open (`"*": [inbox, rpc]`).

Examples:

```yaml
# Block a specific sender, allow everyone else
"*":           [inbox, rpc]
"did:ma:spam": null
```

```yaml
# Allow only known contacts
"did:ma:alice": [inbox, rpc]
"did:ma:bob":   [inbox]
```

---

## Philosophy

operator is deliberately small. It does not try to be a platform.
It is a tool for people who want to own their own digital identity and
communicate without asking anyone's permission.

The underlying protocol ([ma-core](https://docs.rs/ma-core),
[ma-spec](../ma-spec)) is open and extensible.
operator is just one workstation on top of it.

## Licence

Copyright © 2026 Lars Bahner.

`operator` is licensed under the [GNU Affero General Public License, version 3
only](https://www.gnu.org/licenses/agpl-3.0.html) (AGPL-3.0-only). See
[LICENSE](LICENSE).

The Wasm bundle is conveyed to the browser, so a modified version must be
licensed under the AGPL and shipped with its source; section 13 extends the
same obligation to network use.

Third-party components bundled into `www/` keep their own licences; see
[THIRD_PARTY.md](THIRD_PARTY.md).

Contributions are accepted under the [Contributor Licence Agreement](CLA.md);
see [CONTRIBUTING.md](CONTRIBUTING.md).
