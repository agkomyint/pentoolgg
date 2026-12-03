# Pentool v0.29.0

Headless slimming release: the browser Studio, networked collaboration,
built-in AI providers, the package registry, and the HTTP/TLS stack are
removed. What remains is a fully offline CLI around the same engine and
`.pen` documents. The binary is about 30% smaller than v0.28.0 and builds
without `axum`, `reqwest`, `hyper`, `h2`, `rustls`, `tokio` (binary),
`futures-util`, or `url`.

## Removed

- **`serve`:** the browser editor, JSON API, and embedded Studio bundle
  (`src/server.rs`, `web/studio.html`) are gone. There is no default
  command anymore: run `pentool --help` and pass a subcommand.
- **`collab` and `stats`:** the operation-log CLI (`init`, `log`, `replay`,
  `verify`, `strip`, tokens, peers, sync, presence, join) and the
  contribution statistics are gone, with the `--actor-*` global flags.
  The local log already stored in documents is untouched and still read by
  transactions; there is just no CLI to inspect it.
- **`ai`:** the optional BYOK image-model commands are gone. Generate
  images with any external model, then `pentool image add` and edit them
  with `image`, `raster`, and `export` as before.
- **`package`, `registry`, and `lock`:** the deterministic-package CLI is
  gone. Filesystem registries still resolve through the core for tests
  and libraries; HTTP(S) registries are refused with
  `[unsupported-capability]`.
- **`scene3d-cache`:** the loopback-server cache client is gone with the
  server it talked to.
- **HTTP/TLS:** `reqwest` (blocking), URL parsing, and the redirect
  machinery are removed from both crates. The binary makes no network
  calls.

## Kept

- Everything else: drawing, text, pages, layers, groups, batch, fills,
  effects, clips, masks, adjustments, raster paint, images, RAW/DNG
  photography, layout/IDML/EPUB, 3D scenes, mockups, packaging, reports,
  books, design tokens, assets, libraries, instances, extensions,
  history/undo/redo, `tree`/`search`/`preview`/`export`, `session --jsonl`,
  `watch`, and `benchmark`.
- `.pen` versions 1 through 12, migration paths, JSON shapes, and exit
  codes are unchanged. No format change in this release.

## Compatibility

This is a breaking CLI release (acceptable below 1.0 as a minor):
`serve`, `collab`, `stats`, `ai`, `package`, `registry`, `lock`,
`scene3d-cache`, `--actor-kind/--actor-id/--actor-name/--directed-by`,
and `PENTOOL_AI*`/`PENTOOL_COLLAB_TOKEN` handling are gone. Scripts that
call them fail with `unrecognized subcommand`. Everything else behaves
as in v0.28.0.
