use rune::{Cx, El, FileDialogOptions, col, el, row, text};

use rune_kit::Markdown;

use crate::line;
use crate::look::{self, Look};
use crate::state::Body;

pub fn view(s: &Body, k: Look, _: &mut Cx<Body>) -> El {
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
        .child(look::button(k, "me", "Edit who you are", false, |s, tx| {
            let path = line::home().join("me.md");
            if !path.exists() && std::fs::write(&path, "Name and how to work with me.\n").is_err() {
                s.trouble = "me.md could not be created.".into();
                return;
            }
            if tx.open_path(&path).is_err() {
                s.trouble = "me.md could not be opened.".into();
            }
        }));
    col()
        .key("context")
        .w_full()
        .gap(24.0)
        .pt(12.0)
        .pb(48.0)
        .child(
            row()
                .w_full()
                .justify_between()
                .items_end()
                .gap(24.0)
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
