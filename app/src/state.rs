use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

use rune::{AppHandle, TextEdit};
use serde_json::json;

use crate::line::{self, Context, Failed, Fleet, Kept, Links, Now, Placement, Shared, Stack, Trend};

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum Tab {
    #[default]
    Now,
    Fleet,
    Tools,
    Context,
    Yoke,
}

pub const TABS: [(Tab, &str); 5] = [(Tab::Now, "Now"), (Tab::Fleet, "Fleet"), (Tab::Tools, "Tools"), (Tab::Context, "Context"), (Tab::Yoke, "Yoke")];

pub const SPANS: [(&str, &str, u64); 3] = [("span-1h", "1 hour", 60), ("span-6h", "6 hours", 360), ("span-24h", "24 hours", 1440)];

pub struct Signal {
    pub shown: AtomicBool,
    pub closed: AtomicBool,
    pub minutes: AtomicU64,
    nudge: (Mutex<bool>, Condvar),
}

impl Signal {
    pub fn new(shown: bool) -> Arc<Signal> {
        Arc::new(Signal {
            shown: AtomicBool::new(shown),
            closed: AtomicBool::new(!shown),
            minutes: AtomicU64::new(60),
            nudge: (Mutex::new(false), Condvar::new()),
        })
    }

    pub fn wake(&self) {
        *self.nudge.0.lock().unwrap_or_else(|e| e.into_inner()) = true;
        self.nudge.1.notify_all();
    }

    pub fn rest(&self) {
        let wait = if self.shown.load(Ordering::Relaxed) { Duration::from_millis(2500) } else { Duration::from_secs(20) };
        let gate = self.nudge.0.lock().unwrap_or_else(|e| e.into_inner());
        let (mut gate, _) = self.nudge.1.wait_timeout_while(gate, wait, |woken| !*woken).unwrap_or_else(|e| e.into_inner());
        *gate = false;
    }
}

pub struct Notice {
    pub line: String,
    pub undo: String,
}

pub struct Body {
    pub handle: Option<AppHandle<Body>>,
    pub signal: Arc<Signal>,
    pub tab: Tab,
    pub away: bool,
    pub starting: bool,
    pub trouble: String,
    pub now: Option<Now>,
    pub trend: Trend,
    pub span: usize,
    pub notice: Option<Notice>,
    pub copied: bool,
    pub needs: TextEdit,
    pub fleet: Fleet,
    pub placed: Option<Placement>,
    pub shared: Shared,
    pub refreshing: bool,
    pub links: Links,
    pub stack: Stack,
    pub folder: String,
    pub context: Option<Context>,
    pub rules: crate::rules::Desk,
    pub team: crate::team::Desk,
    places: u64,
}

impl Body {
    pub fn new(signal: Arc<Signal>) -> Body {
        Body {
            handle: None,
            signal,
            tab: Tab::Now,
            away: false,
            starting: false,
            trouble: String::new(),
            now: None,
            trend: Trend::default(),
            span: 0,
            notice: None,
            copied: false,
            needs: TextEdit::new(""),
            fleet: Fleet::default(),
            placed: None,
            shared: Shared::default(),
            refreshing: false,
            links: Links::default(),
            stack: Stack::default(),
            folder: String::new(),
            context: None,
            rules: crate::rules::Desk::default(),
            team: crate::team::Desk::default(),
            places: 0,
        }
    }

    pub fn later<T: Send + 'static>(
        &mut self,
        work: impl FnOnce() -> Result<T, Failed> + Send + 'static,
        land: impl FnOnce(&mut Body, Result<T, Failed>) + Send + 'static,
    ) {
        let finish = move |s: &mut Body, result: Result<T, Failed>| {
            if matches!(result, Err(Failed::Away)) {
                s.away = true;
            }
            land(s, result);
        };
        let Some(handle) = self.handle.clone() else {
            finish(self, work());
            return;
        };
        rune::task::spawn("body request", move || {
            let result = work();
            handle.update(move |s, _| finish(s, result));
        })
        .ok();
    }

    pub fn go(&mut self, tab: Tab) {
        self.tab = tab;
        self.copied = false;
        self.notice = None;
        match tab {
            Tab::Now => self.signal.wake(),
            Tab::Fleet => {
                self.later(
                    || line::simple::<Fleet>("fleet"),
                    |s, r| {
                        if let Ok(v) = r {
                            s.fleet = v
                        }
                    },
                );
                self.place();
                self.share();
            }
            Tab::Tools => {
                self.later(
                    || line::simple::<Links>("links"),
                    |s, r| {
                        if let Ok(v) = r {
                            s.links = v
                        }
                    },
                );
                self.later(
                    || line::simple::<Stack>("stack"),
                    |s, r| {
                        if let Ok(v) = r {
                            s.stack = v
                        }
                    },
                );
            }
            Tab::Context => {
                self.brief();
                crate::rules::open(self);
            }
            Tab::Yoke => crate::team::open(self),
        }
    }

    pub fn back(&mut self) {
        if self.tab == Tab::Yoke {
            crate::team::open(self);
        }
    }

    pub fn say(&mut self, line: impl Into<String>) {
        self.notice = Some(Notice { line: line.into(), undo: String::new() });
    }

    pub fn undo(&mut self) {
        let Some(notice) = self.notice.take() else { return };
        self.later(
            move || line::ask::<Kept>(json!({ "ask": "restore", "id": notice.undo })),
            |s, r| match r {
                Ok(_) => crate::rules::open(s),
                Err(Failed::Said(why)) => s.say(why),
                Err(Failed::Away) => {}
            },
        );
    }

    pub fn place(&mut self) {
        self.places += 1;
        let turn = self.places;
        let needs: Vec<String> = self.needs.text.split([',', ' ']).map(|n| n.trim().to_lowercase()).filter(|n| !n.is_empty() && n != "and").collect();
        self.later(
            move || line::ask::<Placement>(json!({ "ask": "place", "needs": needs, "heavy": true })),
            move |s, r| {
                if s.places == turn
                    && let Ok(v) = r
                {
                    s.placed = Some(v)
                }
            },
        );
    }

    pub fn share(&mut self) {
        self.later(
            || line::simple::<Shared>("shared"),
            |s, r| {
                if let Ok(v) = r {
                    s.shared = v
                }
            },
        );
    }

    pub fn refresh(&mut self) {
        if self.refreshing {
            return;
        }
        self.refreshing = true;
        self.later(line::refresh, |s, r| {
            s.refreshing = false;
            match r {
                Ok(v) => s.shared = v,
                Err(Failed::Said(why)) => s.say(why),
                Err(Failed::Away) => {}
            }
            s.later(
                || line::simple::<Fleet>("fleet"),
                |s, r| {
                    if let Ok(v) = r {
                        s.fleet = v
                    }
                },
            );
        });
    }

    pub fn accept(&mut self, name: String) {
        self.later(
            move || line::ask::<serde_json::Value>(json!({ "ask": "accept", "id": name })),
            |s, r| match r {
                Ok(_) => s.refresh(),
                Err(Failed::Said(why)) => s.say(why),
                Err(Failed::Away) => {}
            },
        );
    }

    pub fn brief(&mut self) {
        let folder = self.folder.clone();
        self.later(
            move || line::ask::<Context>(json!({ "ask": "context", "folder": folder })),
            |s, r| {
                if let Ok(v) = r {
                    s.context = Some(v)
                }
            },
        );
    }

    pub fn start(&mut self) {
        self.starting = true;
        self.trouble.clear();
        let Some(handle) = self.handle.clone() else { return };
        rune::task::spawn("start body", move || {
            let done = line::start();
            handle.update(move |s, _| {
                s.starting = false;
                match done {
                    Ok(()) => {
                        s.away = false;
                        s.go(s.tab);
                    }
                    Err(why) => s.trouble = why,
                }
                s.signal.wake();
            });
        })
        .ok();
    }

    pub fn fill(&mut self) {
        self.now = line::simple("now").ok();
        self.away = self.now.is_none();
        self.trend = line::ask(json!({ "ask": "trend", "minutes": 60, "points": 120 })).unwrap_or_default();
        self.fleet = line::simple("fleet").unwrap_or_default();
        self.shared = line::simple("shared").unwrap_or_default();
        self.links = line::simple("links").unwrap_or_default();
        self.stack = line::simple("stack").unwrap_or_default();
        self.context = line::ask(json!({ "ask": "context", "folder": self.folder })).ok();
        crate::rules::open(self);
        crate::team::open(self);
    }
}
