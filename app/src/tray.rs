use std::sync::{Arc, Mutex};

use rune::{AppHandle, Tray, TrayEvent, TrayIcon, TrayItem, TraySpec};

use crate::line::{self, Now};
use crate::state::Body;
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

fn lit(now: Option<&Now>) -> usize {
    match now.map(|n| n.verdict.state.as_str()) {
        Some("strained") => 3,
        Some("busy") => 2,
        Some(_) => 1,
        None => 0,
    }
}

fn menu(now: Option<&Now>) -> Vec<TrayItem> {
    let mut items = Vec::new();
    match now {
        Some(now) => {
            let why = now.verdict.reasons.first().map(|r| format!(": {r}")).unwrap_or_default();
            items.push(TrayItem::action("now", format!("{}{why}", now.verdict.line)));
            items.push(TrayItem::Separator);
            let above = items.len();
            for (i, job) in now.jobs.iter().filter(|j| j.cores >= 0.3).take(4).enumerate() {
                let place = if job.project.is_empty() { String::new() } else { format!(" in {}", job.project) };
                items.push(TrayItem::action(format!("job-{i}"), format!("{}{place}, {:.1} cores", job.name, job.cores)));
            }
            if items.len() > above {
                items.push(TrayItem::Separator);
            }
        }
        None => items.push(TrayItem::action("now", "Body is not running")),
    }
    items.push(TrayItem::action("open", "Open Body"));
    items.push(TrayItem::action("quit", "Quit"));
    items
}

pub fn present(app: &AppHandle<Body>) {
    app.set_dock_icon(true);
    app.open();
}

pub fn put(slot: &Slot, app: AppHandle<Body>) {
    let spec = TraySpec::new("si.wlkr.body", "Body", icon(0)).icon_name(system::figure(0)).tooltip("Body").menu(menu(None));
    let made = Tray::new(spec, move |event| match event {
        TrayEvent::Activate { token: Some(token) } => {
            app.set_dock_icon(true);
            app.activate(token);
        }
        TrayEvent::Menu(id) if id.as_str() == "quit" => {
            if !line::leave() {
                app.quit();
            }
        }
        TrayEvent::Activate { .. } | TrayEvent::Menu(_) => present(&app),
        _ => {}
    });
    if let Ok(tray) = made {
        *slot.lock().unwrap_or_else(|e| e.into_inner()) = Some(tray);
    }
}

pub fn tell(slot: &Slot, now: Option<&Now>, shown: &mut usize) {
    if let Some(tray) = slot.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
        tray.set_menu(menu(now));
        let bars = lit(now);
        if *shown != bars && tray.set_icon(icon(bars)).is_ok() {
            tray.set_icon_name(system::figure(bars));
            tray.set_tooltip(now.map_or("Body is not running", |n| n.verdict.line.as_str()));
            *shown = bars;
        }
    }
}
