use rune::{Cx, El, FileDialogOptions, col, el, row, text, text_input};

use rune_kit::Markdown;

use crate::look::{self, Look};
use crate::state::{Body, Draft};

fn editor(draft: &Draft, k: Look) -> El {
    let words = text_input(&draft.text, look::LEAD)
        .key("me-text")
        .label("Who you are")
        .w_full()
        .min_h(280.0)
        .color(k.ink)
        .return_inserts_newline(true)
        .placeholder("Your name, what you do and how to work with you", k.faint)
        .on_edit_opt(|s: &mut Body| s.me.as_mut().map(|d| &mut d.text));
    let mut out = col()
        .key("editor")
        .w_full()
        .max_w(720.0)
        .gap(16.0)
        .pt(12.0)
        .pb(48.0)
        .child(
            col()
                .gap(4.0)
                .child(text("Who you are").font(look::TITLE).color(k.ink).role("heading"))
                .child(text("Every agent reads this first").font(look::PLAIN).color(k.soft)),
        )
        .child(row().w_full().px(16.0).py(14.0).radius(4.0).fill(k.fill).child(words));
    if !draft.trouble.is_empty() {
        out = out.child(text(draft.trouble.clone()).font(look::PLAIN).color(k.alarm).wrap().w_full().role("alert"));
    }
    out.child(row().gap(8.0).child(look::button(k, "me-keep", "Save", true, |s, _| s.keep_me())).child(look::button(
        k,
        "me-drop",
        "Cancel",
        false,
        |s, _| s.me = None,
    )))
}

pub fn view(s: &Body, k: Look, cx: &mut Cx<Body>) -> El {
    if let Some(draft) = &s.me {
        return editor(draft, k);
    }
    let Some(c) = &s.context else { return el() };
    let words = c.text.clone();
    let title = if s.folder.is_empty() || c.project.is_empty() { "Any project".to_owned() } else { c.project.clone() };
    let acts = row()
        .gap(8.0)
        .child(look::button(k, "folder", "Choose a project", false, |_, tx| {
            tx.open_folder(FileDialogOptions::default(), |s: &mut Body, answer, _| {
                if let Ok(Some(path)) = answer {
                    s.folder = path.display().to_string();
                    s.brief();
                }
            });
        }))
        .child(look::button(k, "copy", if s.copied { "Copied" } else { "Copy" }, false, move |s, tx| {
            tx.copy(words.clone());
            s.copied = true;
        }))
        .child(look::button(k, "me", "Edit who you are", false, |s, tx| s.edit_me(tx)));
    col()
        .key("context")
        .w_full()
        .gap(24.0)
        .pt(12.0)
        .pb(48.0)
        .child(
            if cx.window_width() >= 800.0 { row().justify_between().items_end().gap(24.0) } else { col().gap(16.0) }
                .w_full()
                .child(
                    col()
                        .min_w(0.0)
                        .gap(4.0)
                        .child(text(title).font(look::TITLE).color(k.ink).truncate().role("heading"))
                        .child(text(format!("What an agent reads when it asks, about {} tokens", c.tokens)).font(look::PLAIN).color(k.soft)),
                )
                .child(acts),
        )
        .child(Markdown::new(c.text.clone()).selectable(true).build(&look::kit(k)).key("brief").w_full())
}
