use std::sync::{Arc, Mutex};

use rune::{AppHandle, Tray, TrayEvent, TrayIcon, TrayItem, TraySpec};

use crate::line::Now;
use crate::state::Body;

const SIDE: u32 = 44;
static GLYPH: &[u8] = include_bytes!("../assets/tray.alpha");

pub type Slot = Arc<Mutex<Option<Tray>>>;

fn icon() -> TrayIcon {
    let pixels = GLYPH.iter().flat_map(|a| [0, 0, 0, *a]).collect::<Vec<u8>>();
    TrayIcon::rgba(SIDE, SIDE, pixels).template(true)
}

fn menu(now: Option<&Now>) -> Vec<TrayItem> {
    let mut items = Vec::new();
    match now {
        Some(now) => {
            let why = now.verdict.reasons.first().map(|r| format!(": {r}")).unwrap_or_default();
            items.push(TrayItem::action("now", format!("{}{why}", now.verdict.line)));
            items.push(TrayItem::Separator);
            for (i, job) in now.jobs.iter().filter(|j| j.cores >= 0.3).take(4).enumerate() {
                let place = if job.project.is_empty() { String::new() } else { format!(" in {}", job.project) };
                items.push(TrayItem::action(format!("job-{i}"), format!("{}{place}, {:.1} cores", job.name, job.cores)));
            }
            items.push(TrayItem::Separator);
        }
        None => items.push(TrayItem::action("now", "Body is not running")),
    }
    items.push(TrayItem::action("open", "Open Body"));
    items.push(TrayItem::action("quit", "Quit"));
    items
}

pub fn put(slot: &Slot, app: AppHandle<Body>) {
    let spec = TraySpec::new("si.wlkr.body", "Body", icon()).tooltip("Body").menu(menu(None));
    let made = Tray::new(spec, move |event| match event {
        TrayEvent::Activate { token: Some(token) } => app.activate(token),
        TrayEvent::Menu(id) if id.as_str() == "quit" => app.quit(),
        _ => app.open(),
    });
    if let Ok(tray) = made {
        *slot.lock().unwrap_or_else(|e| e.into_inner()) = Some(tray);
    }
}

pub fn tell(slot: &Slot, now: Option<&Now>) {
    if let Some(tray) = slot.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
        tray.set_menu(menu(now));
    }
}
