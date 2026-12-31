//! HATTR: dragging a tab onto another tab's content. Pure functions, so the
//! hit testing and the pane limit are tested without a window.
//!
//! Only the right half and the bottom half of a view accept a drop: the
//! dropped tab becomes a split to the right of, or below, what is there.

use crate::layout::Edge;

/// Panes on one screen (one tab) at most.
pub const MAX_PANES: usize = 6;

/// The edge a drop at `(x, y)` inside a view of `w` by `h` makes, or None
/// (left or top half, or outside). In the bottom-right quarter the nearer
/// edge wins, and a tie is the right.
pub fn zone(x: f32, y: f32, w: f32, h: f32) -> Option<Edge> {
    if w <= 0.0 || h <= 0.0 || x < 0.0 || y < 0.0 || x > w || y > h {
        return None;
    }
    let (right, below) = (x >= w / 2.0, y >= h / 2.0);
    match (right, below) {
        (true, true) => Some(if w - x <= h - y { Edge::Right } else { Edge::Bottom }),
        (true, false) => Some(Edge::Right),
        (false, true) => Some(Edge::Bottom),
        (false, false) => None,
    }
}

/// The part of a `w` by `h` view to tint while that edge is the drop:
/// `(x, y, width, height)`.
pub fn highlight(edge: Edge, w: f32, h: f32) -> (f32, f32, f32, f32) {
    match edge {
        Edge::Right | Edge::Left => (w / 2.0, 0.0, w / 2.0, h),
        Edge::Bottom | Edge::Top => (0.0, h / 2.0, w, h / 2.0),
    }
}

/// Whether two tabs' panes fit on one screen.
pub fn fits(target_panes: usize, dropped_panes: usize) -> Result<(), String> {
    if target_panes + dropped_panes > MAX_PANES {
        return Err(format!("at most {MAX_PANES} panes on a screen ({target_panes} here + {dropped_panes} dropped)"));
    }
    Ok(())
}

/// HATTR: a tab press only becomes a drop when the pointer moved and is over a pane;
/// every other release must reach the tab bar untouched (select, reorder), as before.
pub fn takes_release(moving: bool, over_pane: bool) -> bool {
    moving && over_pane
}

/// The layer blocks the pointer from what is behind it only while a drop is armed
/// over a pane, so dragging along the tab bar keeps reordering tabs.
pub fn occludes(moving: bool, over_pane: bool) -> bool {
    moving && over_pane
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_right_and_bottom_halves_take_a_drop() {
        assert_eq!(zone(10.0, 10.0, 100.0, 80.0), None);
        assert_eq!(zone(10.0, 70.0, 100.0, 80.0), Some(Edge::Bottom));
        assert_eq!(zone(90.0, 10.0, 100.0, 80.0), Some(Edge::Right));
        assert_eq!(zone(50.0, 10.0, 100.0, 80.0), Some(Edge::Right), "the middle line is the right half");
        assert_eq!(zone(10.0, 40.0, 100.0, 80.0), Some(Edge::Bottom));
    }

    #[test]
    fn the_nearer_edge_wins_in_the_corner() {
        // 100 x 100: 95,60 is 5 from the right and 40 from the bottom.
        assert_eq!(zone(95.0, 60.0, 100.0, 100.0), Some(Edge::Right));
        assert_eq!(zone(60.0, 95.0, 100.0, 100.0), Some(Edge::Bottom));
        assert_eq!(zone(75.0, 75.0, 100.0, 100.0), Some(Edge::Right), "a tie goes right");
    }

    #[test]
    fn outside_or_empty_views_take_nothing() {
        assert_eq!(zone(-1.0, 5.0, 100.0, 100.0), None);
        assert_eq!(zone(101.0, 5.0, 100.0, 100.0), None);
        assert_eq!(zone(5.0, 101.0, 100.0, 100.0), None);
        assert_eq!(zone(0.0, 0.0, 0.0, 0.0), None);
    }

    #[test]
    fn highlights_cover_the_half_that_would_open() {
        assert_eq!(highlight(Edge::Right, 100.0, 80.0), (50.0, 0.0, 50.0, 80.0));
        assert_eq!(highlight(Edge::Bottom, 100.0, 80.0), (0.0, 40.0, 100.0, 40.0));
    }

    #[test]
    fn six_panes_fit_and_a_seventh_does_not() {
        assert!(fits(5, 1).is_ok());
        assert!(fits(3, 3).is_ok());
        assert!(fits(1, 1).is_ok());
        assert!(fits(6, 1).unwrap_err().contains("at most 6"));
        assert!(fits(4, 3).is_err());
    }

    #[test]
    fn a_press_that_never_becomes_a_drop_falls_through_to_the_tab_bar() {
        // plain click, no movement
        assert!(!takes_release(false, false));
        assert!(!takes_release(false, true));
        // moved along the tab bar (reorder) or anywhere that is not a pane
        assert!(!takes_release(true, false));
        // only a moved press over a pane is a drop
        assert!(takes_release(true, true));
    }

    #[test]
    fn the_layer_never_blocks_the_tab_bar() {
        assert!(!occludes(false, false));
        assert!(!occludes(true, false));
        assert!(!occludes(false, true));
        assert!(occludes(true, true));
    }
}
