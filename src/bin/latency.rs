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
}
