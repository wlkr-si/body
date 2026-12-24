use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

use rune::{AppHandle, TextEdit, Tx};
use serde_json::json;

use crate::line::{self, Context, Failed, Fleet, Found, Kept, Links, Now, Page, Placement, Shared, Stack, Trend};

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum Tab {
    #[default]
    Now,
    Memory,
    Fleet,
    Tools,
    Context,
    Yoke,
}

pub const TABS: [(Tab, &str); 6] =
    [(Tab::Now, "Now"), (Tab::Memory, "Memory"), (Tab::Fleet, "Fleet"), (Tab::Tools, "Tools"), (Tab::Context, "Context"), (Tab::Yoke, "Yoke")];

pub const SPANS: [(&str, &str, u64); 3] = [("span-1h", "1 hour", 60), ("span-6h", "6 hours", 360), ("span-24h", "24 hours", 1440)];

pub const KINDS: [(&str, &str, &str); 4] =
    [("kind-all", "Everything", ""), ("kind-memory", "Memories", "memory"), ("kind-skill", "Skills", "skill"), ("kind-rule", "Rules", "rule")];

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

#[derive(Default)]
pub struct Draft {
    pub title: TextEdit,
    pub text: TextEdit,
    pub trouble: String,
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
    pub query: TextEdit,
    pub kind: usize,
    pub found: Found,
    pub picked: Option<String>,
    pub page: Option<Page>,
    pub draft: Option<Draft>,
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
    pub landed: u64,
    searches: u64,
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
            query: TextEdit::new(""),
            kind: 0,
            found: Found::default(),
            picked: None,
            page: None,
            draft: None,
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
            landed: 0,
            searches: 0,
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

    pub fn go(&mut self, tab: Tab, tx: &mut Tx) {
        self.tab = tab;
        self.copied = false;
        self.notice = None;
        match tab {
            Tab::Now => self.signal.wake(),
            Tab::Memory => {
                self.search();
                tx.focus("search", false);
            }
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

    pub fn search(&mut self) {
        self.searches += 1;
        let turn = self.searches;
        let request = json!({ "ask": "recall", "query": self.query.text, "kind": KINDS[self.kind].2, "most": 1000 });
        self.later(
            move || line::ask::<Found>(request),
            move |s, r| {
                if s.searches != turn {
                    return;
                }
                if let Ok(found) = r {
                    let kept = s.picked.as_ref().is_some_and(|id| found.hits.iter().any(|h| &h.id == id));
                    s.found = found;
                    s.landed = turn;
                    if !kept && s.draft.is_none() {
                        s.pick(s.found.hits.first().map(|h| h.id.clone()));
                    }
                }
            },
        );
    }

    pub fn pick(&mut self, id: Option<String>) {
        self.draft = None;
        self.picked = id.clone();
        let Some(id) = id else {
            self.page = None;
            return;
        };
        let wanted = id.clone();
        self.later(
            move || line::ask::<Page>(json!({ "ask": "read", "id": id })),
            move |s, r| {
                if s.picked.as_deref() == Some(wanted.as_str()) {
                    s.page = r.ok();
                }
            },
        );
    }

    pub fn step(&mut self, by: isize, tx: &mut Tx) {
        if self.found.hits.is_empty() {
            return;
        }
        let at = self.picked.as_ref().and_then(|id| self.found.hits.iter().position(|h| &h.id == id));
        let next = at.map_or(0, |i| (i as isize + by).clamp(0, self.found.hits.len() as isize - 1) as usize);
        let id = self.found.hits[next].id.clone();
        tx.instant();
        tx.scroll_into_view(id.clone());
        self.pick(Some(id));
    }

    pub fn compose(&mut self, tx: &mut Tx) {
        self.tab = Tab::Memory;
        self.notice = None;
        self.draft = Some(Draft::default());
        tx.focus("draft-title", false);
    }

    pub fn keep(&mut self) {
        let Some(draft) = &self.draft else { return };
        let request = json!({ "ask": "remember", "title": draft.title.text, "text": draft.text.text });
        self.later(
            move || line::ask::<Kept>(request),
            |s, r| match r {
                Ok(kept) => {
                    s.draft = None;
                    s.query.clear();
                    s.pick(Some(kept.id));
                    s.search();
                }
                Err(Failed::Said(why)) => {
                    if let Some(draft) = &mut s.draft {
                        draft.trouble = why;
                    }
                }
                Err(Failed::Away) => {}
            },
        );
    }

    pub fn forget(&mut self) {
        let Some(page) = self.page.take() else { return };
        self.picked = None;
        self.later(
            move || line::ask::<Kept>(json!({ "ask": "forget", "id": page.id })),
            move |s, r| {
                match r {
                    Ok(kept) => s.notice = Some(Notice { line: format!("Forgot {}", page.title), undo: kept.old }),
                    Err(Failed::Said(why)) => s.say(why),
                    Err(Failed::Away) => {}
                }
                s.search();
            },
        );
    }

    pub fn say(&mut self, line: impl Into<String>) {
        self.notice = Some(Notice { line: line.into(), undo: String::new() });
    }

    pub fn undo(&mut self) {
        let Some(notice) = self.notice.take() else { return };
        self.later(
            move || line::ask::<Kept>(json!({ "ask": "restore", "id": notice.undo })),
            |s, r| match r {
                Ok(_) if s.tab == Tab::Context => crate::rules::open(s),
                Ok(kept) => {
                    s.pick(Some(kept.id));
                    s.search();
                }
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
        let key = format!("machines.{name}.shares");
        self.later(
            move || line::tell(&json!({ "ask": "set", "key": key, "value": "on" })),
            move |s, r| match r {
                Ok(v) if v.get("error").is_some() => s.say(format!("{name} could not be accepted")),
                Ok(_) => s.refresh(),
                Err(_) => {}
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
            handle.update(move |s, tx| {
                s.starting = false;
                match done {
                    Ok(()) => {
                        s.away = false;
                        s.go(s.tab, tx);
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
        self.found = line::ask(json!({ "ask": "recall", "query": self.query.text, "most": 1000 })).unwrap_or_default();
        if let Some(first) = self.found.hits.first() {
            self.picked = Some(first.id.clone());
            self.page = line::ask(json!({ "ask": "read", "id": first.id })).ok();
        }
        self.fleet = line::simple("fleet").unwrap_or_default();
        self.shared = line::simple("shared").unwrap_or_default();
        self.links = line::simple("links").unwrap_or_default();
        self.stack = line::simple("stack").unwrap_or_default();
        self.context = line::ask(json!({ "ask": "context", "folder": self.folder })).ok();
        crate::rules::open(self);
        crate::team::open(self);
    }
}
