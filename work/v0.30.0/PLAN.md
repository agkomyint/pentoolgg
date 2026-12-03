# v0.30.0 performance release — plan (CPU only, no GPU)

Status: planning. Nothing here is claimed done. Verified results go in
`DONE.md` in this folder, and only after the check passes on this machine.

## Problem

Exports fail instead of degrading: a full-page blur (1000x560, radius 40)
fails at `--scale 2`, and ~20 small `gradient-overlay` effects fail at
scale 2, with `[limit-exceeded] compositing exceeds temporary surface or
pixel-work budget`. Docs (`docs/performance.md`) state the policy plainly:
"Large requests fail instead of degrading output." Photo-heavy and
effect-heavy design documents hit this first, at export time, with the only
remedy being "make your artwork smaller."

## Goal

Large, legitimate documents export reliably at requested scales on CPU,
with bounded memory and byte-identical output for everything that already
worked. No GPU (`gpu` Cargo feature stays optional and untouched).

## Scope (proposed)

1. **Deterministic adaptive export (opt-in).** New explicit flag
   `export --allow-scale-fallback`: on budget failure, retry at halved
   scales (bounded retries, deterministic), and always report
   `requested_scale` vs `used_scale` in the fidelity JSON. Default stays
   fail-loud, so current behavior is unchanged unless asked.
2. **Reproduce-first regression coverage.** Fixtures that fail today
   (full-page blur at scale 2; gradient-overlay stack at scale 2) become
   tests that assert the exact current failure; after the fix they assert
   successful export + identical goldens for the previously-working scales.
3. **Benchmark evidence.** Extend the composite/export benchmark matrix
   with scale steps and peak-memory reporting; record numbers in DONE.md.
4. **In-CLI agent skill.** New `pentool skill` command printing the
   embedded `skills/pentool-cli/SKILL.md`, so any holder of the binary
   can bootstrap an AI assistant. Single source of truth stays the
   SKILL.md file (`include_str!`); regression test pins its key markers.
5. **Per-kind effect budget factors.** Replace the flat 32x temp/work
   charge in the byte-path effect compositor with calibrated per-kind
   factors (blur family 32, stroke/gradient-overlay 16, color-overlay 4,
   unknown 32). Blur-family protection unchanged; overlay-heavy docs
   export at full scale instead of failing on fiction.
6. **Follow-up (not this release): region-aware gradient bounds.** The
   `effects::region()` full-surface punt for gradient-overlay makes work
   scale with canvas instead of node (~500x waste on overlay stacks).
   Fixing it needs origin-shifted fill construction plus golden
   byte-proof across fixtures; attempting it blind risks pixels.

## Invariants (must hold)

- Deterministic CPU renderer stays normative; no golden byte changes.
- Same input + same flags = same bytes, including fallback choices.
- No new `.pen` fields, no format change, no CLI flag repurposing.
- Default export behavior unchanged (fail-loud) unless the new flag is passed.
- `cargo fmt --check`, `clippy --all-targets -- -D warnings`, full test suite green.

## Explicitly out

- GPU rendering, wgpu changes, new effects, new blend modes.
- Tiling the compositor core (revisit only if profiling proves the
  fallback insufficient; composite.rs is ~3000 lines and goldens are at stake).
- Changing default export behavior to silent degrade.
- Server/Studio work (removed in v0.29.0).

## Decision log

- CPU only per maintainer direction; `gpu` feature untouched.
- Opt-in flag (not default fallback): preserves released fail-loud behavior.
