#![forbid(unsafe_code)]

mod line;
mod look;
mod pages;
mod state;
mod tray;
mod view;

use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};

use rune::{App, AppHandle, AppSpec, ImageCache, Key, KeyEvent, MenuItem, Titlebar, Tx, Waker};
use serde_json::json;

use state::{Body, Signal, TABS, Tab};

const ID: &str = "si.wlkr.body";

static FONTS: &[&[u8]] = &[
    include_bytes!("../assets/fonts/geist-400.ttf"),
    include_bytes!("../assets/fonts/geist-500.ttf"),
    include_bytes!("../assets/fonts/geist-600.ttf"),
    include_bytes!("../assets/fonts/geist-mono-400.ttf"),
];

fn dress(s: &mut Body, waker: Waker) {
    let cache = ImageCache::new(waker);
    s.art.day = Some(cache.load(&include_bytes!("../assets/figure-day.png")[..]));
    s.art.night = Some(cache.load(&include_bytes!("../assets/figure-night.png")[..]));
}

fn keys(s: &mut Body, event: &KeyEvent, tx: &mut Tx) -> bool {
    match event.key {
        Key::Command(n @ '1'..='5') => {
            tx.instant();
            s.go(TABS[n as usize - '1' as usize].0, tx);
        }
        Key::Command('f') => {
            tx.instant();
            s.go(Tab::Memory, tx);
        }
        Key::Command('n') => s.compose(tx),
        Key::Command('w') => tx.close_window(),
        Key::Down if s.tab == Tab::Memory && s.draft.is_none() => s.step(1, tx),
        Key::Up if s.tab == Tab::Memory && s.draft.is_none() => s.step(-1, tx),
        Key::Escape if s.draft.is_some() => s.draft = None,
        _ => return false,
    }
    true
}

fn pulse(signal: Arc<Signal>, app: AppHandle<Body>, slot: tray::Slot) {
    loop {
        let now = line::simple::<line::Now>("now").ok();
        tray::tell(&slot, now.as_ref());
        if signal.shown.load(Ordering::Relaxed) {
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

fn main() {
    rune::set_app_id(ID);
    let headless = rune::is_headless();
    if !headless {
        if !rune::single_instance(ID) {
            return;
        }
        rune::prewarm_gpu();
    }
    let signal = Signal::new();
    let spec = AppSpec::<Body> {
        min_size: Some((720.0, 520.0)),
        fonts: FONTS,
        families: ("Geist", "Geist Mono"),
        setup: Some(dress),
        on_key: Some(keys),
        scenes: &[
            ("memory", |s| s.tab = Tab::Memory),
            ("fleet", |s| s.tab = Tab::Fleet),
            ("tools", |s| s.tab = Tab::Tools),
            ("context", |s| s.tab = Tab::Context),
            ("away", |s| s.away = true),
            ("compose", |s| {
                s.tab = Tab::Memory;
                s.draft = Some(state::Draft::default());
            }),
        ],
        ..AppSpec::without_init("Body", (1080.0, 760.0), view::view)
    };
    let app = App::new(spec)
        .titlebar(Titlebar::new(52.0))
        .keep_running()
        .on_visibility(|s: &mut Body, shown, _| {
            s.signal.shown.store(shown, Ordering::Relaxed);
            if shown {
                s.signal.wake();
            }
        })
        .menu_item(MenuItem::new("New Memory", |s: &mut Body, tx: &mut Tx| s.compose(tx)).id("new").menu("File"));
    let handle = app.handle();
    let slot: tray::Slot = Arc::new(Mutex::new(None));
    let (first, ready, held) = (handle.clone(), handle, Arc::clone(&slot));
    let (watched, begun) = (Arc::clone(&signal), Arc::new(Mutex::new(false)));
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
        tray::put(&held, ready.clone());
        let (signal, app, slot) = (Arc::clone(&watched), ready.clone(), Arc::clone(&held));
        std::thread::Builder::new().name("pulse".into()).stack_size(256 * 1024).spawn(move || pulse(signal, app, slot)).ok();
    })
    .run();
    drop(slot.lock().unwrap_or_else(|e| e.into_inner()).take());
}
