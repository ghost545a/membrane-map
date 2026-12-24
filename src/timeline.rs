//! Timeline view: every discovery on one time axis, one lane per field.
//! Desktop gets a horizontally scrolling swimlane chart; phones get a simple
//! date-ordered list (switched by CSS only). Positions are laid out in a
//! 16 px grid and written in rem, so the chart grows with the reader's text size.

use web_sys::Element;

use crate::app::STATE;
use crate::data::{self, Field, Node, FIELDS};
use crate::dom::*;
use crate::drawer;

/// Pixels per year from 1850 on.
const PX: f64 = 9.0;
/// Where 1850 sits; years before it are squeezed in front of an axis break.
const X1850: f64 = 136.0;
const BREAK_X: f64 = 104.0;
/// Room after 2026 for the last labels.
const TAIL: f64 = 300.0;
const ROW_H: f64 = 32.0;
const GAP: f64 = 10.0;

fn x_of(year: u16) -> f64 {
    let y = f64::from(year);
    if y >= 1850.0 {
        X1850 + (y - 1850.0) * PX
    } else {
        // 1740–1850 compressed into the first ~90 px.
        14.0 + (y - 1740.0) * 0.75
    }
}

fn track_width() -> f64 {
    x_of(2026) + TAIL
}

/// Rough label width; errs on the wide side so pills never overlap.
fn est_width(n: &Node) -> f64 {
    let chars = n.year.chars().count() + n.title.chars().count() + 1;
    22.0 + chars as f64 * 6.9
}

pub fn render() -> Element {
    let s = el("section", "timeline");
    attr(&s, "id", "timeline");
    attr(&s, "aria-label", "Timeline of membrane science");
    attr(&s, "hidden", "");

    let lede = text_el("p", "tl-lede", "Every discovery in date order, coloured by field. Click any item to open it.");
    append(
        &lede,
        &text_el(
            "span",
            "tl-desk",
            " Each field has its own lane, so scroll sideways. The years before 1850 are squeezed together \
(only Nollet's 1748 experiment is there).",
        ),
    );
    append(&s, &lede);
    append(&s, &lanes());
    append(&s, &list());
    s
}

fn lanes() -> Element {
    let scroll = el("div", "tl-scroll");
    attr(&scroll, "tabindex", "0");
    attr(&scroll, "aria-label", "Timeline, scroll sideways");
    let w = track_width();
    let inner = el("div", "tl-inner");
    attr(&inner, "style", &format!("--tw:{}rem;--bx:{}rem", w / 16.0, BREAK_X / 16.0));

    // Axis
    let axis = el("div", "tl-lane tl-axis");
    attr(&axis, "aria-hidden", "true");
    append(&axis, &el("div", "tl-lanelabel"));
    let track = el("div", "tl-track");
    let t = text_el("span", "tl-tick major", "1748");
    attr(&t, "style", &format!("left:{}rem", x_of(1748) / 16.0));
    append(&track, &t);
    let mut y = 1850u16;
    while y <= 2020 {
        let major = y.is_multiple_of(50);
        let t = text_el("span", if major { "tl-tick major" } else { "tl-tick" }, &y.to_string());
        attr(&t, "style", &format!("left:{}rem", x_of(y) / 16.0));
        append(&track, &t);
        y += 10;
    }
    let t = text_el("span", "tl-tick major now", "2026");
    attr(&t, "style", &format!("left:{}rem", x_of(2026) / 16.0));
    append(&track, &t);
    append(&axis, &track);
    append(&inner, &axis);

    for f in FIELDS {
        append(&inner, &lane(f));
    }
    append(&scroll, &inner);
    scroll
}

fn lane(f: &'static Field) -> Element {
    let lane = el("div", "tl-lane");
    attr(&lane, "data-field", f.id);
    attr(&lane, "style", &format!("--h:{}", f.hue));

    let label = el("div", "tl-lanelabel");
    let b = text_el("button", "tl-field", f.title);
    attr(&b, "type", "button");
    let fid = f.id;
    on(&b, "click", move |_| drawer::go(fid));
    append(&label, &b);
    append(&lane, &label);

    let track = el("div", "tl-track");
    let mut nodes: Vec<&'static Node> = f.nodes.iter().collect();
    nodes.sort_by_key(|n| n.y);
    // Greedy packing: each item goes in the first row where it fits.
    let mut row_ends: Vec<f64> = Vec::new();
    for n in nodes {
        let x = x_of(n.y);
        let w = est_width(n);
        let row = match row_ends.iter().position(|&end| end + GAP <= x) {
            Some(r) => r,
            None => {
                row_ends.push(f64::MIN);
                row_ends.len() - 1
            }
        };
        row_ends[row] = x + w;
        let item = item_button(n, "tl-item");
        attr(
            &item,
            "style",
            &format!("left:{}rem;top:{}rem", x / 16.0, (8.0 + row as f64 * ROW_H) / 16.0),
        );
        append(&track, &item);
    }
    let rows = row_ends.len().max(1) as f64;
    attr(&track, "style", &format!("height:{}rem", (rows * ROW_H + 12.0) / 16.0));
    append(&lane, &track);
    STATE.with(|s| s.borrow_mut().lanes.push(lane.clone()));
    lane
}

fn item_button(n: &'static Node, class: &str) -> Element {
    let mut cls = class.to_string();
    if n.landmark {
        cls.push_str(" landmark");
    }
    if n.recent {
        cls.push_str(" recent");
    }
    let b = el("button", &cls);
    attr(&b, "type", "button");
    attr(&b, "data-tl", n.id);
    append(&b, &text_el("span", "tl-year", n.year));
    append(&b, &text_el("span", "tl-title", n.title));
    if n.landmark {
        let s = text_el("span", "tl-star", "★");
        attr(&s, "aria-label", "landmark");
        append(&b, &s);
    }
    let id = n.id;
    on(&b, "click", move |_| drawer::go(id));
    STATE.with(|s| s.borrow_mut().tl_items.push((n.id, b.clone())));
    b
}

/// Phone version: one date-ordered list.
fn list() -> Element {
    let ol = el("ol", "tl-list");
    let mut all: Vec<(&'static Field, &'static Node)> = data::all_nodes().collect();
    all.sort_by_key(|(_, n)| n.y);
    for (f, n) in all {
        let li = el("li", "");
        attr(&li, "style", &format!("--h:{}", f.hue));
        let b = item_button(n, "tl-li");
        append(&b, &text_el("span", "tl-lfield", f.title));
        append(&li, &b);
        append(&ol, &li);
    }
    ol
}

