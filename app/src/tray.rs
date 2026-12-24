use std::sync::{Arc, Mutex};

use rune::{AppHandle, Tray, TrayEvent, TrayIcon, TrayItem, TraySpec};

use crate::line::{self, Glance};
use crate::state::{Body, TABS};
use crate::system;

const SIDE: u32 = 44;
const BARS: [(f32, f32); 3] = [(15.0, 38.0), (25.0, 29.0), (35.0, 20.0)];

pub type Slot = Arc<Mutex<Option<Tray>>>;

fn pill(x: f32, y: f32, top: f32, width: f32) -> f32 {
    let (middle, round) = (SIDE as f32 / 2.0, 3.5);
    let across = ((x - middle).abs() - (width / 2.0 - round)).max(0.0);
    (round + 0.5 - across.hypot(y - top - round)).clamp(0.0, 1.0)
}

fn icon(lit: usize) -> TrayIcon {
    let mut pixels = Vec::with_capacity((SIDE * SIDE * 4) as usize);
    for (y, x) in (0..SIDE).flat_map(|y| (0..SIDE).map(move |x| (y as f32 + 0.5, x as f32 + 0.5))) {
        let head = (5.5 + 0.5 - (x - SIDE as f32 / 2.0).hypot(y - 7.0)).clamp(0.0, 1.0);
        let body = BARS.iter().enumerate().map(|(i, (top, width))| {
            let bright = if BARS.len() - i <= lit { 1.0 } else { 0.35 };
            pill(x, y, *top, *width) * bright
        });
        let ink = body.fold(head, f32::max);
        pixels.extend([0, 0, 0, (ink * 255.0).round() as u8]);
    }
    TrayIcon::rgba(SIDE, SIDE, pixels).template(true)
}

fn lit(glance: Option<&Glance>) -> usize {
    match glance.map(|g| g.state.as_str()) {
        Some("strained") => 3,
        Some("busy") => 2,
        Some(_) => 1,
        None => 0,
    }
}

fn menu(glance: Option<&Glance>) -> Vec<TrayItem> {
    let mut items = Vec::new();
    for group in glance.map(|g| g.groups.as_slice()).unwrap_or_default() {
        items.extend(group.iter().map(|r| {
            let id = if r.ask.is_empty() { format!("{}:{}", r.page, r.key) } else { format!("ask:{}", r.ask) };
            TrayItem::action(id, r.text.clone()).enabled(!r.page.is_empty() || !r.ask.is_empty())
        }));
        items.push(TrayItem::Separator);
    }
    if items.is_empty() {
        items.extend([TrayItem::action("now:away", "Body is not running"), TrayItem::Separator]);
    }
    items.extend([TrayItem::action("open", "Open Body"), TrayItem::action("quit", "Quit")]);
    items
}

fn turn(app: &AppHandle<Body>, id: &str) {
    let page = id.split(':').next().unwrap_or_default();
    if let Some((tab, _)) = TABS.iter().find(|(_, name)| name.eq_ignore_ascii_case(page)) {
        let tab = *tab;
        app.update(move |s, tx| s.go(tab, tx));
    }
    present(app);
}

pub fn present(app: &AppHandle<Body>) {
    app.set_dock_icon(true);
    app.open();
}

pub fn put(slot: &Slot, app: AppHandle<Body>) {
    let spec =
        TraySpec::new("si.wlkr.body", "Body", icon(0)).icon_name(system::figure(0)).tooltip("Body").menu(menu(None)).menu_on_primary_click(true);
    let held = Arc::clone(slot);
    let made = Tray::new(spec, move |event| match event {
        TrayEvent::MenuOpened => {
            let glance = line::glance();
            if let Some(tray) = held.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
                tray.set_menu(menu(glance.as_ref()));
            }
        }
        TrayEvent::Activate { token: Some(token) } => {
            app.set_dock_icon(true);
            app.activate(token);
        }
        TrayEvent::Menu(id) if id.as_str() == "quit" => {
            if !line::leave() {
                app.quit();
            }
        }
        TrayEvent::Menu(id) if id.as_str() == "ask:refresh" => app.update(|s, _| s.refresh()),
        TrayEvent::Menu(id) => turn(&app, &id),
        TrayEvent::Activate { .. } => present(&app),
        _ => {}
    });
    if let Ok(tray) = made {
        *slot.lock().unwrap_or_else(|e| e.into_inner()) = Some(tray);
    }
}

pub fn tell(slot: &Slot, glance: Option<&Glance>, shown: &mut usize) {
    if let Some(tray) = slot.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
        tray.set_menu(menu(glance));
        let bars = lit(glance);
        if *shown != bars && tray.set_icon(icon(bars)).is_ok() {
            tray.set_icon_name(system::figure(bars));
            tray.set_tooltip(glance.map_or("Body is not running", |g| g.line.as_str()));
            *shown = bars;
        }
    }
}
