use rune::{Cx, El, FileDialogOptions, ScrollSpec, Tx, col, el, row, text, text_input};
use rune_kit::Markdown;

use crate::look::{self, Look};
use crate::rules::{self, Asking, Item, Keeper, Sheet};
use crate::state::Body;

const GROUPS: [(&str, &str); 5] =
    [("me", "You"), ("rule", "Rules"), ("memory", "Memories"), ("skill", "Skills"), ("part", "Added when a chat starts")];
const THREE: [(&str, &str); 3] = [("always", "Always"), ("needed", "When needed"), ("off", "Off")];
const TWO: [(&str, &str); 2] = [("always", "Always"), ("off", "Off")];
const SWITCH: f32 = 256.0;
const NARROW: f32 = 640.0;

fn count(n: u64) -> String {
    let digits = n.to_string();
    digits.char_indices().fold(String::new(), |mut out, (i, c)| {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
        out
    })
}

fn plain(line: &str) -> String {
    line.replace("**", "").replace('`', "").split_whitespace().collect::<Vec<_>>().join(" ")
}

fn entry(k: Look, item: &Item, thin: bool) -> El {
    let id = item.id.clone();
    let about = plain(&item.about);
    let only = item.projects.join(", ");
    let mut said = vec![item.title.clone()];
    if !about.is_empty() {
        said.push(about.clone());
    }
    let mut title = row().w_full().gap(8.0).items_baseline().child(text(item.title.clone()).font(look::STRONG).color(k.ink).truncate());
    if !only.is_empty() {
        said.push(format!("Only in {only}"));
        title = title.child(text(only).font(look::SMALL).color(k.faint).truncate());
    }
    let line = if about.is_empty() { None } else { Some(text(about).font(look::PLAIN).color(k.soft).truncate()) };
    let what = col()
        .key(item.id.clone())
        .role("button")
        .label(said.join(". "))
        .focusable(true)
        .focus_ring(2.0, 0.0, k.live)
        .grow(1.0)
        .min_w(0.0)
        .ml(-8.0)
        .px(8.0)
        .py(6.0)
        .min_h(52.0)
        .justify_center()
        .radius(4.0)
        .hover(k.ink.alpha(0.03))
        .on_press(move |s: &mut Body, tx: &mut Tx| rules::show(s, &id, tx))
        .child(title)
        .children(line);
    let options: &'static [(&str, &str)] = if item.kind == "part" { &TWO } else { &THREE };
    let id = item.id.clone();
    let pick = look::segmented(
        k,
        &format!("load-{}", item.id),
        &format!("When {} loads", item.title),
        options,
        options.iter().position(|(load, _)| *load == item.load),
        move |s, i, _| rules::choose(s, &id, options[i].0),
    );
    let size = if item.tokens == 0 { String::new() } else { count(item.tokens) };
    if thin {
        return col().w_full().py(6.0).child(what.w_full().grow(0.0)).child(
            row()
                .w_full()
                .justify_between()
                .center_y()
                .child(pick)
                .child(text(size).font(look::SMALL).color(k.faint).label(format!("{} tokens", item.tokens))),
        );
    }
    row()
        .w_full()
        .py(3.0)
        .gap(20.0)
        .center_y()
        .child(what)
        .child(row().w(48.0).justify_end().child(text(size).font(look::SMALL).color(k.faint).label(format!("{} tokens", item.tokens))))
        .child(row().w(SWITCH).justify_end().child(pick))
}

fn fault(keeper: &Keeper) -> Option<String> {
    let known = match (keeper.state.as_str(), keeper.hook.as_str()) {
        ("current", "waiting") => "Needs your approval once.",
        ("current", _) => return None,
        ("behind", _) => "Not up to date.",
        ("edited", _) => "Someone changed the part Body writes.",
        ("broken", _) => "Half of the part Body writes is missing.",
        ("absent", _) => "Not on this machine.",
        _ => "Not kept current.",
    };
    let why = if keeper.why.is_empty() { known } else { &keeper.why };
    Some(if why.starts_with(&keeper.name) { why.to_owned() } else { format!("{}: {why}", keeper.name) })
}

fn kept(k: Look, all: &[Keeper]) -> El {
    let on: Vec<&Keeper> = all.iter().filter(|a| a.on).collect();
    if on.is_empty() {
        return text("No agent is turned on, so nothing here reaches them yet.").font(look::SMALL).color(k.soft).wrap().w_full();
    }
    let mut out = col().key("agents").w_full().gap(8.0);
    let current: Vec<&&Keeper> = on.iter().filter(|a| a.state == "current").collect();
    if !current.is_empty() {
        let names = row().flex_wrap().gap(18.0).child(text("Kept current for").font(look::SMALL).color(k.soft));
        out = out.child(current.iter().fold(names, |r, a| {
            r.child(row().gap(7.0).center_y().child(look::dot(k.live)).child(text(a.name.clone()).font(look::SMALL).color(k.soft)))
        }));
    }
    let line = |a: &Keeper, said: String| {
        let words = text(said).font(look::SMALL).color(k.ink).wrap().shrink();
        if a.state == "current" {
            return row().child(words);
        }
        row().gap(8.0).child(el().size(8.0, 8.0).mt(5.0).radius(4.0).border(1.5, k.faint)).child(words)
    };
    let (mendable, waiting): (Vec<&&Keeper>, Vec<&&Keeper>) = on.iter().partition(|a| ["behind", "edited", "broken"].contains(&a.state.as_str()));
    let waiting = waiting.into_iter().filter_map(|a| Some((a, fault(a)?))).fold(col().w_full().gap(6.0), |c, (a, said)| c.child(line(a, said)));
    if !mendable.is_empty() {
        let lines =
            mendable.into_iter().filter_map(|a| Some((a, fault(a)?))).fold(col().shrink().min_w(0.0).gap(6.0), |c, (a, said)| c.child(line(a, said)));
        out = out
            .child(row().w_full().gap(16.0).center_y().child(lines).child(look::button(k, "mend", "Bring up to date", false, |s, _| rules::mend(s))));
    }
    out.child(waiting)
}

fn loads(s: &Body, k: Look, thin: bool) -> El {
    let mut out = col().key("loads").w_full();
    if !s.rules.trouble.is_empty() {
        out = out.child(text(s.rules.trouble.clone()).font(look::PLAIN).color(k.ink).wrap().w_full().role("alert"));
    }
    if let Some(all) = &s.rules.keepers {
        out = out.child(kept(k, all));
    }
    let Some(shelf) = &s.rules.shelf else { return out };
    if shelf.items.is_empty() {
        return out.child(text("Nothing loads yet.").font(look::PLAIN).color(k.soft).mt(26.0));
    }
    GROUPS.iter().fold(out, |out, (kind, name)| {
        let mut items = shelf.items.iter().filter(|i| i.kind == *kind).peekable();
        if items.peek().is_none() {
            return out;
        }
        let head = col().w_full().child(text(*name).font(look::STRONG).color(k.faint).role("heading").mt(26.0).mb(4.0));
        out.child(items.fold(head, |c, item| c.child(entry(k, item, thin))))
    })
}

fn sees(s: &Body, k: Look) -> El {
    let Some(c) = &s.context else { return el() };
    let title = if s.folder.is_empty() || c.project.is_empty() { "Any project".to_owned() } else { c.project.clone() };
    col()
        .key("sees")
        .w_full()
        .gap(24.0)
        .child(text(title).font(look::TITLE).color(k.ink).truncate().role("heading"))
        .child(Markdown::new(c.text.clone()).selectable(true).build(&look::kit(k)).key("brief").w_full())
}

fn total(k: Look, line: String) -> El {
    text(line).font(look::PLAIN).color(k.soft).mr(12.0)
}

fn head(s: &Body, k: Look, thin: bool) -> El {
    let tab = |key: &str, name: &str, sees: bool| {
        look::choice(k, key, name, s.rules.sees == sees, move |s, tx| {
            tx.instant();
            s.copied = false;
            s.rules.sees = sees;
            if sees {
                s.brief();
            }
        })
    };
    let views = row().gap(20.0).ml(-2.0).role("tablist").label("View").child(tab("view-loads", "What loads", false)).child(tab(
        "view-sees",
        "What an agent sees",
        true,
    ));
    let mut acts = row().gap(8.0).center_y();
    if !s.rules.sees {
        if let Some(shelf) = &s.rules.shelf {
            acts = acts.child(total(k, format!("About {} tokens in every chat", count(shelf.tokens))));
        }
        acts = acts.child(look::button(k, "new-rule", "New rule", true, rules::compose));
    } else if let Some(c) = &s.context {
        let words = c.text.clone();
        acts = acts
            .child(total(k, format!("About {} tokens", count(c.tokens))))
            .child(look::button(k, "folder", "Choose a project", false, |_, tx| {
                tx.open_folder(FileDialogOptions::default(), |s: &mut Body, answer, _| {
                    if let Ok(Some(path)) = answer {
                        s.folder = path.display().to_string();
                        s.brief();
                    }
                });
            }))
            .child(copy(s, k, words));
    }
    if thin {
        return col().w_full().gap(12.0).child(views).child(acts.w_full().justify_between());
    }
    row().w_full().h(32.0).gap(24.0).center_y().justify_between().child(views).child(acts)
}

fn copy(s: &Body, k: Look, words: String) -> El {
    look::button(k, "copy", if s.copied { "Copied" } else { "Copy" }, false, move |s, tx| {
        tx.copy(words.clone());
        s.copied = true;
    })
    .w(76.0)
}

fn reader(s: &Body, sheet: &Sheet, k: Look) -> El {
    let item = &sheet.item;
    let mut facts = vec![item.from.clone()];
    if item.changed > 0 && item.kind != "part" {
        facts.push(look::ago(item.changed));
    }
    facts.retain(|f| !f.is_empty());
    let mut acts = row().gap(8.0);
    if !item.path.is_empty() && item.kind != "part" {
        let path = item.path.clone();
        acts = acts.child(look::button(k, "open", "Open file", false, move |s, tx| {
            if tx.open_path(&path).is_err() {
                s.say("That file could not be opened.");
            }
        }));
    }
    let acts = acts.child(copy(s, k, sheet.text.text.clone())).child(look::button(k, "close", "Close", false, rules::leave));
    let mut out = col()
        .key("reader")
        .w_full()
        .gap(16.0)
        .pt(12.0)
        .pb(48.0)
        .on_escape(rules::leave)
        .child(
            col()
                .w_full()
                .gap(6.0)
                .child(text(item.title.clone()).font(look::TITLE).color(k.ink).wrap().w_full().role("heading").selectable(true))
                .child(text(facts.join(" · ")).font(look::SMALL).color(k.faint)),
        )
        .child(acts);
    if !sheet.trouble.is_empty() {
        out = out.child(text(sheet.trouble.clone()).font(look::PLAIN).color(k.ink).wrap().w_full().role("alert"));
    }
    out.child(Markdown::new(sheet.text.text.clone()).selectable(true).build(&look::kit(k)).key("words").w_full())
}

fn foot(s: &Body, sheet: &Sheet, k: Look) -> El {
    let line = row().key("foot").w_full().min_h(36.0).gap(8.0).center_y();
    let say = |words: &str| text(words.to_owned()).font(look::SMALL).color(k.ink).wrap().max_lines(2).grow(1.0).min_w(0.0).ml(8.0).role("alert");
    let stay = || look::button(k, "stay", "Keep editing", true, rules::stay);
    match sheet.asking {
        Asking::Leave => {
            line.child(stay()).child(look::button(k, "discard", "Discard", false, rules::discard)).child(say("Your changes are not saved."))
        }
        Asking::Drop => {
            line.child(stay()).child(look::button(k, "discard", "Move to trash", false, rules::discard)).child(say("Your changes are not saved."))
        }
        Asking::Clash => line
            .child(look::button(k, "mine", "Keep mine", true, rules::mine))
            .child(look::button(k, "theirs", "Use theirs", false, rules::theirs))
            .child(say("This changed since you opened it.")),
        Asking::Nothing if s.away => {
            let why = if s.trouble.is_empty() { "Body is not running. Your words are still here." } else { &s.trouble };
            line.child(look::button(k, "start", if s.starting { "Starting…" } else { "Start Body" }, true, |s, _| {
                if !s.starting {
                    s.start();
                }
            }))
            .child(look::button(k, "cancel", "Cancel", false, rules::leave))
            .child(say(why))
        }
        Asking::Nothing => {
            let line = line
                .child(look::button(k, "save", "Save", true, rules::save))
                .child(look::button(k, "cancel", "Cancel", false, rules::leave))
                .child(say(&sheet.trouble));
            if sheet.titled() && !sheet.fresh() { line.child(look::button(k, "trash", "Move to trash", false, rules::drop)) } else { line }
        }
    }
}

fn editor(s: &Body, sheet: &Sheet, k: Look, tall: f32) -> El {
    let head = if sheet.titled() {
        let title = text_input(&sheet.title, look::LEAD)
            .key("rule-title")
            .label("Title")
            .w_full()
            .single_line()
            .color(k.ink)
            .read_only(sheet.locked())
            .placeholder("A short title", k.faint)
            .on_edit_opt(|s: &mut Body| s.rules.sheet.as_mut().map(|d| &mut d.title));
        look::field(k, title)
    } else {
        row().h(40.0).center_y().child(text(sheet.item.title.clone()).font(look::TITLE).color(k.ink).role("heading"))
    };
    let hint = if sheet.titled() { "What agents should do, and when" } else { "Your name, what you do and how to work with you" };
    let inner = (tall - 196.0).max(160.0);
    let words = text_input(&sheet.text, look::LEAD)
        .key("rule-text")
        .label(if sheet.titled() { "Rule".to_owned() } else { sheet.item.title.clone() })
        .w_full()
        .min_h(inner - 24.0)
        .color(k.ink)
        .wrap_anywhere()
        .read_only(sheet.locked())
        .return_inserts_newline(true)
        .placeholder(if sheet.ready { hint } else { "" }, k.faint)
        .on_edit_opt(|s: &mut Body| s.rules.sheet.as_mut().map(|d| &mut d.text));
    let page =
        col().key("rule-page").w_full().h(inner).scroll(ScrollSpec::default()).scroll_edge_fade(12.0).child(col().w_full().py(12.0).child(words));
    col()
        .key("editor")
        .w_full()
        .max_w(720.0)
        .gap(12.0)
        .pt(12.0)
        .on_escape(rules::leave)
        .child(head)
        .child(row().w_full().px(12.0).radius(4.0).fill(k.fill).child(page))
        .child(foot(s, sheet, k))
}

pub fn view(s: &Body, k: Look, cx: &mut Cx<Body>) -> El {
    if let Some(sheet) = &s.rules.sheet {
        return if sheet.item.editable { editor(s, sheet, k, cx.window_height()) } else { reader(s, sheet, k) };
    }
    let thin = cx.window_width() < NARROW;
    let page = if s.rules.sees { sees(s, k) } else { loads(s, k, thin) };
    col().key("context").w_full().gap(16.0).pt(12.0).pb(48.0).child(head(s, k, thin)).child(page)
}
