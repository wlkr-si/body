use rune::{Cx, El};

use crate::look::{self, Look};
use crate::state::Body;

pub fn view(_: &Body, k: Look, _: &mut Cx<Body>) -> El {
    look::quiet(k, "Yoke", "Your team of models will be here.")
}
