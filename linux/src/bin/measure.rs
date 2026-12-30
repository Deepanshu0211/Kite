//! Optional Linux-only microbenchmark. Only generated data goes into the CSV.
use kite_linux::search::{Item, Kind, Scope, rank};
use std::{hint::black_box, time::Instant};

fn main() {
    let words = [
        "Terminal",
        "Files",
        "Visual Studio Code",
        "Notes",
        "Calendar",
        "System Monitor",
        "Calculator",
        "Preferences",
    ];
    let queries = [
        "v", "vs", "vsc", "fi", "terminal", "no", "edit", "f", "mon", "zz",
    ];
    println!("entries,sample,nanoseconds");
    for (n, count) in [(256, 1000), (10000, 200)] {
        let items: Vec<_> = (0..n)
            .map(|i| {
                Item::new(
                    &format!("{} {i}", words[i % words.len()]),
                    &i.to_string(),
                    Kind::App,
                    "",
                )
            })
            .collect();
        let mut times = Vec::with_capacity(count);
        for i in 0..count + 100 {
            let q = queries[i % queries.len()];
            let start = Instant::now();
            let rows = black_box(rank(black_box(&items), black_box(q), Scope::All));
            let ns = start.elapsed().as_nanos();
            if i >= 100 {
                times.push(ns);
            }
            drop(rows);
        }
        for (i, ns) in times.iter().enumerate() {
            println!("{n},{},{ns}", i + 1);
        }
    }
}
