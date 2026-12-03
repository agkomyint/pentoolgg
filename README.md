# Pentool

![Pentool logo](examples/pentoolgg-logo.png)

**An open-source vector editor for people and AI agents. One binary, one editable file.**

Create and edit artwork from the command line with the same Rust engine and
readable `.pen` JSON documents throughout. Export to PNG, SVG, PDF, or PSD.

Pentool runs locally on **Windows, Linux, and Apple Silicon macOS** as a
headless CLI. No Node.js service, database, account, browser, or network is
required: everything works offline.

[Download](https://github.com/agkomyint/pentoolgg/releases/latest) ·
[Documentation](docs/README.md) ·
[What's new in v0.29.0](https://github.com/agkomyint/pentoolgg/releases/tag/v0.29.0) ·
[Report a bug](https://github.com/agkomyint/pentoolgg/issues)

## Get started

### 1. Install

**macOS / Linux**

```sh
curl -LsSf https://pentool.space/install.sh | sh
```

**Windows PowerShell**

```powershell
irm https://pentool.space/install.ps1 | iex
```

The installer verifies the download's SHA-256 checksum and adds Pentool to your
user `PATH`. Restart your terminal after your first installation.

Prefer a manual download? Get an archive from [GitHub Releases](https://github.com/agkomyint/pentoolgg/releases/latest).
For a specific version or install folder, see [installation options](docs/README.md#installation-options).

### 2. Create from the command line

Make a document, add editable text, and export it:

```sh
pentool new hello.pen --width 1080 --height 1080
pentool text hello.pen put title --layer layer-1 --content "Hello, Pentool" --x 80 --y 220 --size 96
pentool export hello.pen hello.png
```

Use `pentool --help` to browse commands and `pentool <command> --help` for details.
For automation, start with [object discovery, safe edits, and previews](docs/guide-agents.md).

Generate images with any external image model, then place and edit them with
`pentool image add`, `pentool raster`, and `pentool export`.

## What can I make?

- **Vector artwork:** paths, shapes, editable text, layers, groups, and multiple pages.
- **Image compositions:** placed images, non-destructive adjustments, masks, and raster painting.
- **Reusable designs:** assets, components, design tokens, brand kits, and templates.
- **Larger projects:** page layouts, photography catalogs, 3D product mockups, and packaging previews.
- **3D scenes:** see [docs/scene3d-v1.md](docs/scene3d-v1.md) and `pentool scene3d --help`.
- **Review:** comment threads and review states kept beside the document.

Advanced workflows have their own format requirements and limits. Find the relevant
[guide](docs/README.md#guides) before starting.

![Vector eye artwork made with Pentool](examples/eye.png)

More artwork and scripts live in [examples/](examples/). Render the editable
example with `pentool export examples/eye.pen eye.png`.

## New in v0.29.0: lean headless CLI

v0.29.0 is a slimming release: the browser Studio (`serve`), networked
collaboration (`collab`, `stats`), built-in AI providers (`ai`), package
registry (`package`, `registry`, `lock`), and the HTTP/TLS stack are removed.
The binary is ~30% smaller and fully offline. Generate images externally and
bring them in with `pentool image add`. See
[release notes](docs/release-v0.29.0.md).

## New in v0.27.0: select, cut out and crop

Select a subject with a box, polygon or an improved magic wand, snap it to image
edges and cut it into a new transparent layer from the CLI:
`pentool raster DOC cutout PHOTO --id car --box 120 140 400 190 --refine 25`.
See [Selecting and cutting out](docs/selecting-and-cutting-out.md).

## Reports from data (v0.28.0)

Build a cited, charted report from a JSON spec and CSV/TSV/JSON files:
`pentool report build spec.json --out report.pen`. Blocks cite sources by id,
citations are numbered, and a Sources page is generated. See
[Reports](docs/reports.md); `pentool report example` prints a runnable spec.

## Learn more

| I want to… | Start here |
| --- | --- |
| Build a cited data report from CSV and other sources | [Reports](docs/reports.md) |
| Learn drawing, text, and page commands | [Drawing guide](docs/guide-drawing.md) |
| Automate edits or call the rendering API | [Agent and CLI guide](docs/guide-agents.md) |
| Work with images, photographs, or brushes | [Image and painting guide](docs/guide-images-and-paint.md) |
| Explore layout, print, or mockups | [All documentation](docs/README.md) |
| Understand the file format | [Document formats](docs/README.md#file-formats-and-protocols) |
| Build or contribute | [Contributor guide](AGENTS.md) |

Build the native binary from a repository checkout with `cargo install --path .`.

## License

Dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.
Bundled fonts use the [SIL Open Font License](assets/fonts/OFL.txt);
see [font attribution](assets/fonts/README.md).
