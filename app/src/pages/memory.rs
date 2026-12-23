use rune::{Cx, El, GrowthSpec, Key, KeyEvent, ScrollSpec, Tx, col, el, row, text, text_input};
use rune_kit::Markdown;

use crate::line::Hit;
use crate::look::{self, Look};
use crate::state::{Body, Draft, KINDS};

fn entry(k: Look, hit: &Hit, on: bool) -> El {
    let id = hit.id.clone();
    let mut from = vec![hit.from.clone()];
    if !hit.project.is_empty() {
        from.push(hit.project.clone());
    }
    if hit.changed > 0 {
        from.push(look::ago(hit.changed));
    }
    let line = if hit.about.is_empty() { hit.excerpt.clone() } else { hit.about.clone() };
    col()
        .key(hit.id.clone())
        .role("option")
        .label(format!("{}. {}", hit.title, from.join(", ")))
        .a11y_selected(on)
        .w_full()
        .h(78.0)
        .px(12.0)
        .justify_center()
        .gap(1.0)
        .radius(4.0)
        .fill(if on { k.fill } else { k.page })
        .hover(k.ink.alpha(0.03))
        .on_press(move |s: &mut Body, tx: &mut Tx| {
            tx.instant();
            s.pick(Some(id.clone()));
        })
        .child(text(hit.title.clone()).font(look::STRONG).color(k.ink).truncate())
        .child(text(line).font(look::SMALL).color(k.soft).truncate())
        .child(text(from.join(" · ")).font(look::SMALL).color(k.faint).truncate())
}

fn reader(s: &Body, k: Look) -> El {
    let Some(page) = &s.page else {
        return if s.found.hits.is_empty() { look::quiet(k, "Nothing matches.", "Try fewer words, or look in everything.") } else { el() };
    };
    let mut facts = vec![page.from.clone()];
    if !page.project.is_empty() {
        facts.push(page.project.clone());
    }
    if page.changed > 0 {
        facts.push(look::ago(page.changed));
    }
    let (path, body) = (page.path.clone(), page.text.clone());
    let mut acts = row()
        .gap(8.0)
        .child(look::button(k, "open", "Open file", false, move |s, tx| {
            if tx.open_path(&path).is_err() {
                s.say("That file could not be opened.");
            }
        }))
        .child(look::button(k, "copy", if s.copied { "Copied" } else { "Copy" }, false, move |s, tx| {
            tx.copy(body.clone());
            s.copied = true;
        }));
    if page.own {
        acts = acts.child(look::button(k, "forget", "Forget", false, |s, _| s.forget()));
    }
    let about = if page.about.is_empty() { el() } else { text(page.about.clone()).font(look::LEAD).color(k.soft).wrap().w_full().selectable(true) };
    col()
        .key(format!("reader-{}", page.id))
        .w_full()
        .gap(16.0)
        .pb(48.0)
        .child(
            col()
                .w_full()
                .gap(6.0)
                .child(text(page.title.clone()).font(look::TITLE).color(k.ink).wrap().w_full().role("heading").selectable(true))
                .child(text(facts.join(" · ")).font(look::SMALL).color(k.faint)),
        )
        .child(about)
        .child(acts)
        .child(Markdown::new(page.text.clone()).selectable(true).build(&look::kit(k)).w_full())
}

fn composer(draft: &Draft, k: Look) -> El {
    let title = text_input(&draft.title, look::PLAIN)
        .key("draft-title")
        .label("Title")
        .w_full()
        .color(k.ink)
        .placeholder("Title", k.faint)
        .on_edit_opt(|s: &mut Body| s.draft.as_mut().map(|d| &mut d.title));
    let words = text_input(&draft.text, look::PLAIN)
        .key("draft-text")
        .label("What to remember")
        .w_full()
        .min_h(180.0)
        .color(k.ink)
        .return_inserts_newline(true)
        .placeholder("The fact, why it matters and when to use it", k.faint)
        .on_edit_opt(|s: &mut Body| s.draft.as_mut().map(|d| &mut d.text));
    let mut out = col()
        .key("composer")
        .w_full()
        .gap(12.0)
        .child(text("Remember something").font(look::TITLE).color(k.ink).role("heading"))
        .child(look::field(k, title))
        .child(row().w_full().px(12.0).py(10.0).radius(4.0).fill(k.fill).child(words));
    if !draft.trouble.is_empty() {
        out = out.child(text(draft.trouble.clone()).font(look::PLAIN).color(k.alarm).wrap().w_full().role("alert"));
    }
    out.child(row().gap(8.0).child(look::button(k, "keep", "Remember", true, |s, _| s.keep())).child(look::button(
        k,
        "drop",
        "Cancel",
        false,
        |s, _| s.draft = None,
    )))
}

pub fn view(s: &Body, k: Look, cx: &mut Cx<Body>) -> El {
    let wide = cx.window_width() >= 680.0;
    let input = text_input(&s.query, look::LEAD)
        .key("search")
        .label("Search memories, skills and rules")
        .w_full()
        .single_line()
        .color(k.ink)
        .placeholder("Search everything your agents remember", k.faint)
        .on_edit(|s: &mut Body| &mut s.query)
        .on_input_key(|s: &mut Body, event: &KeyEvent, tx: &mut Tx| {
            match event.key {
                Key::Down => s.step(1, tx),
                Key::Up => s.step(-1, tx),
                _ => return false,
            }
            true
        })
        .on_input_change(|s: &mut Body, _| s.search());
    let kinds = KINDS.iter().enumerate().fold(row().gap(14.0).role("tablist").label("Kind"), |r, (i, (key, name, _))| {
        r.child(look::choice(k, key, name, s.kind == i, move |s, _| {
            s.kind = i;
            s.search();
        }))
    });
    let count = s.found.hits.len();
    let rows = col().w_full().growth(GrowthSpec::default()).virtual_rows(
        count,
        78.0,
        |s: &Body, i| s.found.hits[i].id.clone().into(),
        move |s: &Body, i| {
            let hit = &s.found.hits[i];
            entry(k, hit, s.picked.as_deref() == Some(hit.id.as_str()))
        },
    );
    let list = if wide { col().w(340.0).h_full() } else { col().w_full().h(236.0) }
        .gap(10.0)
        .child(row().w_full().justify_between().center_y().child(kinds).child(text(format!("{count}")).font(look::SMALL).color(k.faint)))
        .child(
            col()
                .key(format!("results-{}", s.landed))
                .role("listbox")
                .label("Results")
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .scroll(ScrollSpec::default())
                .scroll_edge_fade(20.0)
                .child(rows),
        );
    let right = match &s.draft {
        Some(draft) => composer(draft, k),
        None => reader(s, k),
    };
    let page = col().key("page").grow(1.0).scroll(ScrollSpec::default()).scroll_edge_fade(20.0);
    let page = if wide { page.min_w(0.0).h_full() } else { page.min_h(0.0).w_full() };
    col()
        .key("memory")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .gap(16.0)
        .pt(8.0)
        .child(
            row()
                .w_full()
                .gap(8.0)
                .center_y()
                .child(row().grow(1.0).child(look::field(k, input)))
                .child(look::button(k, "new", "New memory", true, |s, tx| s.compose(tx)).h(40.0)),
        )
        .child(
            if wide { row().gap(32.0) } else { col().gap(24.0) }
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .children((wide || s.draft.is_none()).then_some(list))
                .child(page.child(right)),
        )
}
