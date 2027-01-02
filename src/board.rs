//! HATTR: the board, now an in-place split. A person splits a pane with a
//! terminal that runs in another space: the screen gets one more pane (a
//! guest, `Node::guest`) in the current tab's own layout. The terminal stays
//! in its space; closing the guest pane only closes this view. At most
//! `MAX_PANES` panes share one screen. The rules here are pure (no window);
//! `Model::split_guest` applies them to the layout.

use crate::layout::Axis;

pub const MAX_PANES: usize = 6;

/// Which way the new pane goes: "right" (default) or "down" like `pane.split`.
pub fn axis(word: Option<&str>) -> Result<Axis, String> {
    match word.unwrap_or("right") {
        "right" => Ok(Axis::Row),
        "down" | "bottom" => Ok(Axis::Column),
        other => Err(format!("direction is right or down, not {other:?}")),
    }
}

/// Why a terminal may not join a screen of `panes` panes that already shows `shown`.
pub fn refusal(panes: usize, shown: &[&str], terminal: &str) -> Option<String> {
    if terminal.is_empty() {
        return Some("no terminal to split with".into());
    }
    if shown.contains(&terminal) {
        return Some(format!("{terminal} is already on this screen"));
    }
    if panes >= MAX_PANES {
        return Some(format!("A screen holds at most {MAX_PANES} panes."));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn directions_follow_pane_split() {
        assert_eq!(axis(None), Ok(Axis::Row));
        assert_eq!(axis(Some("right")), Ok(Axis::Row));
        assert_eq!(axis(Some("down")), Ok(Axis::Column));
        assert!(axis(Some("left")).is_err());
    }

    #[test]
    fn a_screen_holds_six_panes_and_never_the_same_terminal_twice() {
        assert_eq!(refusal(1, &["t1"], "t2"), None);
        assert_eq!(refusal(5, &[], "t2"), None);
        assert!(refusal(6, &[], "t2").unwrap().contains("at most 6"));
        assert!(refusal(2, &["t1", "t2"], "t2").unwrap().contains("already"));
        assert!(refusal(2, &[], "").is_some());
    }
}
