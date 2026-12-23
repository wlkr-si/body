#![forbid(unsafe_code)]

mod line;
mod look;
mod pages;
mod rules;
mod state;
mod system;
mod team;
mod tray;
mod view;

use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};

use rune::{App, AppHandle, AppSpec, Key, KeyEvent, MenuItem, Titlebar, Tx};
use serde_json::json;

use state::{Body, Signal, TABS, Tab};

const ID: &str = "si.wlkr.body";
const QUIET: &str = "--quiet";

static FONTS: &[&[u8]] = &[
    include_bytes!("../assets/fonts/geist-400.ttf"),
    include_bytes!("../assets/fonts/geist-500.ttf"),
    include_bytes!("../assets/fonts/geist-600.ttf"),
    include_bytes!("../assets/fonts/geist-mono-400.ttf"),
];

fn keys(s: &mut Body, event: &KeyEvent, tx: &mut Tx) -> bool {
    match event.key {
        Key::Command(n @ '1'..='6') => {
            tx.instant();
            s.go(TABS[n as usize - '1' as usize].0, tx);
        }
        Key::Command('f') => {
            tx.instant();
            s.go(Tab::Memory, tx);
        }
        Key::Command('n') => s.compose(tx),
        Key::Command('s') if s.tab == Tab::Context && s.rules.sheet.is_some() => rules::save(s, tx),
        Key::Command('s') if s.tab == Tab::Yoke => team::save(s),
        Key::Command('w') => tx.close_window(),
        Key::Down if s.tab == Tab::Memory && s.draft.is_none() => s.step(1, tx),
        Key::Up if s.tab == Tab::Memory && s.draft.is_none() => s.step(-1, tx),
        Key::Escape if s.draft.is_some() => s.draft = None,
        Key::Escape if s.notice.is_some() => s.notice = None,
        _ => return false,
    }
    true
}

fn arguments(headless: bool) -> Vec<String> {
    let mut given: Vec<String> = std::env::args().skip(1).filter(|a| a != QUIET).collect();
    if headless || given.iter().any(|a| a.starts_with("--inspect-socket")) {
        return given;
    }
    let run = line::home().join("run");
    let door = run.join("window.sock");
    if system::private_folder(&run) && system::Line::connect(&door).is_err() {
        given.extend(["--inspect-socket".to_owned(), door.display().to_string()]);
    }
    given
}

fn pulse(signal: Arc<Signal>, app: AppHandle<Body>, slot: tray::Slot) {
    let mut bars = 0;
    loop {
        let glance = line::glance();
        if glance.as_ref().is_some_and(|g| !g.keep) && signal.closed.load(Ordering::Relaxed) {
            app.quit();
        }
        tray::tell(&slot, glance.as_ref(), &mut bars);
        if signal.shown.load(Ordering::Relaxed) {
            let now = line::simple::<line::Now>("now").ok();
            let minutes = signal.minutes.load(Ordering::Relaxed);
            let trend = line::ask::<line::Trend>(json!({ "ask": "trend", "minutes": minutes, "points": 120 })).ok();
            app.update(move |s, _| {
                s.away = now.is_none();
                s.now = now;
                if let Some(trend) = trend {
                    s.trend = trend;
                }
            });
        }
        signal.rest();
    }
}

fn stand(signal: &Arc<Signal>, app: &AppHandle<Body>, slot: &tray::Slot) {
    tray::put(slot, app.clone());
    let (signal, app, slot) = (Arc::clone(signal), app.clone(), Arc::clone(slot));
    std::thread::Builder::new().name("pulse".into()).stack_size(256 * 1024).spawn(move || pulse(signal, app, slot)).ok();
}

fn main() {
    rune::set_app_id(ID);
    let headless = rune::is_headless();
    let quiet = !headless && std::env::args().any(|a| a == QUIET);
    if !headless {
        if !rune::single_instance(ID) {
            return;
        }
        if !quiet {
            rune::prewarm_gpu();
        }
    }
    let signal = Signal::new(!quiet);
    let spec = AppSpec::<Body> {
        min_size: Some((720.0, 520.0)),
        fonts: FONTS,
        families: ("Geist", "Geist Mono"),
        on_key: Some(keys),
        scenes: &[
            ("now", |s| s.tab = Tab::Now),
            ("memory", |s| s.tab = Tab::Memory),
            ("fleet", |s| s.tab = Tab::Fleet),
            ("tools", |s| s.tab = Tab::Tools),
            ("context", |s| s.tab = Tab::Context),
            ("yoke", |s| s.tab = Tab::Yoke),
            ("away", |s| s.away = true),
            ("compose", |s| {
                s.tab = Tab::Memory;
                s.draft = Some(state::Draft::default());
            }),
            ("me", |s| {
                s.tab = Tab::Context;
                rules::begin(s, rules::ME);
            }),
        ],
        ..AppSpec::without_init("Body", (1080.0, 760.0), view::view)
    };
    let app = App::new(spec)
        .args(arguments(headless))
        .titlebar(Titlebar::new(52.0))
        .keep_running()
        .on_visibility(|s: &mut Body, shown, _| {
            s.signal.shown.store(shown, Ordering::Relaxed);
            if shown {
                s.signal.closed.store(false, Ordering::Relaxed);
                s.signal.wake();
                s.back();
            }
        })
        .on_reopen(|s: &mut Body, shown, _| {
            if let (false, Some(app)) = (shown, &s.handle) {
                tray::present(app);
            }
            !shown
        })
        .on_close(|s: &mut Body, _| {
            s.signal.closed.store(true, Ordering::Relaxed);
            if let Some(app) = &s.handle {
                app.set_dock_icon(false);
            }
        })
        .menu_item(MenuItem::new("New Memory", |s: &mut Body, tx: &mut Tx| s.compose(tx)).id("new").menu("File"));
    let app = if quiet { app.accessory().windowless() } else { app };
    let handle = app.handle();
    let slot: tray::Slot = Arc::new(Mutex::new(None));
    let (first, ready, held) = (handle.clone(), handle, Arc::clone(&slot));
    let (watched, begun) = (Arc::clone(&signal), Arc::new(Mutex::new(quiet)));
    if quiet {
        stand(&watched, &ready, &held);
    }
    app.init(move || {
        let mut s = Body::new(signal);
        if headless {
            s.fill();
        } else {
            s.now = line::simple("now").ok();
            s.away = s.now.is_none();
            s.handle = Some(first);
        }
        s
    })
    .on_ready(move |_| {
        let mut begun = begun.lock().unwrap_or_else(|e| e.into_inner());
        if headless || std::mem::replace(&mut *begun, true) {
            return;
        }
        stand(&watched, &ready, &held);
    })
    .run();
    drop(slot.lock().unwrap_or_else(|e| e.into_inner()).take());
}
