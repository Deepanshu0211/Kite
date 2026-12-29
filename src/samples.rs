//! Optional anonymous timing export for the two benchmark entry points.
use std::{env, fmt::Write, fs, path::PathBuf};

/// Raw nanoseconds in measurement order. No catalog, query or device identifiers.
pub fn export(series: &str, values: &[u128]) {
    let Some(root) = env::var_os("KITE_BENCH_DIR") else {
        return;
    };
    let mut csv = String::from("sample,nanoseconds\n");
    for (i, ns) in values.iter().enumerate() {
        writeln!(csv, "{},{ns}", i + 1).unwrap();
    }
    let dir = PathBuf::from(root);
    fs::create_dir_all(&dir).expect("create benchmark output folder");
    fs::write(dir.join(format!("{series}.csv")), csv).expect("write timing data");
}
