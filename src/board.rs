//! HATTR: the board. A movable window of live terminal tiles, each a view of a
//! terminal that keeps living in its own space (nothing moves, nothing is
//! killed; taking a tile off the board only closes the view). The layout is
//! rows of tiles, at most `MAX_TILES` in all, and is kept with the window so
//! it comes back after a restart.

use serde_json::{Value, json};

pub const MAX_TILES: usize = 6;
/// The window's name: opening it again replaces it, in its place.
pub const KEY: &str = "board";

pub type Rows = Vec<Vec<String>>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dir {
    Right,
    Down,
}

impl Dir {
    pub fn parse(word: Option<&str>) -> Result<Dir, String> {
        match word.unwrap_or("right") {
            "right" => Ok(Dir::Right),
            "down" | "bottom" => Ok(Dir::Down),
            other => Err(format!("direction is right or down, not {other:?}")),
        }
    }
}

pub fn count(rows: &Rows) -> usize {
    rows.iter().map(Vec::len).sum()
}

/// A terminal joins the board: right of the last tile, or on a new row below.
pub fn add(rows: &Rows, terminal: &str, dir: Dir) -> Result<Rows, String> {
    if terminal.is_empty() {
        return Err("no terminal to put on the board".into());
    }
    if rows.iter().flatten().any(|t| t == terminal) {
        return Err(format!("{terminal} is already on the board"));
    }
    if count(rows) >= MAX_TILES {
        return Err(format!("The board holds at most {MAX_TILES} terminals."));
    }
    let mut next = rows.clone();
    match (dir, next.last_mut()) {
        (Dir::Right, Some(last)) => last.push(terminal.to_owned()),
        _ => next.push(vec![terminal.to_owned()]),
    }
    Ok(next)
}

/// A terminal leaves the board (its view closes; the terminal runs on).
pub fn remove(rows: &Rows, terminal: &str) -> Rows {
    rows.iter().map(|r| r.iter().filter(|t| *t != terminal).cloned().collect::<Vec<_>>()).filter(|r| !r.is_empty()).collect()
}

/// The window's share of the screen for this many rows and columns.
pub fn share(rows: &Rows) -> (f64, f64) {
    let cols = rows.iter().map(Vec::len).max().unwrap_or(1) as f64;
    let n = rows.len().max(1) as f64;
    ((0.34 * cols).clamp(0.4, 0.92), (0.3 * n + 0.1).clamp(0.4, 0.92))
}

/// The overlay spec for the board window: a column of rows, a tile being a
/// title bar over the terminal. `board` keeps the rows for the next change.
pub fn spec(rows: &Rows) -> Value {
    let tile = |t: &str| json!({
        "type": "column",
        "children": [
            { "type": "block", "size": { "px": 26 }, "content": { "mod": "board", "props": { "terminal": t } } },
            { "type": "block", "content": { "terminal": t } },
        ],
    });
    let row = |r: &Vec<String>| json!({ "type": "row", "children": r.iter().map(|t| tile(t)).collect::<Vec<_>>() });
    let (width, height) = share(rows);
    json!({
        "kind": "window", "key": KEY, "keep": true, "width": width, "height": height,
        "layout": { "type": "column", "children": rows.iter().map(row).collect::<Vec<_>>() },
        "board": rows,
    })
}

/// The rows a kept spec holds.
pub fn rows_of(spec: &Value) -> Rows {
    spec.get("board").and_then(|b| serde_json::from_value(b.clone()).ok()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows(r: &[&[&str]]) -> Rows {
        r.iter().map(|row| row.iter().map(|t| t.to_string()).collect()).collect()
    }

    #[test]
    fn tiles_join_right_or_below_and_never_twice() {
        let one = add(&vec![], "t1", Dir::Right).unwrap();
        assert_eq!(one, rows(&[&["t1"]]));
        let two = add(&one, "t2", Dir::Right).unwrap();
        assert_eq!(two, rows(&[&["t1", "t2"]]));
        let three = add(&two, "t3", Dir::Down).unwrap();
        assert_eq!(three, rows(&[&["t1", "t2"], &["t3"]]));
        assert_eq!(add(&three, "t4", Dir::Right).unwrap(), rows(&[&["t1", "t2"], &["t3", "t4"]]));
        assert!(add(&three, "t2", Dir::Right).unwrap_err().contains("already"));
        assert!(add(&three, "", Dir::Right).is_err());
    }

    #[test]
    fn the_board_holds_six_and_a_refusal_changes_nothing() {
        let mut r: Rows = vec![];
        for i in 1..=MAX_TILES {
            r = add(&r, &format!("t{i}"), if i % 2 == 0 { Dir::Down } else { Dir::Right }).unwrap();
        }
        assert_eq!(count(&r), 6);
        let before = r.clone();
        assert!(add(&r, "t7", Dir::Right).unwrap_err().contains("at most 6"));
        assert_eq!(r, before);
    }

    #[test]
    fn removing_a_tile_drops_empty_rows_and_only_that_tile() {
        let r = rows(&[&["a", "b"], &["c"]]);
        assert_eq!(remove(&r, "c"), rows(&[&["a", "b"]]));
        assert_eq!(remove(&r, "a"), rows(&[&["b"], &["c"]]));
        assert_eq!(remove(&r, "zz"), r);
        assert!(remove(&rows(&[&["a"]]), "a").is_empty());
    }

    #[test]
    fn the_spec_has_a_title_bar_and_a_terminal_per_tile_and_round_trips() {
        let r = rows(&[&["t1", "t2"], &["t3"]]);
        let s = spec(&r);
        assert_eq!(s["kind"], "window");
        assert_eq!(s["keep"], true);
        assert_eq!(s["key"], KEY);
        let layout = serde_json::to_string(&s["layout"]).unwrap();
        for t in ["t1", "t2", "t3"] {
            assert!(layout.contains(&format!("{{\"terminal\":\"{t}\"}}")), "{t}");
            assert!(layout.contains(&format!("\"props\":{{\"terminal\":\"{t}\"}}")), "{t}");
        }
        assert_eq!(rows_of(&s), r);
        // The layout parses as the app's own node tree.
        serde_json::from_value::<crate::layout::Node>(s["layout"].clone()).unwrap();
        assert!(rows_of(&json!({})).is_empty());
    }

    #[test]
    fn the_window_grows_with_its_tiles_within_the_screen() {
        let (w1, h1) = share(&rows(&[&["a"]]));
        let (w3, h3) = share(&rows(&[&["a", "b", "c"], &["d"], &["e"]]));
        assert!(w3 > w1 && h3 > h1);
        assert!(w3 <= 0.92 && h3 <= 0.92);
        assert_eq!(Dir::parse(None), Ok(Dir::Right));
        assert_eq!(Dir::parse(Some("down")), Ok(Dir::Down));
        assert!(Dir::parse(Some("left")).is_err());
    }
}
