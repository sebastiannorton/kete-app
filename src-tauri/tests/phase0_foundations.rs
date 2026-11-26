//! Phase 0 acceptance tests: settings/mode persistence, tooltip registry,
//! versioned tax-data package, and the compile-time offline guarantee.

use kete::db;
use kete::settings::{self, Mode, SettingsError};
use std::path::PathBuf;

fn temp_db() -> PathBuf {
    std::env::temp_dir().join(format!("kete-phase0-{}.db", uuid::Uuid::new_v4()))
}

#[test]
fn mode_and_toggles_persist_across_reopen() {
    let path = temp_db();
    {
        let conn = db::open(&path).unwrap();
        let s = settings::get_settings(&conn).unwrap();
        assert_eq!(s.mode, None, "mode is unset until onboarding");
        assert!(!s.invoicing_enabled);
        assert!(!s.gst_registered);
        settings::set_setting(&conn, settings::KEY_MODE, "advanced").unwrap();
        settings::set_setting(&conn, settings::KEY_INVOICING, "1").unwrap();
        settings::set_setting(&conn, settings::KEY_GST, "1").unwrap();
    }
    {
        let conn = db::open(&path).unwrap();
        let s = settings::get_settings(&conn).unwrap();
        assert_eq!(s.mode, Some(Mode::Advanced), "mode must persist");
        assert!(s.invoicing_enabled);
        assert!(s.gst_registered);
    }
    let _ = std::fs::remove_file(&path);
}

#[test]
fn settings_reject_unknown_keys_and_bad_values_and_mode_switches_both_ways() {
    let conn = db::open_in_memory().unwrap();
    assert!(matches!(
        settings::set_setting(&conn, "nope", "1"),
        Err(SettingsError::UnknownKey(_))
    ));
    assert!(matches!(
        settings::set_setting(&conn, settings::KEY_MODE, "fancy"),
        Err(SettingsError::InvalidValue { .. })
    ));
    assert!(matches!(
        settings::set_setting(&conn, settings::KEY_GST, "yes"),
        Err(SettingsError::InvalidValue { .. })
    ));
    // hide, never remove: mode flips both ways freely
    settings::set_setting(&conn, settings::KEY_MODE, "simple").unwrap();
    settings::set_setting(&conn, settings::KEY_MODE, "advanced").unwrap();
    assert_eq!(settings::get_settings(&conn).unwrap().mode, Some(Mode::Advanced));
}

#[test]
fn tooltip_registry_is_complete_with_what_why_when_not() {
    let tips = settings::tooltips::registry();
    assert!(tips.len() >= 10, "expected at least 10 tooltips, got {}", tips.len());
    let mut ids: Vec<&str> = tips.iter().map(|t| t.id.as_str()).collect();
    ids.sort_unstable();
    let mut dedup = ids.clone();
    dedup.dedup();
    assert_eq!(ids, dedup, "tooltip ids must be unique");
    for t in &tips {
        assert!(
            !t.title.is_empty() && !t.what.is_empty() && !t.why.is_empty() && !t.when_not.is_empty(),
            "tooltip {} is missing a field",
            t.id
        );
    }
    // the three toggles + capture concepts must all be covered
    for id in [
        "mode.simple",
        "mode.advanced",
        "toggle.invoicing",
        "toggle.gst",
        "capture.split",
        "transfer.drawing",
        "recurring",
        "attachment",
        "export.backup",
        "export.context_pack",
        "export.tax_pack",
    ] {
        assert!(settings::tooltips::get(id).is_some(), "missing tooltip {id}");
    }
}

#[test]
fn tax_data_files_are_versioned_cited_and_contiguous() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../packages/tax-data-nz/data");
    let mut files: Vec<PathBuf> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "json"))
        .collect();
    files.sort();
    assert!(!files.is_empty(), "at least one tax-year data file");
    for f in files {
        let v: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&f).unwrap()).unwrap();
        assert_eq!(v["package"], "tax-data-nz");
        assert!(v["tax_year"].as_str().unwrap().contains('-'));
        let pages = v["citation"]["pages"].as_array().unwrap();
        assert!(!pages.is_empty());
        for p in pages {
            assert!(
                p["url"].as_str().unwrap().starts_with("https://www.ird.govt.nz"),
                "citation must point at ird.govt.nz"
            );
        }
        let brackets = v["income_tax"]["brackets"].as_array().unwrap();
        let mut prev_to: Option<i64> = None;
        for b in brackets {
            let from = b["from_cents"].as_i64().unwrap();
            if let Some(p) = prev_to {
                assert_eq!(from, p + 1, "brackets must be contiguous");
            }
            prev_to = b["to_cents"].as_i64();
        }
        assert!(brackets.last().unwrap()["to_cents"].is_null(), "top bracket open-ended");
        assert_eq!(v["gst"]["registration_threshold_cents"], 6_000_000);
        assert_eq!(v["gst"]["rate"], 0.15);
    }
}

#[test]
fn offline_guarantee_no_network_crates_compiled_for_shipped_platforms() {
    // Authoritative check: the compiled dependency tree per shipped platform.
    // (Cargo.lock alone is not sufficient — it also lists optional, never-enabled
    // deps of dependencies, e.g. tauri's optional reqwest.)
    let forbidden = [
        "reqwest", "hyper", "hyper-util", "ureq", "attohttpc", "isahc", "surf", "awc",
        "tungstenite", "tokio-tungstenite", "websocket", "ws", "axum", "actix-web", "warp",
        "rocket", "minreq", "curl", "native-tls", "openssl", "openssl-sys",
    ];
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    for target in [
        "aarch64-apple-darwin",
        "x86_64-apple-darwin",
        "x86_64-pc-windows-msvc",
        "aarch64-pc-windows-msvc",
    ] {
        let out = std::process::Command::new(&cargo)
            .args([
                "tree",
                "-e",
                "normal",
                "--prefix",
                "none",
                "--format",
                "{p}",
                "--target",
                target,
            ])
            .current_dir(env!("CARGO_MANIFEST_DIR"))
            .output()
            .expect("run cargo tree");
        assert!(out.status.success(), "cargo tree failed for {target}");
        let tree = String::from_utf8_lossy(&out.stdout);
        for f in forbidden {
            assert!(
                !tree.lines().any(|l| l.starts_with(&format!("{f} "))),
                "forbidden network-capable crate {f} is compiled for {target}"
            );
        }
    }
}
