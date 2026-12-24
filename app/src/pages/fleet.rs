use rune::{Cx, El, col, el, row, text, text_input};

use crate::line::{Machine, Shared};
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

fn some(names: &[String]) -> String {
    const MOST: usize = 4;
    let shown = names.iter().take(MOST).cloned().collect::<Vec<_>>().join(", ");
    if names.len() > MOST { format!("{shown} and {} more", names.len() - MOST) } else { shown }
}

fn sharing(k: Look, shared: &Shared, busy: bool) -> El {
    let mark = match shared.state.as_str() {
        "current" => k.live,
        "stuck" => k.alarm,
        _ => k.warn,
    };
    let line = if busy { "Refreshing…".to_owned() } else { shared.line.clone() };
    let mut words =
        col().grow(1.0).min_w(0.0).gap(2.0).child(text(line.clone()).font(look::STRONG).color(k.ink).truncate().role("status").label(line));
    let mut said = Vec::new();
    if !shared.why.is_empty() {
        said.push(shared.why.clone());
    }
    let known: Vec<String> = shared.machines.iter().filter(|m| m.memories > 0).map(|m| format!("{} memories from {}", m.memories, m.name)).collect();
    if !known.is_empty() {
        said.push(format!("Has {}", known.join(", ")));
    }
    if shared.moved > 0 {
        for (names, verb) in [(&shared.came, "Came here"), (&shared.went, "Sent")] {
            if !names.is_empty() {
                said.push(format!("{verb} {}: {}", look::ago(shared.moved), some(names)));
            }
        }
        if !shared.old.is_empty() {
            said.push(format!("Earlier versions in the trash: {}", shared.old.len()));
        }
    }
    if !shared.lacks.is_empty() {
        said.push(format!("Connected at home and not here: {}", some(&shared.lacks)));
    }
    for stay in &shared.stays {
        said.push(format!("Stays on this machine: {}. {}", stay.what, stay.why));
    }
    for line in said {
        words = words.child(text(line).font(look::SMALL).color(k.soft).wrap().w_full());
    }
    let top = row().w_full().gap(14.0).items_start().child(row().h(20.0).child(look::dot(mark))).child(words).child(look::button(
        k,
        "refresh",
        "Refresh",
        true,
        |s, _| s.refresh(),
    ));
    shared.machines.iter().filter(|m| m.asking).fold(col().key("sharing").w_full().gap(12.0).child(top), |c, m| {
        let name = m.name.clone();
        c.child(
            row()
                .w_full()
                .pl(22.0)
                .gap(14.0)
                .center_y()
                .child(
                    text(format!("{} would like to share rules, memories and scripts", m.name))
                        .font(look::PLAIN)
                        .color(k.ink)
                        .wrap()
                        .grow(1.0)
                        .min_w(0.0),
                )
                .child(look::button(k, &format!("accept-{}", m.name), "Accept", false, move |s, _| s.accept(name.clone()))),
        )
    })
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
    let mut page = col().key("fleet").w_full().gap(32.0).pt(8.0).pb(48.0);
    if !s.shared.state.is_empty() && s.shared.state != "off" {
        page = page.child(sharing(k, &s.shared, s.refreshing || s.shared.running));
    }
    page.child(if asked { col().w_full().gap(24.0).child(look::field(k, input)).child(answer) } else { col().w_full().child(look::field(k, input)) })
        .child(col().w_full().gap(6.0).child(look::heading(k, "Machines")).child(list))
}
