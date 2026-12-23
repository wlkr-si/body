use rune::{Cx, El, col, el, row, text, text_input};

use crate::line::Machine;
use crate::look::{self, Look};
use crate::state::Body;

fn system(name: &str) -> &str {
    match name {
        "macos" => "macOS",
        "windows" => "Windows",
        "linux" => "Linux",
        "ios" => "iOS",
        "android" => "Android",
        other => other,
    }
}

fn machine(k: Look, i: usize, m: &Machine) -> El {
    let mut facts = Vec::new();
    if !m.system.is_empty() {
        facts.push(system(&m.system).to_owned());
    }
    if m.cores > 0 {
        facts.push(format!("{} cores", m.cores));
    }
    if m.memory_gb > 0 {
        facts.push(format!("{} GB", m.memory_gb));
    }
    let status = match m.online {
        Some(true) if m.here => "this machine".to_owned(),
        Some(true) => "online".to_owned(),
        Some(false) if m.seen.is_empty() => "offline".to_owned(),
        Some(false) => format!("seen {}", m.seen),
        None => "not known".to_owned(),
    };
    let up = m.online == Some(true);
    let mark = if up { look::dot(k.live) } else { el().size(8.0, 8.0).radius(4.0).border(1.5, k.faint).self_center() };
    let mut right = row().gap(10.0).center_y().child(text(status).font(look::SMALL).color(k.soft));
    if !m.reach.is_empty() {
        right = right.child(look::copyable(k, &format!("reach-{i}"), &m.reach));
    }
    let mut lines = col().grow(1.0).min_w(0.0).gap(2.0).child(
        row()
            .items_baseline()
            .gap(10.0)
            .child(text(m.name.clone()).font(look::STRONG).color(k.ink))
            .child(text(facts.join(", ")).font(look::SMALL).color(k.soft).truncate()),
    );
    if !m.role.is_empty() {
        lines = lines.child(text(m.role.clone()).font(look::SMALL).color(k.soft).wrap().w_full());
    }
    if !m.can.is_empty() {
        lines = lines.child(text(format!("Can: {}", m.can.join(", "))).font(look::SMALL).color(k.faint).wrap().w_full());
    }
    row()
        .key(format!("machine-{i}"))
        .role("listitem")
        .label(m.name.clone())
        .w_full()
        .min_h(56.0)
        .py(10.0)
        .gap(14.0)
        .center_y()
        .child(mark)
        .child(lines)
        .child(right)
}

pub fn view(s: &Body, k: Look, _: &mut Cx<Body>) -> El {
    let input = text_input(&s.needs, look::LEAD)
        .key("needs")
        .label("What does the job need?")
        .w_full()
        .single_line()
        .color(k.ink)
        .placeholder("What does the job need? Try android, windows or xcode", k.faint)
        .on_edit(|s: &mut Body| &mut s.needs)
        .on_input_change(|s: &mut Body, _| s.place());
    let mut answer = col().w_full().gap(4.0);
    let asked = !s.needs.text.trim().is_empty();
    if let (true, Some(p)) = (asked, &s.placed) {
        let title = match &p.pick {
            Some(name) => name.clone(),
            None => "Nowhere right now".to_owned(),
        };
        let why = match (&p.pick, p.choices.first()) {
            (Some(_), Some(best)) => format!("It is {}.", best.why.replace("; ", ", ")),
            _ => p.line.clone(),
        };
        answer = answer
            .child(text(title).font(look::TITLE).color(k.ink).truncate().role("heading"))
            .child(text(why).font(look::PLAIN).color(k.soft).wrap().max_w(720.0));
    }
    let list = s.fleet.machines.iter().enumerate().fold(col().w_full().role("list").label("Machines"), |c, (i, m)| c.child(machine(k, i, m)));
    col()
        .key("fleet")
        .w_full()
        .gap(32.0)
        .pt(8.0)
        .pb(48.0)
        .child(if asked { col().w_full().gap(24.0).child(look::field(k, input)).child(answer) } else { col().w_full().child(look::field(k, input)) })
        .child(col().w_full().gap(6.0).child(look::heading(k, "Machines")).child(list))
}
