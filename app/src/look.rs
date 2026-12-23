use std::sync::OnceLock;

use rune::tok::TextStyle;
use rune::{Color, El, Family, LineCap, OpticalSize, Shape, Tx, canvas_with, col, el, row, text};

use rune_kit::{FocusRingMetrics, Kit, PaletteSeed, SegmentedControl, SegmentedLook, SegmentedMetrics};

use crate::state::Body;

#[derive(Clone, Copy)]
pub struct Look {
    pub dark: bool,
    pub page: Color,
    pub ink: Color,
    pub soft: Color,
    pub faint: Color,
    pub fill: Color,
    pub live: Color,
    pub warn: Color,
    pub alarm: Color,
}

fn shade(code: &str) -> Color {
    rune::hex(code).unwrap_or(Color::BLACK)
}

pub fn look(dark: bool) -> Look {
    static BOTH: OnceLock<[Look; 2]> = OnceLock::new();
    BOTH.get_or_init(|| {
        [
            Look {
                dark: false,
                page: shade("#ffffff"),
                ink: shade("#010101"),
                soft: shade("#696969"),
                faint: shade("#757575"),
                fill: shade("#f3f3f3"),
                live: shade("#12c464"),
                warn: shade("#dc6803"),
                alarm: shade("#d92d20"),
            },
            Look {
                dark: true,
                page: shade("#010101"),
                ink: shade("#f7f7f7"),
                soft: shade("#a0a0a0"),
                faint: shade("#8a8a8a"),
                fill: shade("#141414"),
                live: shade("#33f282"),
                warn: shade("#fdb022"),
                alarm: shade("#f97066"),
            },
        ]
    })[dark as usize]
}

impl Look {
    pub fn mood(&self, state: &str) -> Color {
        match state {
            "strained" => self.alarm,
            "busy" => self.warn,
            _ => self.live,
        }
    }
}

const fn style(size: f32, weight: f32, line_height: f32, tracking: f32, family: Family) -> TextStyle {
    TextStyle { size, weight, family, line_height, tracking, variations: "", features: "'tnum' 1", optical_size: OpticalSize::Auto, italic: false }
}

pub const TITLE: TextStyle = style(24.0, 600.0, 30.0, -0.6, Family::Sans);
pub const FIGURE: TextStyle = style(24.0, 500.0, 30.0, -0.5, Family::Sans);
pub const LEAD: TextStyle = style(16.0, 400.0, 24.0, 0.0, Family::Sans);
pub const STRONG: TextStyle = style(14.0, 500.0, 20.0, 0.0, Family::Sans);
pub const PLAIN: TextStyle = style(14.0, 400.0, 20.0, 0.0, Family::Sans);
pub const MONO: TextStyle = style(12.0, 400.0, 18.0, 0.0, Family::Mono);
pub const SMALL: TextStyle = style(13.0, 400.0, 18.0, 0.0, Family::Sans);

pub fn dot(color: Color) -> El {
    el().size(8.0, 8.0).radius(4.0).fill(color).self_center()
}

pub fn button(k: Look, key: &str, label: &str, strong: bool, act: impl Fn(&mut Body, &mut Tx) + 'static) -> El {
    let (back, ink) = if strong { (k.ink, k.page) } else { (k.fill, k.ink) };
    row()
        .key(key.to_owned())
        .role("button")
        .label(label.to_owned())
        .focusable(true)
        .focus_ring(2.0, 2.0, k.live)
        .h(32.0)
        .px(12.0)
        .center()
        .radius(4.0)
        .fill(back)
        .hover(ink.alpha(if strong { 0.12 } else { 0.06 }))
        .press_scale(0.97)
        .on_press(act)
        .child(text(label.to_owned()).font(STRONG).color(ink).a11y_hidden())
}

pub fn on_ink(k: Look, key: &str, label: &str, act: impl Fn(&mut Body, &mut Tx) + 'static) -> El {
    row()
        .key(key.to_owned())
        .role("button")
        .label(label.to_owned())
        .focusable(true)
        .focus_ring(2.0, 2.0, k.live)
        .h(32.0)
        .px(10.0)
        .center()
        .radius(4.0)
        .hover(k.page.alpha(0.14))
        .press_scale(0.97)
        .on_press(act)
        .child(text(label.to_owned()).font(STRONG).color(k.page).a11y_hidden())
}

pub fn copyable(k: Look, key: &str, label: &str) -> El {
    let words = label.to_owned();
    row()
        .key(key.to_owned())
        .role("button")
        .label(format!("Copy {label}"))
        .help("Copy")
        .focusable(true)
        .focus_ring(2.0, 2.0, k.live)
        .h(28.0)
        .px(8.0)
        .mr(-8.0)
        .center()
        .radius(4.0)
        .hover(k.ink.alpha(0.08))
        .press_scale(0.97)
        .on_press(move |_: &mut Body, tx: &mut Tx| tx.copy(words.clone()))
        .child(text(label.to_owned()).font(MONO).color(k.soft).a11y_hidden())
}

pub fn choice(k: Look, key: &str, label: &str, on: bool, act: impl Fn(&mut Body, &mut Tx) + 'static) -> El {
    row()
        .key(key.to_owned())
        .role("tab")
        .label(label.to_owned())
        .a11y_selected(on)
        .focusable(true)
        .focus_ring(2.0, 2.0, k.live)
        .h(28.0)
        .px(2.0)
        .center()
        .press_scale(0.97)
        .radius(4.0)
        .on_press(act)
        .child(text(label.to_owned()).font(STRONG).color(if on { k.ink } else { k.faint }).a11y_hidden())
}

pub fn segmented(
    k: Look,
    key: &str,
    label: &str,
    options: &[(&str, &str)],
    chosen: Option<usize>,
    act: impl Fn(&mut Body, usize, &mut Tx) + Clone + 'static,
) -> El {
    const PAD: f32 = 14.0;
    const INSET: f32 = 2.0;
    const MOST: f32 = 272.0;
    let clear = k.ink.alpha(0.0);
    let mut kit = kit(k);
    kit.ty.ui = TextStyle { weight: 500.0, ..SMALL };
    kit.segments_fit_labels = true;
    kit.c.border_focus = k.live;
    kit.metrics.segmented = Some(SegmentedMetrics { height: 32.0, padding_x: PAD, radius: 6.0, inset: INSET, gap: 0.0 });
    kit.metrics.focus_ring = Some(FocusRingMetrics { width: 2.0, offset: 0.0 });
    let names: Vec<&str> = options.iter().map(|(_, name)| *name).collect();
    let width = names.iter().map(|name| rune::text::measure(name, &[], kit.ty.ui, None).0.ceil() + 2.0 * PAD).sum::<f32>() + 2.0 * INSET;
    let control = SegmentedControl::new(&names, chosen)
        .key(key)
        .label(label)
        .width(Some(width.min(MOST)))
        .no_focus_follows()
        .look(SegmentedLook {
            track_fill: k.ink.alpha(0.06),
            track_border_width: 0.0,
            track_border_color: clear,
            indicator_fill: if k.dark { k.ink.alpha(0.16) } else { k.page },
            indicator_border_width: 0.0,
            indicator_border_color: clear,
            indicator_elevated: false,
            hover_fill: clear,
            active_ink: k.ink,
            inactive_ink: k.soft,
            flat: true,
        })
        .on_pick(move |s: &mut Body, i, tx: &mut Tx| {
            if tx.by_keys() {
                tx.instant();
            }
            act(s, i, tx);
        });
    options.iter().enumerate().fold(control, |c, (i, (name, _))| c.segment_key(i, format!("{key}-{name}"))).build(&kit)
}

pub fn heading(k: Look, label: &str) -> El {
    text(label.to_owned()).font(STRONG).color(k.ink).role("heading")
}

pub fn field(k: Look, inner: El) -> El {
    row().h(40.0).w_full().px(12.0).center_y().radius(4.0).fill(k.fill).child(inner)
}

pub fn quiet(k: Look, title: &str, line: &str) -> El {
    col()
        .key("quiet")
        .gap(6.0)
        .child(text(title.to_owned()).font(TITLE).color(k.ink))
        .child(text(line.to_owned()).font(PLAIN).color(k.soft).wrap().max_w(420.0))
}

pub fn trace(points: Vec<Option<f64>>, floor: f64, top: f64, line: Color, wash: Color) -> El {
    canvas_with(move |[w, h], _| {
        let mut shape = Shape::new().line([0.0, h - 0.5], [w, h - 0.5], 1.0, LineCap::Butt, wash);
        let last = points.len().saturating_sub(1).max(1) as f32;
        let place =
            |i: usize, v: f64| [i as f32 * w / last, h - 1.5 - ((v - floor) / (top - floor).max(f64::EPSILON)).clamp(0.0, 1.0) as f32 * (h - 3.0)];
        let mut run: Vec<[f32; 2]> = Vec::new();
        let mut runs: Vec<Vec<[f32; 2]>> = Vec::new();
        for (i, point) in points.iter().enumerate() {
            match point {
                Some(v) => run.push(place(i, *v)),
                None if !run.is_empty() => runs.push(std::mem::take(&mut run)),
                None => {}
            }
        }
        if !run.is_empty() {
            runs.push(run);
        }
        for run in runs {
            if let [only] = run[..] {
                shape = shape.line([only[0] - 0.75, only[1]], [only[0] + 0.75, only[1]], 1.5, LineCap::Round, line);
                continue;
            }
            let mut area = run.clone();
            area.push([run[run.len() - 1][0], h]);
            area.push([run[0][0], h]);
            shape = shape.fill(area, wash).stroke(run, 1.5, line);
        }
        shape
    })
}

pub fn kit(k: Look) -> Kit {
    Kit::from_palette(PaletteSeed { bg: k.page, fg: k.ink, accent: k.live })
}

pub fn percent(x: f64) -> String {
    format!("{:.0}%", x * 100.0)
}

pub fn size(bytes: u64) -> String {
    let gb = bytes as f64 / 1_073_741_824.0;
    if gb >= 10.0 {
        format!("{gb:.0} GB")
    } else if gb >= 1.0 {
        format!("{gb:.1} GB")
    } else {
        format!("{:.0} MB", bytes as f64 / 1_048_576.0)
    }
}

pub fn ago(then: u64) -> String {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let gone = now.saturating_sub(then);
    match gone {
        0..3600 => format!("{} min ago", (gone / 60).max(1)),
        3600..86400 => format!("{} h ago", gone / 3600),
        86400..172_800 => "yesterday".to_owned(),
        _ => format!("{} days ago", gone / 86400),
    }
}
