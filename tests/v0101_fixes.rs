//! v0.10.2 regression tests for the v0.9.0 audit (PEN-090-001..018).
use serde_json::Value;
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

const KEY: &str = "TESTKEY-abcdef0123456789";

struct Workspace(PathBuf);
impl Workspace {
    fn new(label: &str) -> Self {
        let dir = std::env::temp_dir().join(format!(
            "pentool-v0101-{label}-{}-{}",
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

fn command(ws: &Workspace, args: &[&str]) -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_pentool"));
    cmd.args(args)
        .env("PENTOOL_AI_CONFIG", ws.path("ai.json"))
        .env("TEST_PROVIDER_KEY", KEY)
        .env_remove("GEMINI_API_KEY")
        .env_remove("GOOGLE_API_KEY")
        .env_remove("OPENAI_API_KEY")
        .env_remove("PENTOOL_AI")
        .env_remove("PENTOOL_AI_ALLOW_HOSTS")
        .env_remove("PENTOOL_AI_MAX_CALLS")
        .env_remove("PENTOOL_AI_MAX_PIXELS")
        .env_remove("PENTOOL_AI_TIMEOUT_SECS");
    cmd
}

fn pentool(ws: &Workspace, args: &[&str]) -> Output {
    command(ws, args).output().unwrap()
}

fn ok(ws: &Workspace, args: &[&str]) -> Value {
    let out = pentool(ws, args);
    assert!(
        out.status.success(),
        "{args:?} failed: {}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    serde_json::from_slice(&out.stdout).unwrap()
}

fn text_of(out: &Output, args: &[&str]) -> String {
    assert!(!out.status.success(), "{args:?} unexpectedly succeeded");
    String::from_utf8_lossy(&out.stderr).into_owned()
}

/// A failing command's stderr text.
fn fail_text(ws: &Workspace, args: &[&str]) -> String {
    text_of(&pentool(ws, args), args)
}

fn new_doc(ws: &Workspace, name: &str) -> String {
    let doc = ws.path(name);
    let out = pentool(ws, &["new", &doc, "--width", "400", "--height", "300"]);
    assert!(out.status.success());
    doc
}

// ---- PEN-090-014 .. 018: document-level fixes --------------------------------

#[test]
fn new_refuses_to_overwrite_and_overwrite_is_recoverable() {
    let ws = Workspace::new("new");
    let doc = new_doc(&ws, "a.pen");
    assert!(pentool(&ws, &["canvas", &doc, "--name", "Precious"])
        .status
        .success());
    let before = fs::read(&doc).unwrap();
    let text = fail_text(&ws, &["new", &doc, "--width", "10", "--height", "10"]);
    assert!(
        text.contains("already exists") && text.contains("--overwrite"),
        "{text}"
    );
    assert_eq!(before, fs::read(&doc).unwrap());

    let replaced = pentool(
        &ws,
        &[
            "new",
            &doc,
            "--width",
            "10",
            "--height",
            "10",
            "--overwrite",
        ],
    );
    assert!(replaced.status.success());
    assert_ne!(before, fs::read(&doc).unwrap());
    assert!(pentool(&ws, &["undo", &doc]).status.success());
    assert_eq!(
        before,
        fs::read(&doc).unwrap(),
        "undo restores the document"
    );
}

#[test]
fn invalid_canvas_dimensions_are_rejected_without_writing() {
    let ws = Workspace::new("canvas");
    let doc = new_doc(&ws, "a.pen");
    let before = fs::read(&doc).unwrap();
    for args in [
        vec!["canvas", &doc, "--width", "0"],
        vec!["canvas", &doc, "--height", "99999"],
        vec!["page", &doc, "add", "p2", "--width", "0"],
        vec!["page", &doc, "add", "p2", "--height", "20000"],
    ] {
        let text = fail_text(&ws, &args);
        assert!(text.contains("between 1 and 16384"), "{args:?}: {text}");
        assert_eq!(before, fs::read(&doc).unwrap(), "{args:?}");
    }
    for (w, h) in [("0", "5"), ("5", "0"), ("16385", "5")] {
        let fresh = ws.path("fresh.pen");
        let text = fail_text(&ws, &["new", &fresh, "--width", w, "--height", h]);
        assert!(text.contains("16384"), "{text}");
        assert!(!std::path::Path::new(&fresh).exists());
    }
}

#[test]
fn invalid_colors_and_blank_ids_are_rejected_without_writing() {
    let ws = Workspace::new("content");
    let doc = new_doc(&ws, "a.pen");
    let before = fs::read(&doc).unwrap();
    let text = fail_text(&ws, &["canvas", &doc, "--background", "not-a-color"]);
    assert!(
        text.contains("not a color") && text.contains("nothing was written"),
        "{text}"
    );
    let text = fail_text(
        &ws,
        &[
            "shape", &doc, "rect", "  ", "--layer", "layer-1", "--x", "1", "--y", "1", "--width",
            "5", "--height", "5",
        ],
    );
    assert!(text.contains("blank"), "{text}");
    let text = fail_text(&ws, &["layer", &doc, "add", "   "]);
    assert!(text.contains("empty") || text.contains("blank"), "{text}");
    assert_eq!(before, fs::read(&doc).unwrap());
    ok(&ws, &["canvas", &doc, "--background", "#abc"]);
    ok(&ws, &["canvas", &doc, "--background", "none"]);
}

#[test]
fn export_errors_and_help_name_pdf() {
    let ws = Workspace::new("export");
    let doc = new_doc(&ws, "a.pen");
    let text = fail_text(&ws, &["export", &doc, &ws.path("out.bmp")]);
    assert!(text.contains("pdf"), "{text}");
    let help = pentool(&ws, &["export", "--help"]);
    assert!(String::from_utf8_lossy(&help.stdout).contains("PDF"));
}
