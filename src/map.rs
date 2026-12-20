//! The roadmap itself: a central spine of fields with discoveries branching
//! left and right, plus the SVG connectors drawn between them.

use std::cell::Cell;

use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{DomRect, Element, ResizeObserver};

use crate::app::STATE;
use crate::data::{Field, Node, FIELDS, ROOT_TITLE};
use crate::dom::*;
use crate::drawer;

thread_local! {
    static WIRES_PENDING: Cell<bool> = const { Cell::new(false) };
}

pub fn render() -> Element {
    let map = el("section", "map");
    attr(&map, "id", "map");
    attr(&map, "aria-label", "Mind map of membrane science");

    let wires = svg("svg");
    attr(&wires, "class", "wires");
    attr(&wires, "id", "wires");
    attr(&wires, "aria-hidden", "true");
    append(&map, &wires);

    let root = el("button", "root-node");
    attr(&root, "type", "button");
    attr(&root, "id", "root-node");
    append(&root, &text_el("span", "root-kicker", "Start here"));
    append(&root, &text_el("span", "root-title", ROOT_TITLE));
    on(&root, "click", |_| drawer::go("about"));
    append(&map, &root);

    for (i, f) in FIELDS.iter().enumerate() {
        append(&map, &row(i, f));
    }
    map
}

fn row(index: usize, f: &'static Field) -> Element {
    let row = el("div", "row");
    attr(&row, "data-field", f.id);
    attr(&row, "style", &format!("--h:{}", f.hue));

    let left = el("div", "side left");
    let right = el("div", "side right");

    let center = el("div", "center");
    let fnode = el("button", "field-node");
    attr(&fnode, "type", "button");
    attr(&fnode, "data-id", f.id);
    append(&fnode, &text_el("span", "field-num", &format!("{:02}", index + 1)));
    append(&fnode, &text_el("span", "field-title", f.title));
    append(&fnode, &text_el("span", "field-tag", f.tagline));
    let id = f.id;
    on(&fnode, "click", move |_| drawer::go(id));
    append(&center, &fnode);

    let exp = text_el("button", "expander", &format!("{} discoveries", f.nodes.len()));
    attr(&exp, "type", "button");
    attr(&exp, "aria-expanded", "true");
    let row_c = row.clone();
    on(&exp, "click", move |e| {
        let collapsed = row_c.class_list().contains("collapsed");
        set_collapsed(&row_c, !collapsed);
        let _ = e;
    });
    append(&center, &exp);

    for (i, n) in f.nodes.iter().enumerate() {
        let b = node_button(n);
        attr(&b, "style", &format!("order:{}", i + 1));
        // Alternate left / right so each branch reads as a fan around the spine.
        append(if i % 2 == 0 { &left } else { &right }, &b);
        STATE.with(|s| s.borrow_mut().nodes.push((n.id, b)));
    }

    append(&row, &left);
    append(&row, &center);
    append(&row, &right);
    STATE.with(|s| s.borrow_mut().rows.push((f.id, row.clone())));
    row
}

fn node_button(n: &'static Node) -> Element {
    let mut cls = String::from("node");
    if n.landmark {
        cls.push_str(" landmark");
    }
    if n.recent {
        cls.push_str(" recent");
    }
    if n.red {
        cls.push_str(" red");
    }
    let b = el("button", &cls);
    attr(&b, "type", "button");
    attr(&b, "data-id", n.id);
    let top = el("span", "node-top");
    append(&top, &text_el("span", "node-year", n.year));
    if n.landmark {
        let s = text_el("span", "badge star", "★");
        attr(&s, "title", "Landmark discovery");
        append(&top, &s);
    }
    if n.recent {
        append(&top, &text_el("span", "badge new", "New"));
    }
    if n.red {
        append(&top, &text_el("span", "badge redb", "RED"));
    }
    append(&b, &top);
    append(&b, &text_el("span", "node-title", n.title));
    let id = n.id;
    on(&b, "click", move |_| drawer::go(id));
    b
}

fn set_collapsed(row: &Element, collapsed: bool) {
    toggle_class(row, "collapsed", collapsed);
    if let Ok(Some(exp)) = row.query_selector(".expander") {
        attr(&exp, "aria-expanded", if collapsed { "false" } else { "true" });
    }
    schedule_wires();
}

pub fn set_all_collapsed(collapsed: bool) {
    STATE.with(|s| {
        for (_, row) in &s.borrow().rows {
            set_collapsed(row, collapsed);
        }
    });
}

/// Expand the branch that contains `id` (used when a deep link opens a node).
pub fn reveal(field_id: &str) {
    STATE.with(|s| {
        for (fid, row) in &s.borrow().rows {
            if *fid == field_id {
                set_collapsed(row, false);
            }
        }
    });
}

pub fn is_phone() -> bool {
    window()
        .match_media("(max-width: 767px)")
        .ok()
        .flatten()
        .map(|m| m.matches())
        .unwrap_or(false)
}

pub fn install_wire_redraw() {
    // Phones start with branches folded so the spine is scannable.
    if is_phone() {
        set_all_collapsed(true);
        if let Some(f) = by_id("fold") {
            f.set_text_content(Some("Expand all"));
        }
    }
    let cb = Closure::<dyn FnMut(JsValue)>::new(|_| schedule_wires());
    if let (Ok(ro), Some(map)) = (ResizeObserver::new(cb.as_ref().unchecked_ref()), by_id("map")) {
        ro.observe(&map);
    }
    cb.forget();
    on(&window(), "resize", |_| schedule_wires());
    schedule_wires();
}

/// Coalesce redraw requests into one per animation frame.
pub fn schedule_wires() {
    if WIRES_PENDING.with(|p| p.replace(true)) {
        return;
    }
    next_frame(|| {
        WIRES_PENDING.with(|p| p.set(false));
        draw_wires();
    });
}

fn visible(e: &Element) -> Option<DomRect> {
    let r = e.get_bounding_client_rect();
    if r.width() == 0.0 && r.height() == 0.0 {
        None
    } else {
        Some(r)
    }
}

fn draw_wires() {
    let (Some(map), Some(wires)) = (by_id("map"), by_id("wires")) else { return };
    let m = map.get_bounding_client_rect();
    let w = m.width();
    let h = f64::from(html(&map).offset_height());
    attr(&wires, "width", &format!("{w}"));
    attr(&wires, "height", &format!("{h}"));
    attr(&wires, "viewBox", &format!("0 0 {w} {h}"));
    wires.set_inner_html("");

    let phone = is_phone();
    let ox = m.left();
    let oy = m.top();

    // Spine: root → each visible field node.
    let mut prev: Option<(f64, f64)> = by_id("root-node")
        .and_then(|r| visible(&r))
        .map(|r| (spine_x(&r, phone) - ox, r.bottom() - oy));

    STATE.with(|s| {
        for (_, row) in &s.borrow().rows {
            if row.class_list().contains("is-hidden") {
                continue;
            }
            let Ok(Some(fnode)) = row.query_selector(".field-node") else { continue };
            let Some(fr) = visible(&fnode) else { continue };
            let fx = spine_x(&fr, phone) - ox;
            if let Some((px, py)) = prev {
                path(&wires, &format!("M{px},{py} L{fx},{}", fr.top() - oy), "spine");
            }
            let collapsed = row.class_list().contains("collapsed") && !map.class_list().contains("filtering");
            let anchor_y = row_bottom_anchor(row, &fr) - oy;
            prev = Some((fx, anchor_y));

            if collapsed {
                continue;
            }
            let Ok(list) = row.query_selector_all(".node:not(.is-hidden)") else { continue };
            for i in 0..list.length() {
                let Some(n) = list.item(i).and_then(|n| n.dyn_into::<Element>().ok()) else { continue };
                let Some(nr) = visible(&n) else { continue };
                let cls = if n.class_list().contains("landmark") { "twig strong" } else { "twig" };
                let ny = nr.top() + nr.height() / 2.0 - oy;
                if phone || (nr.left() < fr.right() && nr.right() > fr.left()) {
                    // Stacked under the field: elbow down the left gutter.
                    let x0 = fr.left() + 1.125 * rem() - ox;
                    let y0 = anchor_y;
                    let x1 = nr.left() - ox;
                    path(&wires, &format!("M{x0},{y0} L{x0},{} Q{x0},{ny} {},{ny} L{x1},{ny}", ny - 10.0, x0 + 10.0), cls);
                } else if nr.right() <= fr.left() {
                    let x0 = fr.left() - ox;
                    let y0 = fr.top() + fr.height() / 2.0 - oy;
                    let x1 = nr.right() - ox;
                    let mx = (x0 + x1) / 2.0;
                    path(&wires, &format!("M{x0},{y0} C{mx},{y0} {mx},{ny} {x1},{ny}"), cls);
                } else {
                    let x0 = fr.right() - ox;
                    let y0 = fr.top() + fr.height() / 2.0 - oy;
                    let x1 = nr.left() - ox;
                    let mx = (x0 + x1) / 2.0;
                    path(&wires, &format!("M{x0},{y0} C{mx},{y0} {mx},{ny} {x1},{ny}"), cls);
                }
            }
        }
    });
}

fn spine_x(r: &DomRect, phone: bool) -> f64 {
    if phone {
        r.left() + 1.125 * rem()
    } else {
        r.left() + r.width() / 2.0
    }
}

/// Where the spine leaves a row: below the expander chip if it is visible.
fn row_bottom_anchor(row: &Element, fr: &DomRect) -> f64 {
    row.query_selector(".expander")
        .ok()
        .flatten()
        .and_then(|e| visible(&e))
        .map(|r| r.bottom())
        .unwrap_or(fr.bottom())
}

fn path(svg_root: &Element, d: &str, class: &str) {
    let p = svg("path");
    attr(&p, "d", d);
    attr(&p, "class", class);
    append(svg_root, &p);
}
