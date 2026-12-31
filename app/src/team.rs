use rune::{TextEdit, Tx};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use crate::line::{self, Failed};
use crate::state::Body;

pub const MOST: u32 = 8;

const EFFORTS: [&str; 6] = ["reasoningEffort", "effort", "reasoning_effort", "reasoning", "variant", "thought_level"];
const SPEEDS: [&str; 2] = ["serviceTier", "fastMode"];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Tier {
    Top,
    #[default]
    Middle,
    Low,
}

pub const TIERS: [(Tier, &str, &str); 3] = [(Tier::Top, "top", "Top"), (Tier::Middle, "middle", "Middle"), (Tier::Low, "low", "Low-cost")];

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Layer {
    Orchestrators,
    Workers,
}

#[derive(Clone, Deserialize)]
pub struct Knob {
    pub id: String,
    pub values: Vec<Value>,
    #[serde(default)]
    pub default: Option<Value>,
}

#[derive(Clone, Deserialize)]
pub struct Model {
    pub id: String,
    pub label: String,
    #[serde(default)]
    pub options: Vec<Knob>,
}

#[derive(Clone, Deserialize)]
pub struct Provider {
    pub id: String,
    pub name: String,
    pub models: Vec<Model>,
}

#[derive(Clone, Default, Deserialize)]
pub struct Catalog {
    #[serde(default)]
    pub providers: Vec<Provider>,
}

#[derive(Clone, Deserialize, Serialize)]
pub struct Effort {
    pub option: String,
    pub min: String,
    pub max: String,
}

#[derive(Clone, Deserialize, Serialize)]
pub struct Pick {
    pub provider: String,
    pub model: String,
    #[serde(default)]
    pub options: Map<String, Value>,
    #[serde(default, rename = "useFor", skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tier: Option<Tier>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub effort: Option<Effort>,
    #[serde(flatten)]
    pub rest: Map<String, Value>,
}

#[derive(Clone, Deserialize)]
pub struct Burn {
    pub provider: String,
    pub model: String,
    pub models: Vec<String>,
    pub summary: String,
}

#[derive(Clone, Deserialize)]
struct Team {
    #[serde(default)]
    orchestrators: Vec<Pick>,
    #[serde(default)]
    workers: Vec<Pick>,
    #[serde(default = "four")]
    parallel: u32,
    #[serde(default)]
    updated: Option<String>,
}

fn four() -> u32 {
    4
}

#[derive(Clone, Deserialize)]
struct Loaded {
    #[serde(default)]
    team: Option<Team>,
    #[serde(default)]
    models: Catalog,
    #[serde(default)]
    burn: Option<Burn>,
}

pub struct Entry {
    pub id: u64,
    pub pick: Pick,
    pub note: TextEdit,
}

pub struct Draft {
    pub orchestrators: Vec<Entry>,
    pub workers: Vec<Entry>,
    pub parallel: u32,
}

#[derive(Clone, Default, PartialEq, Eq)]
enum Phase {
    #[default]
    Clean,
    Saving,
    Saved(u64),
    Gone,
    Refused(String),
    Conflict,
}

pub enum Bar {
    Clean,
    Dirty,
    Saving,
    Saved,
    Failed(String),
    Conflict,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Spot {
    Start,
    Add(Layer, Option<Tier>),
    Swap(u64),
}

pub enum Open {
    Menu(u64, Option<[f32; 4]>),
    Models { spot: Spot, query: Box<TextEdit>, at: Option<(String, String)> },
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum End {
    Min,
    Max,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Span {
    pub min: usize,
    pub max: usize,
}

pub struct Hold {
    pub id: u64,
    before: Span,
    now: Span,
    end: Option<End>,
}

#[derive(Default)]
pub struct Desk {
    pub draft: Option<Draft>,
    pub catalog: Catalog,
    pub open: Option<Open>,
    pub aim: Option<(u64, Span)>,
    pub trouble: String,
    pub burn: Option<Burn>,
    pub burn_trouble: String,
    hold: Option<Hold>,
    print: Value,
    updated: Option<String>,
    phase: Phase,
    reading: bool,
    made: u64,
    saves: u64,
    burning: bool,
}

enum Outcome {
    Kept(Option<String>),
    Refused(String),
    Conflict,
}

pub struct Choice {
    pub provider: String,
    pub model: String,
    pub name: String,
}

pub fn word(value: &Value) -> String {
    value.as_str().map_or_else(|| value.to_string(), str::to_owned)
}

pub fn pace(value: &Value) -> String {
    match word(value).as_str() {
        "default" | "false" => "Standard".to_owned(),
        "priority" => "Priority".to_owned(),
        "true" => "Fast".to_owned(),
        "ultrafast" => "Ultrafast".to_owned(),
        other => other.to_owned(),
    }
}

fn plain(value: &Value) -> bool {
    value.as_str() == Some("default") || value.as_bool() == Some(false)
}

pub fn title(label: &str) -> String {
    let label = label.strip_suffix(" (Go)").unwrap_or(label);
    if let Some(rest) = label.strip_prefix("GPT-") {
        let cut = rest.find(|c: char| !c.is_ascii_digit() && c != '.').unwrap_or(rest.len());
        if cut > 0
            && let Some(name) = rest[cut..].strip_prefix('-')
        {
            return format!("GPT-{} {name}", &rest[..cut]);
        }
    }
    label.to_owned()
}

impl Model {
    fn effort(&self) -> Option<&Knob> {
        self.options.iter().find(|o| EFFORTS.contains(&o.id.as_str()))
    }

    pub fn levels(&self) -> Vec<String> {
        self.effort().map(|o| o.values.iter().map(word).collect()).unwrap_or_default()
    }

    pub fn speed(&self) -> Option<&Knob> {
        self.options.iter().find(|o| SPEEDS.contains(&o.id.as_str()) && o.values.len() > 1)
    }
}

impl Catalog {
    pub fn find(&self, provider: &str, model: &str) -> Option<&Model> {
        self.providers.iter().find(|p| p.id == provider)?.models.iter().find(|m| m.id == model)
    }

    pub fn source(&self, provider: &str, model: &str) -> String {
        if provider == "opencode" {
            return if model.starts_with("opencode-go/") {
                "OpenCode Go"
            } else if model.starts_with("opencode/") {
                "OpenCode Free"
            } else {
                "Local"
            }
            .to_owned();
        }
        self.providers.iter().find(|p| p.id == provider).map_or(provider, |p| &p.name).to_owned()
    }

    fn switch(&self, before: Option<&Pick>, provider: &str, id: &str) -> Pick {
        let model = self.find(provider, id);
        let mut next = Pick {
            provider: provider.to_owned(),
            model: id.to_owned(),
            options: Map::new(),
            note: None,
            tier: before.and_then(|p| p.tier),
            effort: None,
            rest: Map::new(),
        };
        if let Some(speed) = model.and_then(Model::speed) {
            let kept = before.and_then(|p| p.options.get(&speed.id)).filter(|v| speed.values.contains(v));
            let value = kept.or_else(|| speed.values.iter().find(|v| plain(v))).or(speed.default.as_ref()).or(speed.values.first());
            if let Some(value) = value {
                next.options.insert(speed.id.clone(), value.clone());
            }
        }
        if let Some(effort) = model.and_then(Model::effort) {
            let levels: Vec<String> = effort.values.iter().map(word).collect();
            let usual = effort.default.as_ref().map(word).or_else(|| levels.first().cloned()).unwrap_or_default();
            let old = before.and_then(|p| p.effort.as_ref());
            let keep = |level: Option<&String>| level.filter(|l| levels.contains(l)).unwrap_or(&usual).clone();
            let (min, max) = (keep(old.map(|e| &e.min)), keep(old.map(|e| &e.max)));
            let place = |level: &String| levels.iter().position(|l| l == level);
            let max = if place(&min) <= place(&max) { max } else { min.clone() };
            next.effort = Some(Effort { option: effort.id.clone(), min, max });
        }
        next
    }
}

impl Entry {
    pub fn tier(&self) -> Tier {
        self.pick.tier.unwrap_or_default()
    }

    fn sent(&self) -> Pick {
        let note = self.note.text.trim();
        Pick { note: (!note.is_empty()).then(|| note.to_owned()), ..self.pick.clone() }
    }

    pub fn is(&self, provider: &str, model: &str) -> bool {
        self.pick.provider == provider && self.pick.model == model
    }
}

impl Draft {
    pub fn layer(&self, layer: Layer) -> &Vec<Entry> {
        match layer {
            Layer::Orchestrators => &self.orchestrators,
            Layer::Workers => &self.workers,
        }
    }

    fn layer_mut(&mut self, layer: Layer) -> &mut Vec<Entry> {
        match layer {
            Layer::Orchestrators => &mut self.orchestrators,
            Layer::Workers => &mut self.workers,
        }
    }

    pub fn entry(&mut self, id: u64) -> Option<&mut Entry> {
        self.orchestrators.iter_mut().chain(self.workers.iter_mut()).find(|e| e.id == id)
    }

    pub fn home(&self, id: u64) -> Option<(Layer, &Entry)> {
        let lead = self.orchestrators.iter().find(|e| e.id == id).map(|e| (Layer::Orchestrators, e));
        lead.or_else(|| self.workers.iter().find(|e| e.id == id).map(|e| (Layer::Workers, e)))
    }

    fn sent(&self) -> Value {
        let leads: Vec<Pick> = self.orchestrators.iter().map(Entry::sent).collect();
        let workers: Vec<Pick> = TIERS
            .iter()
            .flat_map(|(tier, _, _)| self.workers.iter().filter(move |e| e.tier() == *tier).map(move |e| Pick { tier: Some(*tier), ..e.sent() }))
            .collect();
        json!({ "orchestrators": leads, "workers": workers, "parallel": self.parallel })
    }

    pub fn key(&self, id: u64) -> String {
        let Some((layer, entry)) = self.home(id) else { return String::new() };
        let all = self.layer(layer);
        let twins = |f: &dyn Fn(&&Entry) -> bool| all.iter().filter(f).count() > 1;
        let mut name = entry.pick.model.clone();
        if twins(&|e| e.pick.model == entry.pick.model) {
            name = format!("{}-{name}", entry.pick.provider);
        }
        if twins(&|e| e.is(&entry.pick.provider, &entry.pick.model)) {
            let nth = all.iter().filter(|e| e.is(&entry.pick.provider, &entry.pick.model)).position(|e| e.id == id).unwrap_or(0);
            name = format!("{name}-{}", nth + 1);
        }
        format!("{}-{}", if layer == Layer::Workers { "worker" } else { "orchestrator" }, name.replace(['/', ' '], "-"))
    }
}

impl Desk {
    pub fn dirty(&self) -> bool {
        self.draft.as_ref().is_some_and(|d| d.sent() != self.print)
    }

    pub fn bar(&self) -> Bar {
        match (&self.phase, self.dirty()) {
            (Phase::Saving, _) => Bar::Saving,
            (Phase::Gone, true) => Bar::Failed("Body is not answering. Your changes are still here.".to_owned()),
            (Phase::Refused(why), true) => Bar::Failed(why.clone()),
            (Phase::Conflict, true) => Bar::Conflict,
            (_, true) => Bar::Dirty,
            (Phase::Saved(_), false) => Bar::Saved,
            _ => Bar::Clean,
        }
    }

    fn touched(&mut self) {
        if !matches!(self.phase, Phase::Saving | Phase::Conflict) {
            self.phase = Phase::Clean;
        }
    }

    fn enter(&mut self, pick: Pick) -> Entry {
        self.made += 1;
        Entry { id: self.made, note: TextEdit::new(pick.note.clone().unwrap_or_default()), pick }
    }

    fn adopt(&mut self, loaded: Loaded) {
        let team = loaded.team.unwrap_or(Team { orchestrators: vec![], workers: vec![], parallel: four(), updated: None });
        let draft = Draft {
            orchestrators: team.orchestrators.into_iter().map(|p| self.enter(p)).collect(),
            workers: team.workers.into_iter().map(|p| self.enter(p)).collect(),
            parallel: team.parallel,
        };
        self.catalog = loaded.models;
        self.print = draft.sent();
        self.draft = Some(draft);
        self.updated = team.updated;
        self.burn = loaded.burn;
        self.burn_trouble.clear();
        self.phase = Phase::Clean;
        self.trouble.clear();
        self.open = None;
        self.aim = None;
        self.hold = None;
    }

    pub fn choices(&self) -> Vec<(String, Vec<Choice>)> {
        let (Some(draft), Some(Open::Models { spot, query, .. })) = (&self.draft, &self.open) else { return vec![] };
        let (layer, own) = match spot {
            Spot::Start => (Layer::Orchestrators, None),
            Spot::Add(layer, _) => (*layer, None),
            Spot::Swap(id) => match draft.home(*id) {
                Some((layer, entry)) => (layer, Some(entry)),
                None => return vec![],
            },
        };
        let taken = draft.layer(layer);
        let mut groups: Vec<(String, Vec<Choice>)> = vec![];
        for provider in &self.catalog.providers {
            for model in &provider.models {
                let current = own.is_some_and(|e| e.is(&provider.id, &model.id));
                if !current && taken.iter().any(|e| e.is(&provider.id, &model.id)) {
                    continue;
                }
                let source = self.catalog.source(&provider.id, &model.id);
                let choice = Choice { provider: provider.id.clone(), model: model.id.clone(), name: title(&model.label) };
                match groups.iter_mut().find(|(name, _)| *name == source) {
                    Some((_, list)) => list.push(choice),
                    None => groups.push((source, vec![choice])),
                }
            }
        }
        matching(groups, &query.text)
    }
}

fn met(word: &str, text: &str) -> usize {
    let mut best = 0;
    for (at, _) in text.match_indices(word) {
        if !text[..at].chars().next_back().is_some_and(char::is_alphanumeric) {
            return 2;
        }
        best = 1;
    }
    best
}

fn matching(groups: Vec<(String, Vec<Choice>)>, query: &str) -> Vec<(String, Vec<Choice>)> {
    let query = query.to_lowercase();
    let mut words: Vec<&str> = vec![];
    for word in query.split_whitespace() {
        if !words.contains(&word) {
            words.push(word);
        }
    }
    if words.is_empty() {
        return groups;
    }
    let weight = words.len() + 1;
    let mut ranked: Vec<(usize, String, Vec<Choice>)> = groups
        .into_iter()
        .filter_map(|(source, list)| {
            let heading = source.to_lowercase();
            let mut hits: Vec<(usize, Choice)> = list
                .into_iter()
                .filter_map(|choice| {
                    let (name, id) = (choice.name.to_lowercase(), choice.model.to_lowercase());
                    let mut score = 0;
                    for word in &words {
                        match met(word, &name) {
                            0 => match met(word, &heading).max(met(word, &id)) {
                                0 => return None,
                                around => score += usize::from(around == 2),
                            },
                            named => score += weight * weight + if named == 2 { weight } else { 0 },
                        }
                    }
                    Some((score, choice))
                })
                .collect();
            hits.sort_by_key(|(score, _)| std::cmp::Reverse(*score));
            let best = hits.first()?.0;
            Some((best, source, hits.into_iter().map(|(_, choice)| choice).collect()))
        })
        .collect();
    ranked.sort_by_key(|(score, _, _)| std::cmp::Reverse(*score));
    ranked.into_iter().map(|(_, source, list)| (source, list)).collect()
}

pub fn open(s: &mut Body) {
    if s.team.reading || s.team.burning || s.team.phase == Phase::Saving {
        return;
    }
    s.team.reading = true;
    let turn = s.team.saves;
    s.later(
        || line::simple::<Loaded>("yoke"),
        move |s, r| {
            s.away &= r.is_err();
            let desk = &mut s.team;
            desk.reading = false;
            if desk.saves != turn {
                return;
            }
            match r {
                Ok(loaded) if desk.draft.is_none() => desk.adopt(loaded),
                Ok(loaded) => {
                    let moved = loaded.team.as_ref().and_then(|t| t.updated.as_ref()) != desk.updated.as_ref();
                    if moved && !desk.dirty() {
                        desk.adopt(loaded);
                        return;
                    }
                    desk.catalog = loaded.models;
                    desk.burn = loaded.burn;
                    if moved {
                        desk.phase = Phase::Conflict;
                    } else if desk.phase == Phase::Gone {
                        desk.phase = Phase::Clean;
                    }
                }
                Err(Failed::Said(why)) => {
                    if desk.draft.is_none() {
                        desk.trouble = why;
                    }
                }
                Err(Failed::Away) => {}
            }
        },
    );
}

fn reread(s: &mut Body, then: impl FnOnce(&mut Body, Loaded) + Send + 'static) {
    if s.team.burning || s.team.phase == Phase::Saving {
        return;
    }
    s.team.saves += 1;
    let turn = s.team.saves;
    s.later(
        || line::simple::<Loaded>("yoke"),
        move |s, r| {
            s.away &= r.is_err();
            if s.team.saves != turn {
                return;
            }
            match r {
                Ok(loaded) => {
                    s.team.burn = loaded.burn.clone();
                    then(s, loaded);
                }
                Err(Failed::Said(why)) => s.team.phase = Phase::Refused(why),
                Err(Failed::Away) => s.team.phase = Phase::Gone,
            }
        },
    );
}

pub fn discard(s: &mut Body) {
    reread(s, |s, loaded| s.team.adopt(loaded));
}

pub fn keep_mine(s: &mut Body) {
    reread(s, |s, loaded| send(s, loaded.team.and_then(|t| t.updated)));
}

pub fn save(s: &mut Body) {
    let updated = s.team.updated.clone();
    send(s, updated);
}

fn hand_in(team: &Value) -> Result<Outcome, Failed> {
    let reply = line::send(&json!({ "ask": "set-team", "text": team.to_string() })).map_err(|_| Failed::Away)?;
    let reply: Value = serde_json::from_str(&reply).map_err(|_| Failed::Away)?;
    let said = |key: &str| reply.get(key).and_then(Value::as_str).map(str::to_owned);
    Ok(match (said("error"), said("code").as_deref()) {
        (Some(_), Some("conflict")) => Outcome::Conflict,
        (Some(why), _) => Outcome::Refused(why),
        (None, _) => Outcome::Kept(said("updated")),
    })
}

fn send(s: &mut Body, updated: Option<String>) {
    let desk = &mut s.team;
    if desk.burning || desk.phase == Phase::Saving || !desk.dirty() {
        return;
    }
    let Some(print) = desk.draft.as_ref().map(Draft::sent) else { return };
    let mut team = print.clone();
    if let Some(updated) = updated {
        team["updated"] = updated.into();
    }
    desk.phase = Phase::Saving;
    desk.saves += 1;
    let turn = desk.saves;
    s.later(
        move || hand_in(&team),
        move |s, r| {
            s.away &= r.is_err();
            let desk = &mut s.team;
            match r {
                Ok(Outcome::Kept(updated)) => {
                    desk.print = print;
                    desk.updated = updated;
                    desk.phase = Phase::Saved(turn);
                    open(s);
                    rest(s, turn);
                }
                Ok(Outcome::Conflict) => desk.phase = Phase::Conflict,
                Ok(Outcome::Refused(why)) | Err(Failed::Said(why)) => desk.phase = Phase::Refused(why),
                Err(Failed::Away) => desk.phase = Phase::Gone,
            }
        },
    );
}

fn rest(s: &mut Body, turn: u64) {
    if s.handle.is_none() {
        return;
    }
    s.later(
        || {
            std::thread::sleep(std::time::Duration::from_millis(1600));
            Ok(())
        },
        move |s, _| {
            if s.team.phase == Phase::Saved(turn) {
                s.team.phase = Phase::Clean;
            }
        },
    );
}

#[derive(Deserialize)]
struct SavedBurn {
    updated: String,
    burn: Option<Burn>,
}

pub fn toggle_burn(s: &mut Body, provider: &str, model: &str) {
    let stop = s.team.burn.as_ref().is_some_and(|b| b.provider == provider && b.model == model);
    if stop {
        stop_burn(s);
    } else {
        set_burn(s, provider, model);
    }
}

pub fn stop_burn(s: &mut Body) {
    set_burn(s, "", "off");
}

fn set_burn(s: &mut Body, provider: &str, model: &str) {
    if s.team.burning || matches!(s.team.phase, Phase::Saving | Phase::Conflict) {
        return;
    }
    let request = json!({ "ask": "burn", "id": model, "key": provider, "mark": s.team.updated.as_deref().unwrap_or_default() });
    s.team.burn_trouble.clear();
    s.team.burning = true;
    s.team.saves += 1;
    s.later(
        move || line::ask::<SavedBurn>(request),
        |s, r| {
            s.away &= r.is_err();
            s.team.burning = false;
            match r {
                Ok(saved) => {
                    s.team.updated = Some(saved.updated);
                    s.team.burn = saved.burn;
                }
                Err(Failed::Said(why)) => {
                    s.team.burn_trouble = why;
                    open(s);
                }
                Err(Failed::Away) => s.team.burn_trouble = "Body is not answering.".to_owned(),
            }
        },
    );
}

pub fn edit(s: &mut Body, id: u64, change: impl FnOnce(&mut Entry)) {
    if let Some(entry) = s.team.draft.as_mut().and_then(|d| d.entry(id)) {
        change(entry);
        s.team.touched();
    }
}

pub fn count(s: &mut Body, by: i32) {
    if let Some(draft) = &mut s.team.draft {
        draft.parallel = draft.parallel.saturating_add_signed(by).clamp(1, MOST);
        s.team.touched();
    }
}

pub fn note(s: &mut Body, id: u64) -> Option<&mut TextEdit> {
    s.team.draft.as_mut()?.entry(id).map(|e| &mut e.note)
}

fn one_line(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut broke = false;
    for c in text.chars() {
        let breaks = matches!(c, '\n' | '\r');
        if !breaks {
            out.push(c);
        } else if !broke {
            out.push(' ');
        }
        broke = breaks;
    }
    out
}

pub fn noted(s: &mut Body, id: u64) {
    if let Some(edit) = note(s, id)
        && edit.text.contains(['\n', '\r'])
    {
        let at = |byte: usize| one_line(&edit.text[..byte]).len();
        let (anchor, focus, flat) = (at(edit.anchor), at(edit.focus), one_line(&edit.text));
        edit.replace_text_recorded(flat);
        edit.set_selection(anchor, focus);
    }
    s.team.touched();
}

fn key_of(s: &Body, id: u64) -> String {
    s.team.draft.as_ref().map(|d| d.key(id)).unwrap_or_default()
}

pub fn shift(s: &mut Body, id: u64, by: isize) {
    let Some(draft) = &mut s.team.draft else { return };
    let Some((layer, entry)) = draft.home(id) else { return };
    let tier = (layer == Layer::Workers).then(|| entry.tier());
    let all = draft.layer_mut(layer);
    let Some(from) = all.iter().position(|e| e.id == id) else { return };
    let mut to = from.checked_add_signed(by);
    while let Some(entry) = to.and_then(|i| all.get(i)) {
        if tier.is_none_or(|t| entry.tier() == t) {
            break;
        }
        to = to.and_then(|i| i.checked_add_signed(by));
    }
    if let Some(to) = to.filter(|i| *i < all.len()) {
        all.swap(from, to);
        s.team.touched();
    }
}

pub fn retier(s: &mut Body, id: u64, tier: Tier, tx: &mut Tx) {
    edit(s, id, |e| e.pick.tier = Some(tier));
    s.team.open = None;
    let key = key_of(s, id);
    tx.instant();
    tx.focus_when_shown(format!("{key}-more"), tx.by_keys());
    tx.scroll_into_view(key);
}

pub fn remove(s: &mut Body, id: u64, tx: &mut Tx) {
    s.team.open = None;
    let Some(draft) = &mut s.team.draft else { return };
    let Some((layer, _)) = draft.home(id) else { return };
    let all = draft.layer_mut(layer);
    if all.len() < 2 {
        return;
    }
    let Some(at) = all.iter().position(|e| e.id == id) else { return };
    all.remove(at);
    let next = all[at.min(all.len() - 1)].id;
    s.team.touched();
    tx.focus_when_shown(format!("{}-more", key_of(s, next)), tx.by_keys());
}

pub fn menu(s: &mut Body, id: u64, first: String, tx: &mut Tx) {
    if matches!(s.team.open, Some(Open::Menu(open, _)) if open == id) {
        s.team.open = None;
        return;
    }
    tx.read_layout(format!("{}-more", key_of(s, id)), move |s: &mut Body, place, _| s.team.open = Some(Open::Menu(id, place)));
    tx.focus_when_shown(first, tx.by_keys());
}

pub fn browse(s: &mut Body, spot: Spot, tx: &mut Tx) {
    let at = match spot {
        Spot::Swap(id) => s.team.draft.as_ref().and_then(|d| d.home(id)).map(|(_, e)| (e.pick.provider.clone(), e.pick.model.clone())),
        _ => None,
    };
    s.team.open = Some(Open::Models { spot, query: Box::new(TextEdit::new("")), at });
    tx.focus_when_shown("model-search", false);
}

pub fn query(s: &mut Body) -> Option<&mut TextEdit> {
    match &mut s.team.open {
        Some(Open::Models { query, .. }) => Some(query),
        _ => None,
    }
}

pub fn point(s: &mut Body, to: Option<(String, String)>) {
    if let Some(Open::Models { at, .. }) = &mut s.team.open {
        *at = to;
    }
}

pub fn choose(s: &mut Body, provider: &str, model: &str, tx: &mut Tx) {
    let Some(Open::Models { spot, .. }) = s.team.open.take() else { return };
    let desk = &mut s.team;
    let id = match spot {
        Spot::Swap(id) => {
            let Some(draft) = &mut desk.draft else { return };
            let Some(entry) = draft.entry(id) else { return };
            if !entry.is(provider, model) {
                entry.pick = desk.catalog.switch(Some(&entry.pick), provider, model);
                desk.touched();
            }
            id
        }
        Spot::Add(layer, tier) => {
            let pick = Pick { tier, ..desk.catalog.switch(None, provider, model) };
            let entry = desk.enter(pick);
            let id = entry.id;
            let Some(draft) = &mut desk.draft else { return };
            draft.layer_mut(layer).push(entry);
            desk.touched();
            id
        }
        Spot::Start => {
            let pick = desk.catalog.switch(None, provider, model);
            let lead = desk.enter(pick.clone());
            let worker = desk.enter(Pick { tier: Some(Tier::Middle), ..pick });
            let id = lead.id;
            let Some(draft) = &mut desk.draft else { return };
            draft.orchestrators.push(lead);
            draft.workers.push(worker);
            desk.touched();
            id
        }
    };
    let key = key_of(s, id);
    tx.instant();
    tx.focus_when_shown(key.clone(), tx.by_keys());
    tx.scroll_into_view(key);
}

pub fn span(entry: &Entry, levels: &[String]) -> Option<Span> {
    let effort = entry.pick.effort.as_ref()?;
    let place = |level: &String| levels.iter().position(|l| l == level);
    let (min, max) = (place(&effort.min)?, place(&effort.max)?);
    Some(Span { min: min.min(max), max: min.max(max) })
}

fn moved(span: Span, end: End, to: usize, last: usize) -> Span {
    match end {
        End::Min => Span { min: to.min(span.max), max: span.max },
        End::Max => Span { min: span.min, max: to.clamp(span.min, last.max(span.min)) },
    }
}

fn nearest(span: Span, at: f32) -> Option<End> {
    if span.min == span.max && at.round() as usize == span.min {
        return None;
    }
    let (min, max) = (span.min as f32, span.max as f32);
    Some(if at < min || (at <= max && at - min < max - at) { End::Min } else { End::Max })
}

fn across(x: f32, width: f32, levels: &[String]) -> f32 {
    (x / width.max(1.0) * levels.len() as f32 - 0.5).clamp(0.0, levels.len().saturating_sub(1) as f32)
}

fn set_span(s: &mut Body, id: u64, levels: &[String], next: Span) {
    edit(s, id, |e| {
        if let (Some(effort), Some(min), Some(max)) = (&mut e.pick.effort, levels.get(next.min), levels.get(next.max)) {
            effort.min.clone_from(min);
            effort.max.clone_from(max);
        }
    });
}

pub fn set_end(s: &mut Body, id: u64, levels: &[String], end: End, to: impl FnOnce(usize) -> usize) {
    let Some(now) = s.team.draft.as_mut().and_then(|d| d.entry(id)).and_then(|e| span(e, levels)) else { return };
    let from = if end == End::Min { now.min } else { now.max };
    let next = moved(now, end, to(from), levels.len().saturating_sub(1));
    if next != now {
        set_span(s, id, levels, next);
    }
}

pub fn aim(s: &mut Body, id: u64, levels: &[String], x: f32, width: f32, tx: &mut Tx) {
    let now = s.team.draft.as_mut().and_then(|d| d.entry(id)).and_then(|e| span(e, levels));
    let next = now.filter(|_| s.team.hold.is_none()).and_then(|now| {
        let at = across(x, width, levels);
        let next = moved(now, nearest(now, at)?, at.round() as usize, levels.len() - 1);
        (next != now).then_some((id, next))
    });
    if next == s.team.aim {
        tx.live_only();
        return;
    }
    tx.instant();
    s.team.aim = next;
}

pub fn drag(s: &mut Body, id: u64, levels: &[String], drag: &rune::Drag, tx: &mut Tx) {
    let last = levels.len().saturating_sub(1);
    let at = across(drag.x, drag.w, levels);
    let key = key_of(s, id);
    let handle = |end: End| format!("{key}-effort-{}", if end == End::Min { "min" } else { "max" });
    tx.instant();
    match drag.phase {
        rune::Phase::Down => {
            let Some(now) = s.team.draft.as_mut().and_then(|d| d.entry(id)).and_then(|e| span(e, levels)) else { return };
            let end = nearest(now, at);
            let next = end.map_or(now, |end| moved(now, end, at.round() as usize, last));
            s.team.aim = None;
            s.team.hold = Some(Hold { id, before: now, now: next, end });
            tx.focus(handle(end.unwrap_or(End::Max)), false);
            if next != now {
                set_span(s, id, levels, next);
            }
        }
        rune::Phase::Move => {
            let Some(hold) = s.team.hold.as_mut().filter(|h| h.id == id) else { return };
            if hold.end.is_none() {
                if (at - hold.now.min as f32).abs() <= 0.5 {
                    return;
                }
                let end = if at < hold.now.min as f32 { End::Min } else { End::Max };
                hold.end = Some(end);
                tx.focus(handle(end), false);
            }
            let Some(end) = hold.end else { return };
            let next = moved(hold.now, end, at.round() as usize, last);
            if next != hold.now {
                hold.now = next;
                set_span(s, id, levels, next);
            }
        }
        rune::Phase::Up => {
            let Some(hold) = s.team.hold.take() else { return };
            if drag.cancelled() && hold.before != hold.now {
                set_span(s, id, levels, hold.before);
            }
        }
    }
}
