use rune::{Cx, El, GridTrack, SurfaceFit, col, el, row, text};

use crate::line::Job;
use crate::look::{self, Look};
use crate::state::{Body, SPANS};

fn stat(k: Look, key: &str, name: &str, value: String, note: String, points: Option<(Vec<Option<f64>>, f64)>) -> El {
    let chart = match points {
        Some((points, top)) => look::trace(points, top, k.ink, k.ink.alpha(if k.dark { 0.12 } else { 0.06 })),
        None => el(),
    };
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
        .child(chart.w_full().h(56.0).mt(10.0).a11y_hidden())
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
        .label(format!("{}, {}, {cores} cores, {memory}", job.name, place.join(", ")))
        .h(36.0)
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
    let wide = cx.window_width() >= 1000.0;
    let why = now.verdict.reasons.join(", ");
    let mut said = String::new();
    if let Some(first) = why.chars().next() {
        said.extend(first.to_uppercase());
        said.push_str(&why[first.len_utf8()..]);
        said.push_str(". ");
    }
    said.push_str(&now.advice);
    let art = if k.dark { &s.art.night } else { &s.art.day };
    let headline = col()
        .grow(1.0)
        .min_w(0.0)
        .gap(12.0)
        .child(
            row()
                .gap(10.0)
                .center_y()
                .child(look::dot(k.mood(&now.verdict.state)))
                .child(text(format!("{}, {}", now.machine, now.about)).font(look::SMALL).color(k.soft).truncate()),
        )
        .child(text(format!("{}.", now.verdict.line)).key("verdict").font(look::HERO).color(k.ink).role("heading"))
        .child(text(said).font(look::LEAD).color(k.soft).wrap().max_w(460.0));
    let mut top = row().w_full().h(248.0).center_y().child(headline);
    if let (Some(art), true) = (art, cx.window_width() >= 760.0) {
        top = top.child(el().size(268.0, 268.0).pixels_fit(art.pixels(), SurfaceFit::Fit).a11y_hidden());
    }
    let cores = f64::from(v.cores.max(1));
    let peak = s.trend.load.iter().flatten().copied().fold(cores, f64::max);
    let share = |a: u64, b: u64| if b == 0 { 0.0 } else { a as f64 / b as f64 };
    let spans = SPANS.iter().enumerate().fold(row().gap(14.0).role("tablist").label("Time span"), |r, (i, (name, minutes))| {
        let minutes = *minutes;
        r.child(look::choice(k, &format!("span-{i}"), name, s.span == i, move |s, _| {
            s.span = i;
            s.signal.minutes.store(minutes, std::sync::atomic::Ordering::Relaxed);
            s.signal.wake();
        }))
    });
    let stats = el()
        .w_full()
        .grid_columns(&if wide { vec![GridTrack::new(0.0, 1.0); 4] } else { vec![GridTrack::new(0.0, 1.0); 2] })
        .gap(28.0)
        .child(stat(k, "cpu", "Processor", look::percent(v.cpu), format!("{} cores", v.cores), Some((s.trend.cpu.clone(), 1.0))))
        .child(stat(k, "load", "Load", format!("{:.1}", v.load), format!("peak {peak:.0}"), Some((s.trend.load.clone(), peak))))
        .child(stat(
            k,
            "memory",
            "Memory",
            look::percent(share(v.memory_used, v.memory_total)),
            format!("{} of {}", look::size(v.memory_used), look::size(v.memory_total)),
            Some((s.trend.memory.clone(), 1.0)),
        ))
        .child(stat(k, "disk", "Disk free", look::size(v.disk_free), look::percent(share(v.disk_free, v.disk_total)), None));
    let mut jobs = col().w_full().role("list").label("Using the most");
    for (i, job) in now.jobs.iter().take(10).enumerate() {
        jobs = jobs.child(work(k, i, job, cores));
    }
    col()
        .key("now")
        .w_full()
        .gap(36.0)
        .pb(48.0)
        .child(top)
        .child(
            col()
                .w_full()
                .gap(16.0)
                .child(row().w_full().justify_between().center_y().child(look::heading(k, "Right now")).child(spans))
                .child(stats),
        )
        .child(
            col()
                .w_full()
                .gap(6.0)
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
