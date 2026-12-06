# Third-party components

`operator` itself is licensed under AGPL-3.0-only (see [LICENSE](LICENSE)). The
components below are separate works with their own licences. They are bundled
into the generated files in `www/` by `make js-bundle`.

## Editor — `www/editor.js`

Built from `js-src/editor-entry.js` with:

| Package | Licence |
|---------|---------|
| `@codemirror/commands` | MIT |
| `@codemirror/lang-markdown` | MIT |
| `@codemirror/language` | MIT |
| `@codemirror/legacy-modes` | MIT |
| `@codemirror/state` | MIT |
| `@codemirror/view` | MIT |
| `@lezer/highlight` | MIT |

## IPFS reads — `www/ipfs.js`

Built from `js-src/ipfs-entry.js` with `@helia/verified-fetch`, which is
licensed `Apache-2.0 OR MIT`, and its transitive dependencies.

## Transitive dependencies

The generated bundles include transitive dependencies. `bun.lock` is the
authoritative list of versions; each package states its own licence in its
`package.json`. Run `make js-bundle` to rebuild the bundles from those pinned
versions.

## Audio

`www/hh.ogg` is in the public domain; see
[ACKNOWLEDGMENTS.md](ACKNOWLEDGMENTS.md).
