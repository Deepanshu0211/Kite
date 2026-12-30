use super::*;
use std::{
    thread,
    time::{Duration, Instant},
};

fn drain() {
    let mut m = MSG::default();
    unsafe {
        while PeekMessageW(&mut m, null_mut(), 0, 0, PM_REMOVE) != 0 {
            dispatch(&m);
        }
    }
}

fn settle() {
    let start = Instant::now();
    while start.elapsed() < Duration::from_millis(1600) {
        drain();
        thread::sleep(Duration::from_millis(5));
    }
}

fn report(series: &str, what: &str, mut times: Vec<u128>) {
    samples::export(series, &times);
    times.sort_unstable();
    println!(
        "{what}: {} samples, median {:.2} ms, p95 {:.2} ms",
        times.len(),
        times[times.len() / 2] as f64 / 1e6,
        times[times.len() * 95 / 100] as f64 / 1e6
    );
}

#[test]
#[ignore = "Creates a real launcher window on the interactive Windows desktop"]
fn ui_latency() {
    unsafe {
        assert!(
            FindWindowW(CLASS, null()).is_null(),
            "Quit Kite before the UI benchmark"
        );
        let t = Instant::now();
        let hwnd = create().expect("create launcher");
        SendMessageW(hwnd, OPEN, 0, 0);
        UpdateWindow(hwnd);
        GdiFlush();
        let elapsed = t.elapsed();
        samples::export("first_frame", &[elapsed.as_nanos()]);
        println!(
            "create to first GDI flush {:.2} ms",
            elapsed.as_secs_f64() * 1000.
        );
        settle();
        let mut edit = null_mut();
        with_app(|app| {
            edit = app.edit;
            println!(
                "scale {}, hotkey {}, visible {}, foreground {}, input focus {}, loaded {} icons out of {}",
                app.canvas.scale,
                app.key_label(),
                app.visible(),
                GetForegroundWindow() == hwnd,
                GetFocus() == app.edit,
                app.icons.values().filter(|s| s.is_some()).count(),
                app.icons.len()
            );
            app.canvas.preview(app, "home");
            true
        });
        assert!(with_app(|a| a.key == Some(kite::shortcuts::WINDOWS)));
        if std::env::var_os("KITE_BENCH_LOCKED").is_some() {
            println!("Locked session: no synthetic input. Foreground delivery is unmeasured.");
        } else {
            SendMessageW(hwnd, WM_CLOSE, 0, 0);
            drain();
            assert!(winkey::signal());
            let t = Instant::now();
            while IsWindowVisible(hwnd) == 0 && t.elapsed() < Duration::from_millis(700) {
                drain();
                thread::sleep(Duration::from_millis(1));
            }
            println!(
                "Registered shortcut delivery: shown {}, foreground {}, edit focused {}",
                IsWindowVisible(hwnd),
                GetForegroundWindow() == hwnd,
                GetFocus() == edit
            );
            assert_ne!(IsWindowVisible(hwnd), 0);
        }
        let mut typing = vec![];
        for i in 0..120 {
            let q = [
                "c", "ch", "chr", "n", "no", "note", "calc", "5*12+1", "v", "vsc",
            ][i % 10];
            let s = native::wide(q);
            let t = Instant::now();
            SetWindowTextW(edit, s.as_ptr());
            SendMessageW(hwnd, CHANGE, 0, 0);
            UpdateWindow(hwnd);
            GdiFlush();
            typing.push(t.elapsed().as_nanos());
            drain();
            with_app(|app| {
                assert_eq!(app.query, q);
                if q == "5*12+1" {
                    assert_eq!(app.current().unwrap().name, "61");
                }
                true
            });
        }
        report("typing", "native edit change through GDI flush", typing);
        with_app(|app| {
            app.menu = Some(1);
            app.canvas.preview(app, "actions");
            true
        });
        let mut show = vec![];
        for _ in 0..25 {
            SendMessageW(hwnd, WM_CLOSE, 0, 0);
            drain();
            let t = Instant::now();
            SendMessageW(hwnd, WM_HOTKEY, 1, 0);
            UpdateWindow(hwnd);
            GdiFlush();
            show.push(t.elapsed().as_nanos());
            assert_ne!(IsWindowVisible(hwnd), 0);
            drain();
        }
        report("reopen", "WM_HOTKEY to GDI flush", show);
        let mut direct = 0;
        with_app(|app| {
            app.check_modes();
            direct = app.check_bindings();
            true
        });
        let mut commands = Vec::with_capacity(25);
        for _ in 0..25 {
            SendMessageW(hwnd, WM_CLOSE, 0, 0);
            drain();
            let t = Instant::now();
            SendMessageW(hwnd, WM_HOTKEY, direct, 0);
            UpdateWindow(hwnd);
            GdiFlush();
            commands.push(t.elapsed().as_nanos());
            assert!(with_app(
                |app| app.visible() && app.scope == kite::search::Scope::Files
            ));
            drain();
        }
        report(
            "command",
            "Direct Search Files hotkey to GDI flush",
            commands,
        );
        drain();
        with_app(|app| {
            app.check_most_used();
            app.check_workflows();
            true
        });
        drain();
        UI.with(|state| state.replace(None));
        DestroyWindow(hwnd);
    }
}

#[test]
#[ignore = "Opens the installed Calculator through Kite's launcher"]
fn open_calculator() {
    let apps = kite::catalog::discover();
    let item = apps
        .iter()
        .find(|(n, _)| n == "Calculator")
        .expect("Windows Calculator in AppsFolder");
    assert!(native::launch(&item.1));
}
