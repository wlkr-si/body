use rune::{Cx, El, ScrollSpec, Tx, col, el, row, text};

use crate::look::{self, Look};
use crate::pages;
use crate::state::{Body, TABS, Tab};

fn bar(s: &Body, k: Look, cx: &Cx<Body>) -> El {
    let tabs = TABS.iter().fold(row().gap(20.0).role("tablist").label("Body"), |r, (tab, name)| {
        let tab = *tab;
        r.child(look::choice(k, &format!("tab-{}", name.to_lowercase()), name, s.tab == tab, move |s, tx| {
            tx.instant();
            s.go(tab, tx);
        }))
    });
    let mut right = row().gap(8.0).center_y();
    match &s.now {
        Some(now) if s.tab == Tab::Now => {
            let said = if cx.window_width() >= 900.0 { format!("{}, {}", now.machine, now.about) } else { now.machine.clone() };
            right = right.child(text(said).font(look::SMALL).color(k.faint).truncate());
        }
        Some(now) => {
            right = right.child(look::dot(k.mood(&now.verdict.state))).child(text(now.verdict.line.clone()).font(look::SMALL).color(k.soft));
        }
        None => {}
    }
    row()
        .key("bar")
        .h(52.0)
        .w_full()
        .pl(cx.chrome_insets().leading.max(20.0) + 12.0)
        .pr(28.0)
        .center_y()
        .justify_between()
        .window_drag()
        .child(tabs)
        .child(right)
}

fn away(s: &Body, k: Look) -> El {
    let mut words = col().items_center().gap(10.0).child(text("One body for every agent.").font(look::TITLE).color(k.ink).role("heading")).child(
        text("Body runs quietly in the background and starts when you log in. Everything stays on this machine.")
            .font(look::PLAIN)
            .color(k.soft)
            .wrap()
            .align(rune::Align::Center)
            .max_w(380.0),
    );
    if !s.trouble.is_empty() {
        words = words.child(text(s.trouble.clone()).font(look::PLAIN).color(k.alarm).wrap().max_w(420.0).role("alert"));
    }
    let label = if s.starting { "Starting…" } else { "Start Body" };
    col().key("away").w_full().grow(1.0).center().gap(20.0).pb(52.0).child(words).child(look::button(k, "start", label, true, |s, _| {
        if !s.starting {
            s.start();
        }
    }))
}

fn notice(s: &Body, k: Look) -> El {
    let Some(notice) = &s.notice else { return el() };
    let mut line = row()
        .key("notice")
        .role("status")
        .label(notice.line.clone())
        .h(44.0)
        .max_w(560.0)
        .pl(16.0)
        .pr(6.0)
        .gap(12.0)
        .center_y()
        .radius(6.0)
        .fill(k.ink)
        .child(text(notice.line.clone()).font(look::STRONG).color(k.page).truncate().min_w(0.0).a11y_hidden());
    let mut acts = row().gap(2.0);
    if !notice.undo.is_empty() {
        acts = acts.child(look::on_ink(k, "undo", "Undo", |s, _| s.undo()));
    }
    line = line.child(acts.child(look::on_ink(k, "dismiss", "Dismiss", |s, _| s.notice = None)));
    row().key("notices").absolute_frac(0.0, 1.0).w_full().h(0.0).justify_center().child(row().mt(-68.0).h(44.0).child(line))
}

pub fn view(s: &Body, cx: &mut Cx<Body>) -> El {
    let k = look::look(cx.system_dark());
    cx.focus_ring(2.0, 2.0, k.live);
    let name = TABS.iter().find(|(tab, _)| *tab == s.tab).map_or("Body", |(_, name)| name);
    let over = if s.tab == Tab::Yoke && !gone(s) { pages::yoke::over(s, k) } else { vec![] };
    col()
        .key("window")
        .label(name)
        .on_window_focus(|s: &mut Body, on, _: &mut Tx| {
            if on {
                s.back();
            }
        })
        .w_full()
        .h_full()
        .fill(k.page)
        .child(content(s, k, cx))
        .child(notice(s, k))
        .children(over)
}

fn gone(s: &Body) -> bool {
    let kept = match s.tab {
        Tab::Context => s.rules.sheet.is_some(),
        Tab::Yoke => s.team.dirty(),
        _ => false,
    };
    s.away && !kept
}

fn content(s: &Body, k: Look, cx: &mut Cx<Body>) -> El {
    let page = col().key("body").w_full().h_full().child(bar(s, k, cx));
    if gone(s) {
        return page.child(away(s, k));
    }
    if s.tab == Tab::Memory {
        return page.child(col().w_full().grow(1.0).min_h(0.0).px(28.0).pb(20.0).child(pages::memory::view(s, k, cx)));
    }
    let body = match s.tab {
        Tab::Now => pages::now::view(s, k, cx),
        Tab::Fleet => pages::fleet::view(s, k, cx),
        Tab::Tools => pages::tools::view(s, k, cx),
        Tab::Yoke => pages::yoke::view(s, k, cx),
        _ => pages::context::view(s, k, cx),
    };
    page.child(
        col()
            .key(format!("scroll-{}", s.tab as u8))
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .scroll(ScrollSpec::default())
            .scroll_edge_fade(16.0)
            .scroll_margin(if s.tab == Tab::Yoke { 80.0 } else { 16.0 })
            .child(row().w_full().justify_center().child(col().w_full().max_w(1080.0).px(28.0).child(body))),
    )
}
