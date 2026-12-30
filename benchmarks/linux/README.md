# Linux preview measurements

[Download preview 1](https://github.com/Deepanshu0211/Kite/releases/tag/v0.5.1-linux.1) · [Install and use Kite](../../linux/README.md) · [All releases](../README.md)

![Linux launcher showing the most-used app in a synthetic desktop session](../../docs/linux.png)

## v0.5.1-linux.1

The executable is 635,472 bytes (620.6 KiB). GTK and its system libraries are separate. The release was cross-compiled from Rust 1.98.1 for x86_64-unknown-linux-gnu. The guest used a Debian 12 userspace, Linux 6.1.0-50-amd64, GTK 4.8, session D-Bus, Xvfb and the Cairo renderer under QEMU 11.2 software emulation with two virtual CPUs.

| Synthetic catalog | Searches | Median | p95 | p99 |
| --- | ---: | ---: | ---: | ---: |
| 256 entries | 1,000 | 19.9 µs | 35.0 µs | 124.0 µs |
| 10,000 entries | 200 | 1.379 ms | 3.213 ms | 4.303 ms |

These are software-emulated timings. They cannot predict native desktop performance or establish a speed comparison with the Windows builds. Startup, app discovery, GTK rendering, keyboard delivery and memory use were outside these timers.

[Raw nanoseconds in collection order](v0.5.1-linux.1/ranking.csv) · [Build and download hashes](v0.5.1-linux.1/build.json) · [Harness](../../linux/src/bin/measure.rs)

### What passed

- All 11 Linux library tests passed, covering ranking, opt-out, aliases, private storage, malformed records, calculator expressions, web URL handling, quicklinks and snippet serialization.
- The X11 test opened a GTK window with a synthetic catalog, calculated `42*8`, copied `336`, opened a sample desktop app, reopened Kite, checked the most-used result and pinned it.
- The test opened Settings, assigned an alias, created a snippet and checked the copied text. After quitting, a fresh process found the saved alias and the pinned app first. An entry marked `NoDisplay` stayed out of application results.
- Debian’s `dpkg-deb` read and extracted the package. Both the package and archive contained the measured executable. The GTK test ran the file extracted from the Debian package.
- Formatting and Clippy passed. The Windows regression run passed 31 default tests. The Windows executable and previous Windows timings are unchanged.

The guest had no network or user files. The app, aliases and snippet used in the test were fixtures. Physical keyboard shortcuts, actual browser launches, Wayland, multiple monitors, native hardware performance and installation through a live package manager are unverified.

### Repeat the benchmark

From `linux/` on a Linux desktop with GTK development libraries, run the following commands.

```sh
cargo test --release --locked --lib
cargo run --release --locked --bin measure > target/ranking.csv
```

Each size uses eight generated app names with numeric suffixes, ten fixed queries and 100 discarded warm-up calls. The timer surrounds in-memory ranking, including selection of up to 100 results. Percentiles use zero-based index `floor(N × p / 100)`. Keep measurements from different environments separate.
