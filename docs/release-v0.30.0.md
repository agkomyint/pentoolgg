# Pentool v0.30.0

Performance release, CPU only, no GPU: exports that used to die on the
compositing budget now succeed at full scale, and a new opt-in fallback
covers the rest. Plus an in-CLI agent skill. No format change, no default
behavior change, no new dependencies (net removal: the extension system
and its `wasmi` runtime are gone).

## Fixed

- **`export --allow-scale-fallback`:** on a pixel-budget failure, the
  export retries at halved scales (max 3 halvings, floor 0.1,
  deterministic) instead of failing. The receipt always reports
  `requested_scale` and `used_scale`. Default behavior is unchanged:
  without the flag, over-budget exports still fail loudly and write
  nothing. PSD and PDF refuse the flag with `[unsupported-capability]`
  (their paths keep failing loudly; follow-up work).
- **Honest compositing budgets for effects:** the byte-path compositor
  charged every effect a flat 32x temp-surface multiple. Charges are now
  per-kind, counted from the real allocations: blur/shadow/glow 32,
  stroke/gradient-overlay 16, color-overlay 4, unknown 32. Overlay-heavy
  documents that failed at scale 2 now export at full scale, byte for
  byte identical to before for everything that already worked.
- **Node-sized gradient-overlay regions:** gradient overlays were
  composited over the full canvas per node (~500x wasted work on
  overlay stacks). Regions are now the node's content bounds, with the
  persisted effect origin shifted by the crop origin so page-absolute
  gradients evaluate identically. Proven by byte-identical renders
  across gradient fixtures, persisted-origin, and rotated-group cases.

## Removed

- **Extension system (`extension`):** the sandboxed wasm extension host,
  its CLI, tests, and the `wasmi` runtime dependency are removed. The
  binary is smaller and builds fewer crates (335 -> 249 since v0.28.0,
  including the v0.29.0 removals).

## Added

- **`pentool skill`:** prints the embedded agent skill guide
  (`skills/pentool-cli/SKILL.md`, new), so any holder of the binary can
  bootstrap an AI assistant without the repository. A regression test
  pins its key sections.

## Not included

- GPU rendering (the `gpu` feature is untouched; the in-tree resolver is
  a byte-identical memcpy check, not a rasterizer).
- Changing the default export behavior to silent downscaling: loud
  failure stays the default; the fallback is explicitly opt-in.
- Tiling the compositor core or touching the float (working-space)
  effect path.

## Compatibility

New additive CLI surface only: `--allow-scale-fallback` (+
`requested_scale`/`used_scale` in the export receipt when it is used)
and the `skill` command. Existing flags, JSON shapes, `.pen` files, and
rendered bytes are unchanged: the full suite (1070 tests) passes with
zero golden diffs.
