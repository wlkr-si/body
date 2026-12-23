use rune::{Cx, El, GridTrack, col, el, row, text};

use crate::line::Links;
use crate::look::{self, Look};
use crate::state::Body;

const GROUPS: [(&str, &str); 4] = [("languages", "Languages"), ("build", "Build"), ("services", "Services"), ("agents", "Agents")];

fn grid(k: Look, links: &Links) -> El {
    let agents: Vec<_> = links.agents.iter().filter(|a| !a.links.is_empty()).collect();
    let mut names: Vec<&str> = agents.iter().flat_map(|a| a.links.iter().map(|l| l.name.as_str())).collect();
    names.sort_unstable();
    names.dedup();
    if names.is_empty() {
        return text("No agent on this machine has an MCP server.").font(look::PLAIN).color(k.soft);
    }
    let cell = || row().w(112.0).justify_center().center_y();
    let head = agents.iter().fold(row().w_full().h(32.0).center_y().child(el().grow(1.0)), |r, a| {
        r.child(cell().child(text(a.name.clone()).font(look::SMALL).color(k.soft)))
    });
    names.iter().fold(col().w_full().role("table").label("MCP servers by agent").child(head), |c, name| {
        let line = agents.iter().fold(
            row()
                .key(format!("server-{name}"))
                .role("row")
                .w_full()
                .h(32.0)
                .center_y()
                .child(row().grow(1.0).min_w(0.0).child(text((*name).to_owned()).font(look::PLAIN).color(k.ink).truncate())),
            |r, a| {
                let link = a.links.iter().find(|l| l.name == *name);
                let (mark, said) = match link {
                    Some(l) if l.on => (el().size(8.0, 8.0).radius(4.0).fill(k.ink), "on"),
                    Some(_) => (el().size(8.0, 8.0).radius(4.0).border(1.5, k.faint), "off"),
                    None => (el().size(8.0, 8.0), "not set up"),
                };
                r.child(cell().role("cell").label(format!("{name} in {}: {said}", a.name)).child(mark))
            },
        );
        c.child(line)
    })
}

fn helper(k: Look, name: &str, line: String, live: bool, more: El) -> El {
    col()
        .min_w(0.0)
        .gap(6.0)
        .child(
            row()
                .gap(10.0)
                .center_y()
                .child(if live { look::dot(k.live) } else { el().size(8.0, 8.0).radius(4.0).border(1.5, k.faint) })
                .child(text(name.to_owned()).font(look::STRONG).color(k.ink)),
        )
        .child(text(line).font(look::PLAIN).color(k.soft).wrap().w_full())
        .child(more)
}

pub fn view(s: &Body, k: Look, _: &mut Cx<Body>) -> El {
    let (executor, yoke) = (&s.links.executor, &s.links.yoke);
    let said = if executor.running {
        match executor.apps.is_empty() {
            true => format!("Running at {}. No apps yet.", executor.endpoint),
            false => format!("Running with {}.", executor.apps.join(", ")),
        }
    } else if executor.installed {
        "Installed, but not running.".to_owned()
    } else {
        "Not installed on this machine.".to_owned()
    };
    let more = if executor.installed || executor.running {
        el()
    } else {
        row().child(look::button(k, "executor", "Get Executor", false, |_, tx| {
            tx.open_url("https://executor.sh").ok();
        }))
    };
    let crew = ["top", "middle", "low"].iter().fold(col().w_full().gap(2.0), |c, tier| {
        let names: Vec<&str> = yoke.workers.iter().filter(|w| w.tier == *tier).map(|w| w.label.as_str()).collect();
        if names.is_empty() {
            return c;
        }
        c.child(text(format!("{tier}: {}", names.join(", "))).font(look::SMALL).color(k.faint).wrap().w_full())
    });
    let team = if yoke.installed {
        let leads: Vec<&str> = yoke.orchestrators.iter().map(|o| o.label.as_str()).collect();
        format!("{} workers at once, led by {}.", yoke.parallel, leads.join(", "))
    } else {
        "Not installed on this machine.".to_owned()
    };
    let half = [GridTrack::new(0.0, 1.0); 2];
    let quarter = [GridTrack::new(0.0, 1.0); 4];
    let tools = GROUPS.iter().fold(el().w_full().grid_columns(&quarter).gap(24.0), |g, (group, name)| {
        let list = s.stack.tools.iter().filter(|t| t.group == *group).fold(
            col().gap(4.0).child(text(*name).font(look::SMALL).color(k.soft).mb(4.0)),
            |c, t| {
                c.child(
                    row()
                        .gap(8.0)
                        .items_baseline()
                        .child(text(t.name.clone()).font(look::PLAIN).color(k.ink))
                        .child(text(t.version.clone()).font(look::SMALL).color(k.faint).truncate()),
                )
            },
        );
        g.child(list.min_w(0.0))
    });
    col()
        .key("tools")
        .w_full()
        .gap(40.0)
        .pt(12.0)
        .pb(48.0)
        .child(el().w_full().grid_columns(&half).gap(40.0).child(helper(k, "Executor", said, executor.running, more)).child(helper(
            k,
            "Yoke",
            team,
            yoke.installed,
            crew,
        )))
        .child(col().w_full().gap(6.0).child(look::heading(k, "MCP servers")).child(grid(k, &s.links)))
        .child(col().w_full().gap(14.0).child(look::heading(k, "Installed here")).child(tools))
}
