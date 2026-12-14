fn runtime_crate_root() -> std::path::PathBuf {
    std::env::var_os("CARGO_MANIFEST_DIR")
        .map(std::path::PathBuf::from)
        .expect("CARGO_MANIFEST_DIR should be set by Cargo/nextest for nimbus-runtime tests")
}

fn node_compat_fixture_root() -> std::path::PathBuf {
    runtime_crate_root().join("src/runtime/tests/node_compat_fixtures")
}

// The batch identity stays stable across upstream file moves.
fn lane_fixture_source(lane: &str, test_path: &str) -> String {
    if lane == "node26" {
        if test_path == "test/parallel/test-sqlite-statement-sync.js" {
            return "node26/test/parallel/test-sqlite-statement.js".to_owned();
        }
        // Only some trace event tests moved into their own suite.
        if let Some(name) = test_path.strip_prefix("test/parallel/test-trace-events-") {
            let moved = format!("node26/test/trace_events/test-trace-events-{name}");
            if node_compat_fixture_root().join(&moved).is_file() {
                return moved;
            }
        }
    }
    format!("{lane}/{test_path}")
}

#[test]
fn node26_moved_sources_resolve_without_changing_older_lanes() {
    let root = node_compat_fixture_root();
    for name in [
        "all",
        "api",
        "async-hooks",
        "bootstrap",
        "environment",
        "file-pattern",
        "http",
        "v8",
    ] {
        let original = format!("test/parallel/test-trace-events-{name}.js");
        let source = lane_fixture_source("node26", &original);
        assert_eq!(
            source,
            format!("node26/test/trace_events/test-trace-events-{name}.js")
        );
        assert!(root.join(&source).is_file(), "{source}");
        assert_eq!(
            lane_fixture_source("node24", &original),
            format!("node24/{original}")
        );
    }
    let sqlite = "test/parallel/test-sqlite-statement-sync.js";
    let source = lane_fixture_source("node26", sqlite);
    assert_eq!(source, "node26/test/parallel/test-sqlite-statement.js");
    assert!(root.join(source).is_file());
    assert_eq!(
        lane_fixture_source("node22", sqlite),
        format!("node22/{sqlite}")
    );
    let unchanged = "test/parallel/test-trace-events-get-category-enabled-buffer.js";
    assert_eq!(
        lane_fixture_source("node26", unchanged),
        format!("node26/{unchanged}")
    );
}
