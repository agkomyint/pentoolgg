//! Export flag validation at the CLI level.
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

struct Workspace(PathBuf);
impl Workspace {
    fn new(label: &str) -> Self {
        let dir = std::env::temp_dir().join(format!(
            "pentool-export-{label}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }
    fn path(&self, name: &str) -> String {
        self.0.join(name).to_string_lossy().into_owned()
    }
}
impl Drop for Workspace {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_pentool"))
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn export_rejects_page_combined_with_all_pages() {
    let ws = Workspace::new("flag-conflict");
    let doc = ws.path("multi.pen");
    fs::copy("examples/multipage-ai-chat.pen", &doc).unwrap();
    let out = ws.path("out");
    let result = run(&[
        "export",
        &doc,
        &out,
        "--page",
        "mobile",
        "--all-pages",
        "--format",
        "png",
    ]);
    assert!(
        !result.status.success(),
        "--page with --all-pages should fail"
    );
    let message = format!(
        "{}{}",
        String::from_utf8_lossy(&result.stderr),
        String::from_utf8_lossy(&result.stdout)
    );
    assert!(
        message.contains("--page cannot be combined with --all-pages"),
        "unexpected error: {message}"
    );
}

#[test]
fn scale_fallback_is_opt_in_and_reported() {
    // A full-page blur exceeds the compositing pixel-work budget at scale 2.
    // Default behavior stays loud; --allow-scale-fallback degrades
    // deterministically and reports both scales.
    let ws = Workspace::new("fallback");
    let doc = ws.path("blur.pen");
    assert!(run(&["new", &doc, "--width", "1000", "--height", "560"])
        .status
        .success());
    assert!(run(&["migrate", &doc, "--target", "6"]).status.success());
    assert!(run(&[
        "shape", &doc, "rect", "bg", "--layer", "layer-1", "--x", "0", "--y", "0", "--width",
        "1000", "--height", "560", "--fill", "#808080",
    ])
    .status
    .success());
    assert!(run(&[
        "effect",
        "add",
        &doc,
        "bg",
        "fx1",
        "--kind",
        "blur",
        "--params",
        "{\"radius\":40}",
    ])
    .status
    .success());

    // Without the flag the export still fails loudly and writes nothing.
    let plain = ws.path("plain.png");
    let failed = run(&["export", &doc, &plain, "--scale", "2"]);
    assert!(!failed.status.success(), "over-budget export must fail");
    assert!(
        String::from_utf8_lossy(&failed.stderr).contains("[limit-exceeded]"),
        "unexpected error: {}",
        String::from_utf8_lossy(&failed.stderr)
    );
    assert!(!ws.0.join("plain.png").exists());

    // With the flag it succeeds at scale 1 and says so in the receipt.
    let out = ws.path("fallback.png");
    let done = run(&[
        "export",
        &doc,
        &out,
        "--scale",
        "2",
        "--allow-scale-fallback",
    ]);
    assert!(
        done.status.success(),
        "fallback export must succeed: {}",
        String::from_utf8_lossy(&done.stderr)
    );
    let receipt: serde_json::Value = serde_json::from_slice(&done.stdout).unwrap();
    assert_eq!(receipt["requested_scale"], 2.0, "{receipt}");
    assert_eq!(receipt["used_scale"], 1.0, "{receipt}");
    let bytes = fs::read(&out).unwrap();
    assert_eq!(&bytes[1..4], b"PNG");
    let width = u32::from_be_bytes(bytes[16..20].try_into().unwrap());
    let height = u32::from_be_bytes(bytes[20..24].try_into().unwrap());
    assert_eq!((width, height), (1000, 560), "fallback renders canvas size");

    // The flag is refused where fallback is not implemented (PDF/PSD).
    let pdf = run(&["export", &doc, &ws.path("o.pdf"), "--allow-scale-fallback"]);
    assert!(!pdf.status.success());
    assert!(
        String::from_utf8_lossy(&pdf.stderr).contains("[unsupported-capability]"),
        "unexpected error: {}",
        String::from_utf8_lossy(&pdf.stderr)
    );
}

#[test]
fn calibrated_overlay_budgets_export_at_full_scale() {
    // Twenty gradient overlays used to exceed the cumulative pixel-work
    // budget at scale 2: full-canvas effect regions times the flat 32x
    // charge. Node-sized regions plus per-kind charges fit the same
    // document with headroom.
    let ws = Workspace::new("overlay-scale");
    let doc = ws.path("overlays.pen");
    assert!(run(&["new", &doc, "--width", "800", "--height", "600"])
        .status
        .success());
    assert!(run(&["migrate", &doc, "--target", "6"]).status.success());
    for n in 0..20 {
        let id = format!("g{n}");
        let x = ((n % 5) * 150 + 15).to_string();
        let y = ((n / 5) * 140 + 10).to_string();
        assert!(run(&[
            "shape", &doc, "rect", &id, "--layer", "layer-1", "--x", &x, "--y", &y, "--width",
            "120", "--height", "120", "--fill", "#444444",
        ])
        .status
        .success());
        assert!(run(&[
            "effect", "add", &doc, &id, &format!("fx{n}"), "--kind", "gradient-overlay",
            "--params",
            "{\"fill\":{\"kind\":\"linear\",\"x1\":0,\"y1\":0,\"x2\":120,\"y2\":120,\"stops\":[{\"position\":0,\"color\":\"#ff6b6e\"},{\"position\":1,\"color\":\"#3b0408\"}]}}",
        ])
        .status
        .success());
    }
    // No fallback flag: full scale 2 must succeed on its own now.
    let out = ws.path("overlays2x.png");
    let done = run(&["export", &doc, &out, "--scale", "2"]);
    assert!(
        done.status.success(),
        "calibrated overlays must export at scale 2: {}",
        String::from_utf8_lossy(&done.stderr)
    );
    let bytes = fs::read(&out).unwrap();
    assert_eq!(&bytes[1..4], b"PNG");
    let width = u32::from_be_bytes(bytes[16..20].try_into().unwrap());
    let height = u32::from_be_bytes(bytes[20..24].try_into().unwrap());
    assert_eq!((width, height), (1600, 1200));
    // Deterministic: the same export twice is byte-identical.
    let out2 = ws.path("overlays2x-b.png");
    assert!(run(&["export", &doc, &out2, "--scale", "2"])
        .status
        .success());
    assert_eq!(fs::read(&out).unwrap(), fs::read(&out2).unwrap());
}

#[test]
fn export_write_failure_names_the_requested_path() {
    let ws = Workspace::new("missing-dir");
    let doc = ws.path("doc.pen");
    fs::copy("docs/fixtures/v4-scene.pen", &doc).unwrap();
    let out = ws.path("nodir/out.png");
    let result = run(&["export", &doc, &out]);
    assert!(!result.status.success(), "export should fail");
    let message = format!(
        "{}{}",
        String::from_utf8_lossy(&result.stderr),
        String::from_utf8_lossy(&result.stdout)
    );
    assert!(
        message.contains("could not write") && message.contains(&out),
        "error must name the requested output path: {message}"
    );
    assert!(
        !message.contains(".tmp"),
        "error must not leak the staging filename: {message}"
    );
    // The failed export leaves no stray files behind.
    assert!(fs::read_dir(&ws.0).unwrap().count() == 1);
}
