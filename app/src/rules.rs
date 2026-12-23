use std::collections::HashMap;

use rune::{TextEdit, Tx};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::line::{self, Failed, Kept, Me, Page};
use crate::state::{Body, Notice, Tab};

pub const ME: &str = "me";
const HIDDEN: &str = "[hidden]";

#[derive(Clone, Default, Deserialize)]
#[serde(default)]
pub struct Item {
    pub id: String,
    pub kind: String,
    pub title: String,
    pub about: String,
    pub from: String,
    pub path: String,
    pub load: String,
    pub projects: Vec<String>,
    pub tokens: u64,
    pub changed: u64,
    pub editable: bool,
    pub mark: String,
}

#[derive(Clone, Default, Deserialize)]
#[serde(default)]
pub struct Shelf {
    pub items: Vec<Item>,
    pub tokens: u64,
}

#[derive(Clone, Default, Deserialize)]
#[serde(default)]
pub struct Keeper {
    pub name: String,
    pub on: bool,
    pub state: String,
    pub hook: String,
    pub why: String,
}

#[derive(Default, Deserialize)]
struct Keepers {
    agents: Vec<Keeper>,
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum Asking {
    #[default]
    Nothing,
    Leave,
    Drop,
    Clash,
}

#[derive(Default)]
struct Copy {
    title: String,
    text: String,
    mark: String,
}

enum Written {
    Kept(Kept),
    Clash(Copy),
}

#[derive(Default)]
pub struct Sheet {
    pub item: Item,
    pub title: TextEdit,
    pub text: TextEdit,
    pub ready: bool,
    pub saving: bool,
    pub asking: Asking,
    pub trouble: String,
    first: Copy,
    theirs: Copy,
}

impl Sheet {
    pub fn fresh(&self) -> bool {
        self.item.id.is_empty()
    }

    pub fn titled(&self) -> bool {
        self.item.kind == "rule"
    }

    pub fn locked(&self) -> bool {
        !self.ready || self.saving || self.asking != Asking::Nothing
    }

    fn renamed(&self) -> bool {
        self.titled() && self.title.text != self.first.title
    }

    fn changed(&self) -> bool {
        self.item.editable && self.ready && (self.renamed() || self.text.text != self.first.text)
    }

    fn fill(&mut self, copy: Copy) {
        self.title.replace_text(copy.title.clone());
        self.text.replace_text(copy.text.clone());
        self.text.set_caret(0);
        if self.item.editable && copy.text.contains(HIDDEN) {
            self.item.editable = false;
            self.trouble = "Part of this is hidden here, so change it in the file itself.".into();
        }
        self.first = copy;
        self.ready = true;
    }
}

#[derive(Default)]
pub struct Desk {
    pub sees: bool,
    pub shelf: Option<Shelf>,
    pub keepers: Option<Vec<Keeper>>,
    pub trouble: String,
    pub sheet: Option<Sheet>,
    pub mending: bool,
    held: HashMap<String, String>,
    turn: u64,
    at: f32,
    next: Option<String>,
}

impl Desk {
    fn item(&mut self, id: &str) -> Option<&mut Item> {
        self.shelf.as_mut()?.items.iter_mut().find(|i| i.id == id)
    }

    fn take(&mut self, mut shelf: Shelf) {
        for item in &mut shelf.items {
            if self.held.contains_key(&item.id)
                && let Some(shown) = self.item(&item.id)
            {
                item.load = shown.load.clone();
            }
        }
        self.trouble.clear();
        self.shelf = Some(shelf);
    }
}

pub fn open(s: &mut Body) {
    s.rules.turn += 1;
    let turn = s.rules.turn;
    s.later(
        || line::simple::<Shelf>("rules"),
        move |s, r| {
            if s.rules.turn != turn {
                return;
            }
            match r {
                Ok(shelf) => {
                    s.rules.take(shelf);
                    if let (Some(id), Some(handle)) = (s.rules.next.take(), &s.handle) {
                        handle.update(move |s, tx| back(s, &id, false, tx));
                    }
                }
                Err(Failed::Said(why)) => s.rules.trouble = why,
                Err(Failed::Away) => {}
            }
        },
    );
    s.later(
        || line::simple::<Keepers>("agents"),
        move |s, r| {
            if let Ok(all) = r
                && s.rules.turn == turn
            {
                s.rules.keepers = Some(all.agents);
            }
        },
    );
    if s.rules.sheet.as_ref().is_some_and(|sheet| !sheet.ready) {
        load(s);
    }
}

pub fn choose(s: &mut Body, id: &str, load: &str) {
    let Some(item) = s.rules.item(id) else { return };
    if item.load == load {
        return;
    }
    let was = std::mem::replace(&mut item.load, load.to_owned());
    if !s.rules.held.contains_key(id) {
        s.rules.held.insert(id.to_owned(), was);
        send(s, id.to_owned());
    }
}

fn send(s: &mut Body, id: String) {
    let Some(item) = s.rules.item(&id) else {
        s.rules.held.remove(&id);
        return;
    };
    let sent = item.load.clone();
    let request = json!({ "ask": "load", "id": id, "load": sent, "projects": item.projects });
    s.later(
        move || line::ask::<Value>(request),
        move |s, r| {
            if r.is_ok() {
                if s.rules.item(&id).is_some_and(|i| i.load != sent) {
                    s.rules.held.insert(id.clone(), sent);
                    return send(s, id);
                }
                s.rules.held.remove(&id);
                return open(s);
            }
            let was = s.rules.held.remove(&id);
            if let (Some(item), Some(was)) = (s.rules.item(&id), was) {
                item.load = was;
            }
            if let Err(Failed::Said(why)) = r {
                s.say(why);
            }
        },
    );
}

pub fn mend(s: &mut Body) {
    if std::mem::replace(&mut s.rules.mending, true) {
        return;
    }
    s.later(
        || line::simple::<Value>("publish"),
        |s, r| {
            s.rules.mending = false;
            if let Err(Failed::Said(why)) = r {
                s.say(why);
            }
            open(s);
        },
    );
}

fn fetch(item: &Item) -> Result<Copy, Failed> {
    let mark = if item.editable {
        let shelf = line::simple::<Shelf>("rules")?;
        shelf.items.into_iter().find(|i| i.id == item.id).map(|i| i.mark).unwrap_or_default()
    } else {
        String::new()
    };
    let (title, text) = if item.id == ME {
        (item.title.clone(), line::simple::<Me>("me")?.text)
    } else {
        let page = line::ask::<Page>(json!({ "ask": "read", "id": item.id }))?;
        (page.title, page.text)
    };
    Ok(Copy { title, text: text.trim_end().to_owned(), mark })
}

fn load(s: &mut Body) {
    let Some(sheet) = &s.rules.sheet else { return };
    let item = sheet.item.clone();
    let id = item.id.clone();
    s.later(
        move || fetch(&item),
        move |s, r| {
            let Some(sheet) = s.rules.sheet.as_mut().filter(|sheet| sheet.item.id == id && !sheet.ready) else { return };
            match r {
                Ok(copy) => sheet.fill(copy),
                Err(Failed::Said(why)) => sheet.trouble = why,
                Err(Failed::Away) => {}
            }
        },
    );
}

pub fn begin(s: &mut Body, id: &str) {
    let known = s.rules.item(id).cloned();
    let item =
        known.unwrap_or_else(|| Item { id: id.to_owned(), kind: ME.into(), title: "Who you are".into(), editable: id == ME, ..Item::default() });
    s.notice = None;
    s.copied = false;
    s.rules.sheet = Some(Sheet { item, ..Sheet::default() });
    load(s);
}

fn page() -> String {
    format!("scroll-{}", Tab::Context as u8)
}

fn top(tx: &mut Tx) {
    tx.instant();
    tx.read_scroll_offset(page(), |s: &mut Body, pos, _| s.rules.at = pos.map_or(0.0, |p| p.offset[1]));
    tx.scroll_to_instant(page(), 0.0, 0.0);
}

fn back(s: &mut Body, id: &str, ring: bool, tx: &mut Tx) {
    let id = if id.is_empty() { "new-rule" } else { id };
    tx.instant();
    tx.scroll_to_instant(page(), 0.0, s.rules.at);
    tx.focus(id, ring);
}

pub fn show(s: &mut Body, id: &str, tx: &mut Tx) {
    begin(s, id);
    top(tx);
    let editable = s.rules.sheet.as_ref().is_some_and(|sheet| sheet.item.editable);
    tx.focus(if editable { "rule-text" } else { "close" }, !editable && tx.by_keys());
}

pub fn compose(s: &mut Body, tx: &mut Tx) {
    let item = Item { kind: "rule".into(), editable: true, ..Item::default() };
    s.notice = None;
    s.rules.sheet = Some(Sheet { item, ready: true, ..Sheet::default() });
    top(tx);
    tx.focus("rule-title", false);
}

fn close(s: &mut Body, tx: &mut Tx) {
    if let Some(sheet) = s.rules.sheet.take() {
        back(s, &sheet.item.id, tx.by_keys(), tx);
    }
}

fn closed(s: &mut Body, id: String) {
    s.rules.sheet = None;
    s.rules.next = Some(id);
    open(s);
}

pub fn leave(s: &mut Body, tx: &mut Tx) {
    let Some(sheet) = &mut s.rules.sheet else { return };
    if sheet.saving {
        return;
    }
    if sheet.asking != Asking::Nothing {
        return stay(s, tx);
    }
    if sheet.changed() {
        sheet.asking = Asking::Leave;
        tx.instant();
        return tx.focus("stay", tx.by_keys());
    }
    close(s, tx);
}

pub fn stay(s: &mut Body, tx: &mut Tx) {
    if let Some(sheet) = &mut s.rules.sheet {
        sheet.asking = Asking::Nothing;
        tx.instant();
        tx.focus("rule-text", false);
    }
}

pub fn discard(s: &mut Body, tx: &mut Tx) {
    match s.rules.sheet.as_ref().map(|sheet| sheet.asking) {
        Some(Asking::Drop) => bin(s),
        Some(Asking::Leave) => close(s, tx),
        _ => {}
    }
}

pub fn drop(s: &mut Body, tx: &mut Tx) {
    let Some(sheet) = &mut s.rules.sheet else { return };
    if sheet.changed() {
        sheet.asking = Asking::Drop;
        tx.instant();
        return tx.focus("stay", tx.by_keys());
    }
    bin(s);
}

fn bin(s: &mut Body) {
    let Some(sheet) = s.rules.sheet.as_mut().filter(|sheet| !sheet.saving) else { return };
    sheet.saving = true;
    sheet.asking = Asking::Nothing;
    let (id, title) = (sheet.item.id.clone(), sheet.item.title.clone());
    s.later(
        move || line::ask::<Kept>(json!({ "ask": "drop-rule", "id": id })),
        move |s, r| match r {
            Ok(kept) => {
                s.notice = Some(Notice { line: format!("Moved {title} to the trash"), undo: kept.old });
                closed(s, String::new());
            }
            Err(failed) => stuck(s, failed),
        },
    );
}

fn stuck(s: &mut Body, failed: Failed) {
    if let Some(sheet) = &mut s.rules.sheet {
        sheet.saving = false;
        if let Failed::Said(why) = failed {
            sheet.trouble = why;
        }
    }
}

fn write(item: &Item, request: &Value) -> Result<Written, Failed> {
    let reply = line::tell(request)?;
    let Some(why) = reply.get("error").and_then(Value::as_str) else {
        return serde_json::from_value(reply).map(Written::Kept).map_err(|error| Failed::Said(error.to_string()));
    };
    if reply.get("code").and_then(Value::as_str) == Some("conflict") {
        return fetch(item).map(Written::Clash);
    }
    Err(Failed::Said(why.to_owned()))
}

pub fn save(s: &mut Body, tx: &mut Tx) {
    let Some(sheet) = &mut s.rules.sheet else { return };
    if !sheet.item.editable || sheet.locked() {
        return;
    }
    if !sheet.fresh() && !sheet.changed() {
        return close(s, tx);
    }
    if sheet.titled() && sheet.title.text.trim().is_empty() {
        sheet.trouble = "Give it a title first.".into();
        return tx.focus("rule-title", false);
    }
    if sheet.text.text.trim().is_empty() {
        sheet.trouble = "Write something first.".into();
        return tx.focus("rule-text", false);
    }
    let mut request = json!({ "ask": "write-rule", "text": sheet.text.text });
    if !sheet.fresh() {
        request["id"] = json!(sheet.item.id);
    }
    if sheet.renamed() {
        request["title"] = json!(sheet.title.text.trim());
    }
    if !sheet.first.mark.is_empty() {
        request["mark"] = json!(sheet.first.mark);
    }
    sheet.trouble.clear();
    sheet.saving = true;
    let item = sheet.item.clone();
    s.later(
        move || write(&item, &request),
        |s, r| match r {
            Ok(Written::Kept(kept)) => closed(s, kept.id),
            Ok(Written::Clash(theirs)) => {
                if let Some(sheet) = &mut s.rules.sheet {
                    sheet.saving = false;
                    sheet.theirs = theirs;
                    sheet.asking = Asking::Clash;
                }
            }
            Err(failed) => stuck(s, failed),
        },
    );
}

pub fn mine(s: &mut Body, tx: &mut Tx) {
    if let Some(sheet) = &mut s.rules.sheet {
        sheet.first = std::mem::take(&mut sheet.theirs);
        sheet.asking = Asking::Nothing;
        save(s, tx);
    }
}

pub fn theirs(s: &mut Body, tx: &mut Tx) {
    if let Some(sheet) = &mut s.rules.sheet {
        sheet.first = std::mem::take(&mut sheet.theirs);
        sheet.title.replace_text_recorded(sheet.first.title.clone());
        sheet.text.replace_text_recorded(sheet.first.text.clone());
        sheet.text.set_caret(0);
        stay(s, tx);
    }
}
