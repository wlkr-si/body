use rune::{Cx, El, GridTrack, col, el, row, text};

use crate::line::Job;
use crate::look::{self, Look};
use crate::state::{Body, SPANS};

struct Line {
    points: Vec<Option<f64>>,
    floor: f64,
    top: f64,
}

fn stat(k: Look, key: &str, name: &str, value: String, note: String, line: Line) -> El {
    col()
        .key(key.to_owned())
        .role("group")
        .label(format!("{name}: {value}, {note}"))
        .min_w(0.0)
        .gap(2.0)
        .child(text(name.to_owned()).font(look::SMALL).color(k.soft))
        .child(
            row()
                .items_baseline()
                .gap(8.0)
                .child(text(value).font(look::FIGURE).color(k.ink))
                .child(text(note).font(look::SMALL).color(k.faint).truncate()),
        )
        .child(
            look::trace(line.points, line.floor, line.top, k.ink, k.ink.alpha(if k.dark { 0.12 } else { 0.06 }))
                .w_full()
                .h(88.0)
                .mt(8.0)
                .a11y_hidden(),
        )
}

fn drift(points: &[Option<f64>]) -> String {
    let mut known = points.iter().flatten();
    let (Some(first), Some(last)) = (known.next(), known.next_back()) else { return String::new() };
    match (last - first).round() as i64 {
        0 => ", steady".into(),
        gone @ ..0 => format!(", down {} GB", -gone),
        more => format!(", up {more} GB"),
    }
}

fn work(k: Look, i: usize, job: &Job, most: f64) -> El {
    let mut place = Vec::new();
    if !job.project.is_empty() {
        place.push(job.project.clone());
    }
    if !job.via.is_empty() {
        place.push(format!("started by {}", job.via));
    }
    let cores = if job.cores >= 0.05 { format!("{:.1}", job.cores) } else { "–".into() };
    let memory = if job.memory > 0 { look::size(job.memory) } else { "–".into() };
    let share = (job.cores / most.max(1.0)).clamp(0.0, 1.0) as f32;
    row()
        .key(format!("job-{i}"))
        .role("listitem")
        .label([vec![job.name.clone()], place.clone(), vec![format!("{cores} cores"), memory.clone()]].concat().join(", "))
        .h(32.0)
        .w_full()
        .center_y()
        .gap(16.0)
        .child(
            row()
                .grow(1.0)
                .min_w(0.0)
                .items_baseline()
                .gap(10.0)
                .child(text(job.name.clone()).font(look::STRONG).color(k.ink).truncate())
                .child(text(place.join(", ")).font(look::SMALL).color(k.soft).truncate()),
        )
        .child(row().w(140.0).h(4.0).self_center().radius(2.0).fill(k.fill).child(el().h(4.0).radius(2.0).w_frac(share).fill(k.ink)))
        .child(text(cores).font(look::PLAIN).color(k.ink).w(44.0).align(rune::Align::End))
        .child(text(memory).font(look::PLAIN).color(k.soft).w(72.0).align(rune::Align::End))
}

pub fn view(s: &Body, k: Look, cx: &mut Cx<Body>) -> El {
    let Some(now) = &s.now else { return el() };
    let v = &now.vitals;
    let wide = cx.window_width() >= 900.0;
    let why = now.verdict.reasons.join(", ");
    let mut said = String::new();
    if let Some(first) = why.chars().next() {
        said.extend(first.to_uppercase());
        said.push_str(&why[first.len_utf8()..]);
        said.push_str(". ");
    }
    said.push_str(&now.advice);
    let spans = SPANS.iter().enumerate().fold(row().gap(14.0).role("tablist").label("Time span"), |r, (i, (key, name, minutes))| {
        let minutes = *minutes;
        r.child(look::choice(k, key, name, s.span == i, move |s, _| {
            s.span = i;
            s.signal.minutes.store(minutes, std::sync::atomic::Ordering::Relaxed);
            s.signal.wake();
        }))
    });
    let top = col()
        .w_full()
        .gap(4.0)
        .pt(12.0)
        .child(
            row()
                .w_full()
                .justify_between()
                .center_y()
                .child(
                    row()
                        .gap(10.0)
                        .center_y()
                        .child(look::dot(k.mood(&now.verdict.state)))
                        .child(text(now.verdict.line.clone()).key("verdict").font(look::TITLE).color(k.ink).role("heading")),
                )
                .child(spans),
        )
        .child(text(said).font(look::PLAIN).color(k.soft).wrap().w_full());
    let cores = f64::from(v.cores.max(1));
    let peak = s.trend.load.iter().flatten().copied().fold(cores, f64::max);
    let share = |a: u64, b: u64| if b == 0 { 0.0 } else { a as f64 / b as f64 };
    let (low, high) = s.trend.disk.iter().flatten().fold((f64::MAX, 0.0_f64), |(low, high), gb| (low.min(*gb), high.max(*gb)));
    let room = ((high - low) * 0.2).max(2.0);
    let whole = |points: &[Option<f64>]| Line { points: points.to_vec(), floor: 0.0, top: 1.0 };
    let stats = el()
        .w_full()
        .grid_columns(&vec![GridTrack::new(0.0, 1.0); if wide { 4 } else { 2 }])
        .gap(28.0)
        .child(stat(k, "cpu", "Processor", look::percent(v.cpu), format!("{} cores", v.cores), whole(&s.trend.cpu)))
        .child(stat(
            k,
            "load",
            "Load",
            format!("{:.1}", v.load),
            format!("peak {peak:.0}"),
            Line { points: s.trend.load.clone(), floor: 0.0, top: peak },
        ))
        .child(stat(
            k,
            "memory",
            "Memory",
            look::percent(share(v.memory_used, v.memory_total)),
            format!("{} of {}", look::size(v.memory_used), look::size(v.memory_total)),
            whole(&s.trend.memory),
        ))
        .child(stat(
            k,
            "disk",
            "Disk free",
            look::size(v.disk_free),
            format!("{}{}", look::percent(share(v.disk_free, v.disk_total)), drift(&s.trend.disk)),
            Line { points: s.trend.disk.clone(), floor: (low - room).max(0.0), top: high + room },
        ));
    let mut jobs = col().w_full().role("list").label("Using the most");
    for (i, job) in now.jobs.iter().take(12).enumerate() {
        jobs = jobs.child(work(k, i, job, cores));
    }
    col().key("now").w_full().gap(28.0).pb(28.0).child(top).child(stats).child(
        col()
            .w_full()
            .gap(4.0)
            .child(
                row()
                    .w_full()
                    .gap(16.0)
                    .items_baseline()
                    .child(row().grow(1.0).child(look::heading(k, "Using the most")))
                    .child(text("Cores").font(look::SMALL).color(k.soft).w(44.0).align(rune::Align::End))
                    .child(text("Memory").font(look::SMALL).color(k.soft).w(72.0).align(rune::Align::End)),
            )
            .child(jobs),
    )
}
