#[path = "../samples.rs"]
mod samples;
use kite::{catalog::discover, search::*};
use std::{hint::black_box, time::Instant};

fn measure(name: &str, items: &[Item], n: usize) {
    let queries = [
        "v",
        "vs",
        "vsc",
        "vscode",
        "c",
        "ch",
        "chr",
        "chrome",
        "te",
        "tm",
        "n",
        "np",
        "calc",
        "downloads",
        "zxyq",
        "git",
        "term",
        "s",
        "se",
        "settings",
    ];
    let mut samples = Vec::with_capacity(n);
    for i in 0..n + 100 {
        let q = queries[i % queries.len()];
        let t = Instant::now();
        let rows = black_box(rank(black_box(items), black_box(q), Scope::All));
        let ns = t.elapsed().as_nanos();
        if i >= 100 {
            samples.push(ns);
        }
        drop(rows);
    }
    samples::export(name, &samples);
    samples.sort_unstable();
    println!(
        "{} entries, {} searches: median {:.2} us, p95 {:.2} us, p99 {:.2} us",
        items.len(),
        n,
        samples[n / 2] as f64 / 1000.,
        samples[n * 95 / 100] as f64 / 1000.,
        samples[n * 99 / 100] as f64 / 1000.
    );
}

fn main() {
    let start = Instant::now();
    let apps = discover();
    let mut items = catalog(&apps, &History::new());
    let elapsed = start.elapsed();
    samples::export("discovery", &[elapsed.as_nanos()]);
    println!(
        "Discovered {} apps and built index in {:.1} ms",
        apps.len(),
        elapsed.as_secs_f64() * 1000.
    );
    measure("local", &items, 10000);
    items.truncate(10000);
    let n = items.len();
    for i in n..10000 {
        items.push(Item::new(
            &format!("{} {}", items[i % n].name, i),
            "",
            Kind::App,
            "",
        ));
    }
    measure("expanded", &items, 2000);
    drop(items);
    clipboard_latency();
    index_latency();
}
fn clipboard_latency() {
    let mut history = kite::clipboard::Clips::default();
    for n in 0..50 {
        history.insert(format!(
            "Kite entry {n:02} {}",
            "an example line of text. ".repeat(9)
        ));
    }
    let queries = ["", "kite", "entry 04", "missing", "line"];
    let mut raw = Vec::with_capacity(2000);
    for i in 0..2100 {
        let t = Instant::now();
        let results = black_box(history.search(black_box(queries[i % queries.len()])));
        let ns = t.elapsed().as_nanos();
        if i >= 100 {
            raw.push(ns);
        }
        drop(results);
    }
    samples::export("history", &raw);
    raw.sort_unstable();
    println!(
        "Clipboard search over 50 synthetic entries: median {:.2} us, p95 {:.2} us",
        raw[1000] as f64 / 1e3,
        raw[1900] as f64 / 1e3
    );
}

fn index_latency() {
    let _apt = kite::catalog::Apartment::init().expect("COM apartment");
    let Ok(index) = kite::files::Index::open() else {
        println!("Windows Search unavailable");
        return;
    };
    let filters = kite::exclusions::Exclusions::read();
    let mut raw = Vec::with_capacity(25);
    for query in ["readme", "report", "kite", "notes", "project"]
        .into_iter()
        .cycle()
        .take(25)
    {
        let t = Instant::now();
        let Ok(results) = index.query(query, &filters, || false) else {
            println!("Windows Search query failed");
            return;
        };
        raw.push(t.elapsed().as_nanos());
        assert!(
            results
                .iter()
                .all(|i| i.name.to_lowercase().contains(query))
        );
        drop(results);
    }
    samples::export("indexed", &raw);
    raw.sort_unstable();
    println!(
        "Windows Search queries: median {:.2} ms, p95 {:.2} ms",
        raw[12] as f64 / 1e6,
        raw[23] as f64 / 1e6
    );
}
