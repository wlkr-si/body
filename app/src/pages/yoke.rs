use rune::text::measure;
use rune::{Cx, El, Key, KeyEvent, Tx, col, el, row, text, text_input};
use rune_kit::list_nav::{NavAction, NavPolicy};
use rune_kit::{Kit, Placement, Popover, PopoverMetrics, PopupItem, PopupList, PopupRowMetrics};

use crate::look::{self, Look};
use crate::state::Body;
use crate::team::{self, Bar, Choice, Desk, Draft, End, Entry, Layer, MOST, Open, Span, Spot, TIERS, Tier};

const SIDE: f32 = 136.0;
const NAME: f32 = 168.0;
const MORE: f32 = 28.0;
const GAP: f32 = 24.0;
const STEP: f32 = 12.0;
const PANEL: f32 = 296.0;

static FLAME: rune::Icon = rune::Icon::svg("flame", include_str!("../../assets/flame.svg"));

fn raised(k: Look) -> rune::Color {
    rune::hex(if k.dark { "#262626" } else { "#ebebeb" }).unwrap_or(k.fill)
}

fn kit(k: Look) -> Kit {
    let mut kit = look::kit(k);
    kit.popover_escape = true;
    kit.c.surface_raised = raised(k);
    kit.c.hover = k.ink.alpha(0.08);
    kit.c.text_base = k.ink;
    kit.c.text_weak = k.soft;
    kit.ty.ui_compact = look::PLAIN;
    kit.ty.small_medium = look::SMALL;
    kit.radius.md = 6.0;
    kit.elevation.md = vec![];
    kit.metrics.popover = Some(PopoverMetrics { border_width: 0.0, ..PopoverMetrics::kit(&kit) });
    kit.metrics.popup_row = Some(PopupRowMetrics { height: 32.0, radius: 4.0, selected_fill: None });
    kit
}

fn stepper(k: Look, count: u32) -> El {
    let turn = |key: &str, label: &str, sign: &str, by: i32, on: bool| {
        let button = row()
            .key(key.to_owned())
            .role("button")
            .label(label.to_owned())
            .focusable(true)
            .focus_ring(2.0, 0.0, k.live)
            .size(32.0, 32.0)
            .center()
            .radius(4.0)
            .aria_disabled(!on)
            .child(text(sign.to_owned()).font(look::STRONG).color(k.soft.alpha(if on { 1.0 } else { 0.4 })).a11y_hidden());
        if on { button.hover(k.ink.alpha(0.06)).on_press(move |s: &mut Body, _: &mut Tx| team::count(s, by)) } else { button }
    };
    row().gap(10.0).center_y().child(text("Workers at once").font(look::PLAIN).color(k.soft).a11y_hidden()).child(
        row()
            .key("parallel")
            .role("group")
            .label(format!("Workers at once, {count}"))
            .h(32.0)
            .center_y()
            .radius(4.0)
            .fill(k.fill)
            .on_key(|s: &mut Body, event: &KeyEvent, _: &mut Tx| {
                match event.key {
                    Key::Up => team::count(s, 1),
                    Key::Down => team::count(s, -1),
                    _ => return false,
                }
                true
            })
            .child(turn("parallel-fewer", "Fewer workers at once", "−", -1, count > 1))
            .child(row().key("parallel-count").w(16.0).center().child(text(count.to_string()).font(look::STRONG).color(k.ink)))
            .child(turn("parallel-more", "More workers at once", "+", 1, count < MOST)),
    )
}

fn quiet_button(k: Look, key: String, label: String, words: &str, act: impl Fn(&mut Body, &mut Tx) + 'static) -> El {
    row()
        .key(key)
        .role("button")
        .label(label)
        .focusable(true)
        .focus_ring(2.0, 0.0, k.live)
        .h(28.0)
        .px(8.0)
        .mx(-8.0)
        .center()
        .self_start()
        .radius(4.0)
        .hover(k.ink.alpha(0.06))
        .press_scale(0.97)
        .on_press(act)
        .child(text(words.to_owned()).font(look::STRONG).color(k.soft).a11y_hidden())
}

fn effort_width(desk: &Desk, draft: &Draft) -> f32 {
    let wide = |words: &str| measure(words, &[], look::SMALL, None).0;
    let joint = wide(" to ");
    draft
        .orchestrators
        .iter()
        .chain(&draft.workers)
        .filter_map(|e| desk.catalog.find(&e.pick.provider, &e.pick.model))
        .map(|m| {
            let levels = m.levels();
            let mut widths: Vec<f32> = levels.iter().map(|l| wide(l)).collect();
            widths.sort_by(|a, b| b.total_cmp(a));
            levels.len() as f32 * STEP + 5.0 + joint + widths.iter().take(2).sum::<f32>()
        })
        .fold(176.0, f32::max)
        .ceil()
        .min(240.0)
}

fn said(min: &str, max: &str) -> String {
    if min == max { min.to_owned() } else { format!("{min} to {max}") }
}

fn effort(s: &Body, k: Look, entry: &Entry, key: &str, name: &str, levels: &[String]) -> El {
    let Some(now) = team::span(entry, levels) else {
        let words = entry.pick.effort.as_ref().map_or_else(|| "No effort levels".to_owned(), |e| said(&e.min, &e.max));
        return text(words).font(look::SMALL).color(k.faint).truncate();
    };
    let id = entry.id;
    let next = s.team.aim.filter(|(aimed, _)| *aimed == id).map_or(now, |(_, next)| next);
    let count = levels.len();
    let tall = |i: usize| if count > 1 { 6.0 + 14.0 * i as f32 / (count - 1) as f32 } else { 13.0 };
    let within = |i: usize, span: Span| i >= span.min && i <= span.max;
    let width = count as f32 * STEP;
    let shared: std::rc::Rc<[String]> = levels.into();
    let (dragged, aimed) = (shared.clone(), shared.clone());
    let bars = (0..count).fold(row().h_full().w_full().items_end().pb(4.0).gap(3.0).a11y_hidden(), |r, i| {
        let color = match (within(i, now), within(i, next)) {
            (true, true) => k.ink,
            (false, false) => k.ink.alpha(if k.dark { 0.16 } else { 0.1 }),
            _ => k.ink.alpha(0.4),
        };
        r.child(el().w(9.0).h(tall(i)).radius(2.0).fill(color))
    });
    let handle = |end: End| {
        let (part, label, at, low, high) = match end {
            End::Min => ("min", "lowest effort", now.min, 0, now.max),
            End::Max => ("max", "highest effort", now.max, now.min, count - 1),
        };
        let (step, limit, set) = (shared.clone(), shared.clone(), shared.clone());
        el().key(format!("{key}-effort-{part}"))
            .role("slider")
            .label(format!("{name}, {label}"))
            .range_value(at as f64, low as f64, high as f64)
            .range_step(1.0)
            .a11y_value(levels[at].clone())
            .focusable(true)
            .focus_ring(2.0, 2.0, k.live)
            .absolute(at as f32 * STEP, 24.0 - tall(at))
            .size(9.0, tall(at))
            .radius(2.0)
            .on_step(move |s: &mut Body, by: i32, tx: &mut Tx| {
                tx.instant();
                team::set_end(s, id, &step, end, |at| at.saturating_add_signed(by as isize));
            })
            .on_step_limit(move |s: &mut Body, top: bool, tx: &mut Tx| {
                tx.instant();
                team::set_end(s, id, &limit, end, |_| if top { usize::MAX } else { 0 });
            })
            .on_set_value(move |s: &mut Body, to: f64, tx: &mut Tx| {
                tx.instant();
                team::set_end(s, id, &set, end, |_| to.max(0.0).round() as usize);
            })
    };
    row()
        .key(format!("{key}-effort"))
        .role("group")
        .label(format!("{name} effort, {}", said(&levels[now.min], &levels[now.max])))
        .gap(5.0)
        .center_y()
        .h(28.0)
        .mt(-4.0)
        .child(
            el().key(format!("{key}-effort-track")).w(width).h(28.0).child(bars).child(handle(End::Min)).child(handle(End::Max)).child(
                el().key(format!("{key}-effort-reach"))
                    .absolute(0.0, 0.0)
                    .size(width, 28.0)
                    .a11y_hidden()
                    .cursor(rune::Cursor::Pointer)
                    .on_drag(move |s: &mut Body, d: &mut rune::Drag, tx: &mut Tx| team::drag(s, id, &dragged, d, tx))
                    .on_pointer_move_local(move |s: &mut Body, p, tx: &mut Tx| team::aim(s, id, &aimed, p.x, p.w, tx))
                    .on_hover_change(move |s: &mut Body, on, tx: &mut Tx| {
                        if on || s.team.aim.take().is_none() {
                            tx.live_only();
                        }
                    }),
            ),
        )
        .child(text(said(&levels[next.min], &levels[next.max])).font(look::SMALL).color(k.soft).a11y_hidden())
}

fn member(s: &Body, k: Look, draft: &Draft, entry: &Entry, layer: Layer, tight: bool, wide: f32) -> El {
    let desk = &s.team;
    let id = entry.id;
    let key = draft.key(id);
    let model = desk.catalog.find(&entry.pick.provider, &entry.pick.model);
    let name = team::title(model.map_or(&entry.pick.model, |m| &m.label));
    let source = desk.catalog.source(&entry.pick.provider, &entry.pick.model);
    let fast = model.and_then(|m| m.speed()).and_then(|speed| entry.pick.options.get(&speed.id)).map(team::pace).filter(|pace| pace != "Standard");
    let under = match (model, fast) {
        (None, _) => "Unavailable".to_owned(),
        (Some(_), Some(fast)) => format!("{source} · {fast}"),
        (Some(_), None) => source,
    };
    let levels = model.map(|m| m.levels()).unwrap_or_default();
    let swap = col()
        .key(key.clone())
        .role("button")
        .label(format!("Replace {name}, {under}"))
        .focusable(true)
        .focus_ring(2.0, 0.0, k.live)
        .px(8.0)
        .py(4.0)
        .mx(-8.0)
        .my(-4.0)
        .max_w(NAME + 16.0)
        .self_start()
        .radius(4.0)
        .hover(k.ink.alpha(0.06))
        .press_scale(0.98)
        .on_press(move |s: &mut Body, tx: &mut Tx| team::browse(s, Spot::Swap(id), tx))
        .child(text(name.clone()).font(look::STRONG).color(k.ink).wrap_anywhere().w_full().a11y_hidden())
        .child(text(under).font(look::PLAIN).color(if model.is_some() { k.soft } else { k.ink }).wrap_anywhere().w_full().a11y_hidden());
    let words = text_input(&entry.note, look::PLAIN)
        .key(format!("{key}-note"))
        .label(format!("What {name} is good for"))
        .w_full()
        .wrap_anywhere()
        .color(k.ink)
        .indent_with_tab(false)
        .placeholder("Good for anything", k.faint)
        .on_edit_opt(move |s: &mut Body| team::note(s, id))
        .on_input_change(move |s: &mut Body, tx: &mut Tx| {
            tx.instant();
            team::noted(s, id);
        })
        .on_submit(|_: &mut Body, tx: &mut Tx| tx.blur());
    let note = row()
        .px(8.0)
        .py(4.0)
        .mx(-8.0)
        .my(-4.0)
        .radius(4.0)
        .fill(if entry.note.focused { k.fill } else { k.fill.alpha(0.0) })
        .hover(k.ink.alpha(if entry.note.focused { 0.0 } else { 0.03 }))
        .focus_visible_within_ring(2.0, 0.0, k.live)
        .child(words);
    let open = matches!(desk.open, Some(Open::Menu(on, _)) if on == id);
    let first = first_in_menu(desk, entry, layer, &key);
    let more = row()
        .key(format!("{key}-more"))
        .role("button")
        .label(format!("{name} options"))
        .has_popup(rune::HasPopup::Dialog)
        .expanded(open)
        .focusable(true)
        .focus_ring(2.0, 0.0, k.live)
        .size(MORE, 28.0)
        .center()
        .radius(4.0)
        .fill(k.ink.alpha(if open { 0.06 } else { 0.0 }))
        .hover(k.ink.alpha(0.06))
        .press_scale(0.97)
        .on_press(move |s: &mut Body, tx: &mut Tx| team::menu(s, id, first.clone(), tx))
        .child(text("···").font(rune::tok::TextStyle { size: 16.0, tracking: 1.0, ..look::STRONG }).color(k.faint).a11y_hidden());
    let covered = desk.burn.as_ref().filter(|b| b.provider == entry.pick.provider && b.models.contains(&entry.pick.model));
    let primary = covered.is_some_and(|b| b.model == entry.pick.model);
    let label = if primary {
        format!("Stop Burn for {name}")
    } else if covered.is_some() {
        format!("Prioritize {name} for Burn")
    } else {
        format!("Burn with {name}")
    };
    let (provider, model) = (entry.pick.provider.clone(), entry.pick.model.clone());
    let mut burn = row()
        .key(format!("{key}-burn"))
        .role("button")
        .label(label)
        .focusable(true)
        .focus_ring(2.0, 0.0, k.live)
        .size(MORE, 28.0)
        .center()
        .radius(4.0)
        .fill(k.ink.alpha(if primary { 0.06 } else { 0.0 }))
        .hover(k.ink.alpha(0.06))
        .press_scale(0.97)
        .on_press(move |s: &mut Body, _: &mut Tx| team::toggle_burn(s, &provider, &model))
        .child(rune::icon(&FLAME, 16.0).color(k.faint).a11y_hidden());
    if covered.is_none() {
        burn = burn.group_opacity(0.0, 1.0);
    }
    let actions = row().gap(2.0).center_y().mt(-4.0).mr(-6.0).child(burn).child(more);
    let effort = effort(s, k, entry, &key, &name, &levels);
    let line = row().w_full().items_start().gap(GAP);
    let whole = |r: El| r.key(format!("{key}-row")).role("listitem").label(name.clone()).hover_group();
    if tight {
        return whole(col().w_full().gap(8.0))
            .child(line.child(col().grow(1.0).min_w(0.0).child(swap)).child(col().w(wide).child(effort)).child(actions))
            .child(col().w_full().child(note));
    }
    whole(line).child(col().w(NAME).child(swap)).child(col().w(wide).child(effort)).child(col().grow(1.0).min_w(0.0).child(note)).child(actions)
}

fn first_in_menu(desk: &Desk, entry: &Entry, layer: Layer, key: &str) -> String {
    if layer == Layer::Workers {
        let tier = TIERS.iter().find(|(tier, _, _)| *tier == entry.tier()).map_or("middle", |(_, id, _)| id);
        return format!("{key}-tier-{tier}");
    }
    if let Some(speed) = desk.catalog.find(&entry.pick.provider, &entry.pick.model).and_then(|m| m.speed()) {
        let now = entry.pick.options.get(&speed.id).or(speed.default.as_ref()).unwrap_or(&speed.values[0]);
        return format!("{key}-speed-{}", team::word(now));
    }
    format!("{key}-up")
}

fn section(s: &Body, k: Look, draft: &Draft, layer: Layer, tier: Option<Tier>, width: f32, wide: f32) -> El {
    let (name, title) = match tier {
        None => ("orchestrators", "Orchestrators".to_owned()),
        Some(tier) => TIERS.iter().find(|(t, _, _)| *t == tier).map_or(("", String::new()), |(_, id, label)| (*id, format!("{label} workers"))),
    };
    let side = width >= 1000.0;
    let tight = width < 760.0;
    let heading = text(title.clone()).font(look::STRONG).color(k.ink).role("heading");
    let add = quiet_button(k, format!("add-{name}"), format!("Add to {title}"), "+ Add", move |s, tx| team::browse(s, Spot::Add(layer, tier), tx));
    let mut rows = col().key(format!("list-{name}")).role("list").label(title).grow(1.0).min_w(0.0).gap(if tight { 24.0 } else { 18.0 });
    let mut none = true;
    for entry in draft.layer(layer).iter().filter(|e| tier.is_none_or(|t| e.tier() == t)) {
        rows = rows.child(member(s, k, draft, entry, layer, tight, wide));
        none = false;
    }
    if none {
        rows = rows.child(text("No models").font(look::PLAIN).color(k.faint));
    }
    if side {
        return row().w_full().items_start().gap(GAP).child(col().w(SIDE).child(heading).child(add)).child(rows);
    }
    col().w_full().gap(12.0).child(row().w_full().center_y().justify_between().child(heading).child(add)).child(rows.grow(0.0).w_full())
}

fn stop_burn(k: Look) -> El {
    row()
        .key("burn-stop")
        .role("button")
        .label("Stop Burn")
        .focusable(true)
        .focus_ring(2.0, 0.0, k.live)
        .h(28.0)
        .px(8.0)
        .center()
        .radius(4.0)
        .hover(k.ink.alpha(0.06))
        .press_scale(0.97)
        .on_press(|s: &mut Body, _: &mut Tx| team::stop_burn(s))
        .child(text("Stop Burn").font(look::STRONG).color(k.soft).a11y_hidden())
}

fn start(k: Look) -> El {
    col()
        .gap(20.0)
        .child(look::quiet(k, "No team yet", "Choose a model to start with. It leads and does the work until you add others."))
        .child(look::button(k, "start-team", "Choose a model", true, |s, tx| team::browse(s, Spot::Start, tx)).self_start())
}

pub fn view(s: &Body, k: Look, cx: &mut Cx<Body>) -> El {
    let width = cx.window_width();
    let page = col().key("yoke").w_full().pt(8.0).pb(96.0).instant_changes().on_mount(|s: &mut Body, _: &mut Tx| team::open(s));
    let Some(draft) = &s.team.draft else {
        if s.team.trouble.is_empty() {
            return page;
        }
        return page.child(
            col()
                .gap(20.0)
                .child(look::quiet(k, "Couldn’t load the team", &s.team.trouble))
                .child(look::button(k, "again", "Try again", false, |s, _| team::open(s)).self_start()),
        );
    };
    if draft.orchestrators.is_empty() && draft.workers.is_empty() {
        return page.child(start(k));
    }
    let wide = effort_width(&s.team, draft);
    let sections =
        TIERS.iter().fold(col().w_full().gap(34.0).child(section(s, k, draft, Layer::Orchestrators, None, width, wide)), |c, (tier, _, _)| {
            c.child(section(s, k, draft, Layer::Workers, Some(*tier), width, wide))
        });
    let head = row()
        .w_full()
        .center_y()
        .justify_between()
        .child(text("Yoke").font(look::TITLE).color(k.ink).role("heading"))
        .child(stepper(k, draft.parallel));
    let mut top = col().w_full().gap(10.0).mb(22.0).child(head);
    if let Some(burn) = &s.team.burn {
        top = top.child(
            row()
                .w_full()
                .gap(12.0)
                .center_y()
                .child(text(burn.summary.clone()).font(look::PLAIN).color(k.soft).wrap().grow(1.0).min_w(0.0))
                .child(stop_burn(k)),
        );
    }
    if !s.team.burn_trouble.is_empty() {
        top = top.child(text(s.team.burn_trouble.clone()).font(look::PLAIN).color(k.alarm).wrap().w_full().role("alert"));
    }
    page.child(top).child(sections)
}

fn act(k: Look, key: String, label: &str, on: bool, act: impl Fn(&mut Body, &mut Tx) + 'static) -> El {
    let button = row()
        .key(key)
        .role("button")
        .label(label.to_owned())
        .focusable(true)
        .focus_ring(2.0, 0.0, k.live)
        .w_full()
        .h(32.0)
        .px(8.0)
        .center_y()
        .radius(4.0)
        .aria_disabled(!on)
        .child(text(label.to_owned()).font(look::PLAIN).color(k.ink.alpha(if on { 1.0 } else { 0.4 })).a11y_hidden());
    if on { button.hover(k.ink.alpha(0.08)).on_press(act) } else { button }
}

fn menu(s: &Body, k: Look, draft: &Draft, id: u64, place: Option<[f32; 4]>, layer: &mut Vec<El>) {
    let Some((group, entry)) = draft.home(id) else { return };
    let key = draft.key(id);
    let model = s.team.catalog.find(&entry.pick.provider, &entry.pick.model);
    let name = team::title(model.map_or(&entry.pick.model, |m| &m.label));
    let setting = |title: &str, control: El| {
        col().gap(6.0).items_start().px(8.0).pb(12.0).child(text(title.to_owned()).font(look::SMALL).color(k.soft).a11y_hidden()).child(control)
    };
    let mut body = col().w_full();
    if group == Layer::Workers {
        let options = TIERS.map(|(_, id, label)| (id, label));
        let now = TIERS.iter().position(|(tier, _, _)| *tier == entry.tier());
        body = body.child(setting(
            "Tier",
            look::segmented(k, &format!("{key}-tier"), "Tier", &options, now, move |s, i, tx| team::retier(s, id, TIERS[i].0, tx)),
        ));
    }
    if let Some(speed) = model.and_then(|m| m.speed()) {
        let words: Vec<(String, String)> = speed.values.iter().map(|v| (team::word(v), team::pace(v))).collect();
        let options: Vec<(&str, &str)> = words.iter().map(|(id, label)| (id.as_str(), label.as_str())).collect();
        let current = entry.pick.options.get(&speed.id).or(speed.default.as_ref());
        let now = speed.values.iter().position(|v| Some(v) == current);
        let (knob, values) = (speed.id.clone(), speed.values.clone());
        body = body.child(setting(
            "Speed",
            look::segmented(k, &format!("{key}-speed"), "Speed", &options, now, move |s, i, _| {
                team::edit(s, id, |e| {
                    e.pick.options.insert(knob.clone(), values[i].clone());
                });
            }),
        ));
    }
    let plain = group == Layer::Orchestrators && model.and_then(|m| m.speed()).is_none();
    let peers: Vec<u64> = draft.layer(group).iter().filter(|e| group == Layer::Orchestrators || e.tier() == entry.tier()).map(|e| e.id).collect();
    let alone = draft.layer(group).len() < 2;
    body = body
        .child(act(k, format!("{key}-up"), "Move up", peers.first() != Some(&id), move |s, _| team::shift(s, id, -1)))
        .child(act(k, format!("{key}-down"), "Move down", peers.last() != Some(&id), move |s, _| team::shift(s, id, 1)))
        .child(act(k, format!("{key}-remove"), "Remove", !alone, move |s, tx| team::remove(s, id, tx)));
    let panel = Popover::new("options")
        .label(format!("{name} options"))
        .open(true)
        .placement(Placement::BottomEnd)
        .width(if plain { 180.0 } else { PANEL })
        .padding(4.0)
        .child(body.pt(if plain { 0.0 } else { 8.0 }))
        .on_close_tx(|s: &mut Body, _: &mut Tx| s.team.open = None)
        .focus_return_key(format!("{key}-more"));
    match place {
        Some(rect) => panel.anchor_rect(rect),
        None => panel.anchor_key(format!("{key}-more")),
    }
    .build_overlay(&kit(k), layer);
}

fn slug(choice: &Choice) -> String {
    format!("{}-{}", choice.provider, choice.model).replace(['/', ' '], "-")
}

fn models(s: &Body, k: Look, draft: &Draft, layer: &mut Vec<El>) {
    let Some(Open::Models { spot, query, at }) = &s.team.open else { return };
    let (anchor, label) = match spot {
        Spot::Start => ("start-team".to_owned(), "Choose a model".to_owned()),
        Spot::Add(_, None) => ("add-orchestrators".to_owned(), "Add to Orchestrators".to_owned()),
        Spot::Add(_, Some(tier)) => {
            let (_, id, name) = TIERS.iter().find(|(t, _, _)| t == tier).unwrap_or(&TIERS[1]);
            (format!("add-{id}"), format!("Add to {name} workers"))
        }
        Spot::Swap(id) => (draft.key(*id), "Replace this model".to_owned()),
    };
    let current = match spot {
        Spot::Swap(id) => draft.home(*id).map(|(_, e)| (e.pick.provider.clone(), e.pick.model.clone())),
        _ => None,
    };
    let groups = s.team.choices();
    let mut items = vec![];
    let mut flat: Vec<Option<(String, String)>> = vec![];
    for (source, list) in &groups {
        items.push(PopupItem::section_header(source.to_lowercase().replace(' ', "-"), source.clone()).height(32.0));
        flat.push(None);
        for choice in list {
            let own = (choice.provider.clone(), choice.model.clone());
            let mut item = PopupItem::new(slug(choice), choice.name.clone());
            if current.as_ref() == Some(&own) {
                item = item.trailing(text("Current").font(look::SMALL).color(k.soft));
            }
            items.push(item);
            flat.push(Some(own));
        }
    }
    let active = flat.iter().position(|c| c.is_some() && c == at).or_else(|| flat.iter().position(Option::is_some));
    let picks: Vec<(String, String)> = flat.iter().flatten().cloned().collect();
    let chosen = active.and_then(|i| flat[i].clone());
    let ids: Vec<(String, (String, String))> =
        groups.iter().flat_map(|(_, list)| list).map(|c| (slug(c), (c.provider.clone(), c.model.clone()))).collect();
    let (empty, back) = (query.text.is_empty(), anchor.clone());
    let search = text_input(query, look::PLAIN)
        .key("model-search")
        .label("Search models")
        .w_full()
        .single_line()
        .color(k.ink)
        .spellcheck(false)
        .placeholder("Search", k.soft)
        .on_edit_opt(team::query)
        .on_input_change(|s: &mut Body, _| team::point(s, None))
        .on_input_key(move |s: &mut Body, event: &KeyEvent, tx: &mut Tx| {
            match NavPolicy::search_list(empty).decode(event, 8) {
                Some(NavAction::Move { step, .. }) => {
                    let now = chosen.as_ref().and_then(|c| picks.iter().position(|p| p == c));
                    if let Some(next) = step.target(now, picks.len(), true) {
                        tx.instant();
                        team::point(s, picks.get(next).cloned());
                    }
                }
                Some(NavAction::Activate) => {
                    if let Some((provider, model)) = &chosen {
                        team::choose(s, provider, model, tx);
                    }
                }
                Some(NavAction::Escape) => {
                    s.team.open = None;
                    tx.return_focus(back.clone(), true);
                }
                _ => return false,
            }
            true
        });
    PopupList::new("models", anchor)
        .label(label)
        .placement(Placement::BottomStart)
        .width(288.0)
        .max_height(320.0)
        .padding(4.0)
        .header(row().h(40.0).w_full().px(12.0).center_y().child(search))
        .header_divider(false)
        .items(items)
        .active(active)
        .empty_message("No models match")
        .on_choose(move |s: &mut Body, id: &str, tx: &mut Tx| {
            if let Some((_, (provider, model))) = ids.iter().find(|(own, _)| own == id) {
                team::choose(s, provider, model, tx);
            }
        })
        .on_close(|s: &mut Body| s.team.open = None)
        .build(&kit(k), layer);
}

fn bar(s: &Body, k: Look) -> Option<El> {
    let (words, acts) = match s.team.bar() {
        Bar::Clean => return None,
        Bar::Saved => ("Saved".to_owned(), None),
        Bar::Dirty => ("Unsaved changes".to_owned(), Some(("discard", "Discard", "save", "Save", true))),
        Bar::Saving => ("Unsaved changes".to_owned(), Some(("discard", "Discard", "save", "Save", false))),
        Bar::Failed(why) => (why, Some(("discard", "Discard", "save", "Try again", true))),
        Bar::Conflict => ("The team changed elsewhere".to_owned(), Some(("use-theirs", "Use theirs", "keep-mine", "Keep mine", true))),
    };
    let button = |key: &str, label: &str, strong: bool, on: bool, act: fn(&mut Body)| {
        let button = row()
            .key(key.to_owned())
            .role("button")
            .label(label.to_owned())
            .focusable(true)
            .focus_ring(2.0, 0.0, k.live)
            .h(32.0)
            .px(10.0)
            .center()
            .radius(4.0)
            .aria_disabled(!on)
            .fill(k.page.alpha(if strong { 1.0 } else { 0.0 }))
            .layer_opacity(if on { 1.0 } else { 0.5 })
            .child(text(label.to_owned()).font(look::STRONG).color(if strong { k.ink } else { k.page }).a11y_hidden());
        if on {
            button
                .hover(if strong { k.ink.alpha(0.08) } else { k.page.alpha(0.14) })
                .press_scale(0.97)
                .on_press(move |s: &mut Body, _: &mut Tx| act(s))
        } else {
            button
        }
    };
    let line = row()
        .key("save-bar")
        .role("status")
        .label(words.clone())
        .min_h(44.0)
        .min_w(292.0)
        .max_w(640.0)
        .pl(16.0)
        .pr(6.0)
        .py(6.0)
        .gap(14.0)
        .center_y()
        .justify_between()
        .radius(6.0)
        .fill(k.ink)
        .child(text(words).font(look::STRONG).color(k.page).wrap().shrink().min_w(0.0).a11y_hidden());
    Some(match acts {
        None => line.justify_center().px(16.0),
        Some((no, no_label, yes, yes_label, on)) => {
            let theirs = yes == "keep-mine";
            line.child(row().gap(2.0).child(button(no, no_label, false, on, team::discard)).child(button(
                yes,
                yes_label,
                true,
                on,
                if theirs { team::keep_mine } else { team::save },
            )))
        }
    })
}

pub fn over(s: &Body, k: Look) -> Vec<El> {
    let mut layer = vec![];
    let Some(draft) = &s.team.draft else { return layer };
    if let Some(bar) = bar(s, k) {
        layer.push(row().key("saves").absolute_frac(0.0, 1.0).w_full().h(0.0).justify_center().items_end().child(row().mb(20.0).child(bar)));
    }
    match &s.team.open {
        Some(Open::Menu(id, place)) => menu(s, k, draft, *id, *place, &mut layer),
        Some(Open::Models { .. }) => models(s, k, draft, &mut layer),
        None => {}
    }
    layer
}
