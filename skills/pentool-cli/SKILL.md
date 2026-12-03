---
name: pentool-cli
description: Vector editing with the pentool CLI — versioned .pen documents, drawing shapes/paths/text, image and raster compositing, gradients, effects, batch edits, previews, and PNG/SVG/PDF export. Use when the task involves pentool, .pen files, programmatic illustration, image composition, or deterministic asset rendering for AI pipelines.
---

# pentool CLI agent skill

Single-binary, headless, fully offline vector editor. Every mutating command
is one atomic transaction: it validates in memory, writes atomically,
records history, and prints a JSON receipt with
`revision_before`/`revision_after`. A failed command leaves the file
byte-for-byte unchanged.

## Mental model

Document > pages > layers > nodes (rect, ellipse, path, text, group,
image, raster, fill, ...). Draw order is back-to-front. **Use explicit,
unique IDs everywhere.** Mutations need exact layer and object IDs —
discover them with `tree`/`search`, never guess.

## Golden loop

```sh
pentool new art.pen --width 1200 --height 675 --background "#0f172a" --name "Scene"
pentool migrate art.pen --target 6      # required before fill/effect/clip/mask
pentool shape art.pen rect r1 --layer layer-1 --x 10 --y 10 --width 100 --height 50 --fill "#336699"
pentool export art.pen art.png          # .svg / .pdf / .psd by extension
```

## Command shapes (argument order matters)

File-first commands (`COMMAND FILE ...`):

```sh
pentool shape art.pen rect r1 --layer layer-1 --x 0 --y 0 --width 100 --height 50 --fill "#336699"
pentool shape art.pen circle c1 --layer layer-1 --cx 200 --cy 100 --radius 40 --fill "#b8f34a"
pentool text-box art.pen title --layer layer-1 --content "Hello" --x 40 --y 40 --width 300 --height 50 --size 28
pentool image add art.pen img1 --file pic.png --layer layer-1 --x 0 --y 0 --width 200 --height 100 --embed
pentool raster art.pen add paint1 --width 200 --height 100 --layer layer-1
pentool raster art.pen stroke paint1 --samples '[[30,30],[150,70]]' --color '#FF0000'
pentool batch art.pen ops.json --upsert     # file, @file, - (stdin), or inline JSON array
pentool tree art.pen --kind text --layer layer-1 --limit 20
pentool search art.pen "headline" --kind text
pentool font art.pen add --file MyFont.ttf myfont
```

Operation-first commands (`COMMAND OP FILE ID ...`):

```sh
pentool fill add art.pen g1 --layer layer-1 --x 0 --y 0 --width 600 --height 400 --kind linear --params '{"x1":0,"y1":0,"x2":0,"y2":400,"stops":[{"position":0,"color":"#ffd166"},{"position":1,"color":"#e63946"}]}'
pentool clip add art.pen g1 --base r1
pentool effect add art.pen r1 fx1 --kind drop-shadow --params '{"x":2,"y":2,"blur":4,"color":"#000000"}'
```

Subcommand-first commands (`COMMAND FILE SUBCOMMAND ...` / `COMMAND SUBCOMMAND ...`):

```sh
pentool object art.pen set t1 --layer layer-1 --content "New"
pentool group art.pen create grp1 --layer layer-1 --children r1,r2
pentool text art.pen put t1 --layer layer-1 --content "Hi" --x 10 --y 10
pentool session --jsonl        # stdin: ["tree","a.pen"] or {"id":1,"args":[...]}
pentool export art.pen art.png --scale 2
pentool export art.pen art.png --scale 2 --allow-scale-fallback
pentool preview art.pen --max-size 512 --focus badge
pentool history art.pen        # plus undo / redo / restore --revision REV
```

## Gotchas that burn agents

- Closed paths get a dark outline unless `--stroke none --width 0`.
- Circles use `--cx --cy --radius`; rects use `--x --y --width --height`.
- `shape --fill` takes solid colors only. For gradients: create the shape,
  add a `fill` node AFTER it (same `--x/--y/--width/--height` footprint),
  then `clip add FILL --base SHAPE`.
- `gradient-overlay` effect coordinates are page-absolute, not node-local.
- `batch` op for shapes uses key `"shape"`, not `"kind"`; re-running needs `--upsert`.
- `object set` and friends require `--layer`. A repeat that changes nothing
  reports `"changed": false` and writes no history entry.
- `text-box` overflow is reported (`lines`, `overflowed`) — check it instead
  of assuming the text fit.
- Every write re-saves pretty JSON: run `format FILE --compact` to shrink
  2-3x. External refs (`--external`, document-relative paths) keep blobs
  out; `--embed` (images, fonts, DNGs up to 128 MiB) base64-packs at ~1.33x.

## Safe automation

- Plan first: `--dry-run` uses the same planner as the commit.
- Guard races: `--if-revision REV` (`info --revision` gives the current one).
- Iterate fast: `session --jsonl` runs many commands in one process;
  `--preview` renders the changed page inline; `--compare before|REV|FILE`
  diffs pixels with `changed_pixels` / `changed_bbox` plus a diff image;
  `--annotate` labels IDs and bounds on the preview only.
- React to others: `watch DOC [--once --timeout-ms N]` prints one JSON line
  per change with added/changed/removed object IDs.

## Errors

Plain text, or one JSON object on stderr with `--json` (exit 2). Stable
bracketed codes: `[invalid-input]`, `[missing-resource]`, `[conflict]`,
`[limit-exceeded]`, `[unsupported-capability]`, `[unsafe-path]`,
`[locked-node]`, `[invalid-clipping]`. Parse the message text.

## Export budgets

Large blurred/glowing pages can exceed the compositing pixel-work budget at
high scale. Default stays loud (`[limit-exceeded]`, no file written).
Opt in to deterministic halved-scale retries with
`export ... --allow-scale-fallback`; the receipt then carries
`requested_scale` and `used_scale`. PSD/PDF refuse the flag with
`[unsupported-capability]`.
