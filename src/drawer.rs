//! The detail drawer (side panel on desktop, bottom sheet on phones) and the
//! `#id` hash routing that opens it.

use std::cell::RefCell;

use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{Element, ScrollIntoViewOptions, ScrollLogicalPosition};

use crate::data::{self, Field, Node, ROOT_TEXT, ROOT_TITLE};
use crate::dom::*;
use crate::diagrams;
use crate::map;
use crate::photos::{self, Photo};

thread_local! {
    /// Element that had focus before the drawer opened, to restore on close.
    static RETURN_FOCUS: RefCell<Option<Element>> = const { RefCell::new(None) };
}

pub fn render() -> Element {
    let backdrop = el("div", "backdrop");
    attr(&backdrop, "id", "backdrop");
    on(&backdrop, "click", |_| close());

    let d = el("aside", "drawer");
    attr(&d, "id", "drawer");
    attr(&d, "role", "dialog");
    attr(&d, "aria-modal", "false");
    attr(&d, "aria-labelledby", "drawer-title");
    attr(&d, "aria-hidden", "true");
    attr(&d, "tabindex", "-1");

    let grip = el("div", "sheet-grip");
    attr(&grip, "aria-hidden", "true");
    append(&d, &grip);

    let close_b = text_el("button", "drawer-close", "×");
    attr(&close_b, "type", "button");
    attr(&close_b, "aria-label", "Close details");
    on(&close_b, "click", |_| close());
    append(&d, &close_b);

    let body = el("div", "drawer-body");
    attr(&body, "id", "drawer-body");
    append(&d, &body);

    // Both live in a wrapper so they can be appended to <body> together.
    let wrap = el("div", "drawer-wrap");
    append(&wrap, &backdrop);
    append(&wrap, &d);
    wrap
}

/// Navigate to a node: updates the hash, which opens the drawer.
pub fn go(id: &str) {
    if let Some(a) = document().active_element() {
        RETURN_FOCUS.with(|r| *r.borrow_mut() = Some(a));
    }
    let loc = window().location();
    if loc.hash().unwrap_or_default().trim_start_matches('#') == id {
        open(id);
    } else {
        let _ = loc.set_hash(id);
    }
}

pub fn install_routing() {
    crate::sheet::install();
    on(&window(), "hashchange", |_| route());
    route();
}

fn route() {
    let hash = window().location().hash().unwrap_or_default();
    let id = hash.trim_start_matches('#');
    if id.is_empty() {
        hide();
    } else {
        open(id);
    }
}

fn open(id: &str) {
    // Plain in-page anchors (e.g. #highlights) are not map nodes: just close.
    if id != "about" && data::find(id).is_none() {
        hide();
        return;
    }
    let Some(body) = by_id("drawer-body") else { return };
    body.set_inner_html("");
    let _ = body.remove_attribute("style");

    if id == "about" {
        fill_about(&body);
    } else {
        let Some(found) = data::find(id) else { return };
        match found.node {
            Some(n) => fill_node(&body, found.field, n),
            None => fill_field(&body, found.field),
        }
        map::reveal(found.field.id);
    }

    mark_active(id);
    let (Some(d), Some(bd)) = (by_id("drawer"), by_id("backdrop")) else { return };
    crate::sheet::clear(&d, &bd);
    toggle_class(&d, "open", true);
    toggle_class(&bd, "open", true);
    if let Some(b) = document().body() {
        toggle_class(&b, "drawer-open", true);
    }
    attr(&d, "aria-hidden", "false");
    d.set_scroll_top(0);
    let _ = html(&d).focus();

    // Bring the node into view behind the drawer (in whichever view is showing).
    if let Some(target) = visible_item(id) {
        let opts = ScrollIntoViewOptions::new();
        opts.set_behavior(scroll_behavior());
        opts.set_block(ScrollLogicalPosition::Center);
        opts.set_inline(ScrollLogicalPosition::Center);
        next_frame(move || target.scroll_into_view_with_scroll_into_view_options(&opts));
    }
}

pub fn close() {
    let loc = window().location();
    if !loc.hash().unwrap_or_default().is_empty() {
        let path = format!("{}{}", loc.pathname().unwrap_or_default(), loc.search().unwrap_or_default());
        if let Ok(h) = window().history() {
            let _ = h.replace_state_with_url(&JsValue::NULL, "", Some(&path));
        }
    }
    hide();
    RETURN_FOCUS.with(|r| {
        if let Some(e) = r.borrow_mut().take() {
            if let Ok(h) = e.dyn_into::<web_sys::HtmlElement>() {
                let _ = h.focus();
            }
        }
    });
}

fn hide() {
    if let (Some(d), Some(bd)) = (by_id("drawer"), by_id("backdrop")) {
        crate::sheet::clear(&d, &bd);
        toggle_class(&d, "open", false);
        toggle_class(&bd, "open", false);
        if let Some(body) = document().body() {
            toggle_class(&body, "drawer-open", false);
        }
        attr(&d, "aria-hidden", "true");
    }
    mark_active("");
}

/// The map box or timeline item for `id` that is actually on screen.
fn visible_item(id: &str) -> Option<Element> {
    let sel = format!("[data-id=\"{id}\"], [data-tl=\"{id}\"]");
    let list = document().query_selector_all(&sel).ok()?;
    (0..list.length())
        .filter_map(|i| list.item(i).and_then(|n| n.dyn_into::<Element>().ok()))
        .find(|e| html(e).offset_parent().is_some())
}

fn mark_active(id: &str) {
    if let Ok(list) = document().query_selector_all(".is-active") {
        for i in 0..list.length() {
            if let Some(e) = list.item(i).and_then(|n| n.dyn_into::<Element>().ok()) {
                toggle_class(&e, "is-active", false);
            }
        }
    }
    if !id.is_empty() {
        if let Ok(list) = document().query_selector_all(&format!("[data-id=\"{id}\"], [data-tl=\"{id}\"]")) {
            for i in 0..list.length() {
                if let Some(e) = list.item(i).and_then(|n| n.dyn_into::<Element>().ok()) {
                    toggle_class(&e, "is-active", true);
                }
            }
        }
    }
}

// ── Drawer content ─────────────────────────────────────────────────────

fn heading(body: &Element, kicker: &str, title: &str) {
    append(body, &text_el("p", "d-kicker", kicker));
    let h = text_el("h2", "d-title", title);
    attr(&h, "id", "drawer-title");
    append(body, &h);
}

fn fill_about(body: &Element) {
    heading(body, "The root of the map", ROOT_TITLE);
    append(body, &text_el("p", "d-text", ROOT_TEXT));
    append(body, &text_el("h3", "d-sub", "The ten branches"));
    let list = el("ol", "d-list");
    for f in data::FIELDS {
        let li = el("li", "");
        append(&li, &link_button(f.id, f.title, &format!("{} discoveries", f.nodes.len())));
        append(&list, &li);
    }
    append(body, &list);
    append(
        body,
        &text_el(
            "p",
            "d-note",
            "How to read it: big boxes on the spine are fields, small boxes are discoveries. ★ marks a landmark, \
'New' marks work from 2020 onwards, and 'RED' marks work tied to my reverse-electrodialysis project.",
        ),
    );
}

fn fill_field(body: &Element, f: &'static Field) {
    let idx = data::FIELDS.iter().position(|x| x.id == f.id).unwrap_or(0);
    heading(body, &format!("Field {:02} of {:02}", idx + 1, data::FIELDS.len()), f.title);
    attr(body, "style", &format!("--h:{}", f.hue));
    append(body, &text_el("p", "d-text", f.overview));

    if let Some(dg) = diagrams::for_field(f.id) {
        let fig = el("figure", "d-fig dg-fig");
        let holder = el("div", "dg-holder");
        holder.set_inner_html(&dg.svg());
        append(&fig, &holder);
        let cap = el("figcaption", "");
        append(&cap, &text_el("span", "d-fig-cap", dg.caption));
        append(&cap, &text_el("span", "d-fig-credit", "Simplified schematic, not to scale · drawn for this site"));
        append(&fig, &cap);
        append(body, &fig);
    }
    if f.id == "pressure" {
        let b = text_el("button", "d-link d-jump", "See the pore-size chart: what each membrane holds back ↓");
        attr(&b, "type", "button");
        on(&b, "click", |_| {
            close();
            if let Some(t) = by_id("pore-sizes") {
                let opts = ScrollIntoViewOptions::new();
                opts.set_behavior(scroll_behavior());
                opts.set_block(ScrollLogicalPosition::Start);
                t.scroll_into_view_with_scroll_into_view_options(&opts);
            }
        });
        append(body, &b);
    }

    let facts = el("dl", "d-facts");
    for (k, v) in [("Driving force", f.driving_force), ("Where it is used", f.applications)] {
        append(&facts, &text_el("dt", "", k));
        append(&facts, &text_el("dd", "", v));
    }
    append(body, &facts);

    if !f.numbers.is_empty() {
        append(body, &text_el("h3", "d-sub", "Key numbers"));
        let nums = el("dl", "d-nums");
        for n in f.numbers {
            let row = el("div", "d-num");
            append(&row, &text_el("dt", "", n.label));
            let dd = text_el("dd", "", n.value);
            let src = text_el("span", "d-num-src", "Source: ");
            append(&src, &ext_link(n.source, n.url));
            append(&dd, &src);
            append(&row, &dd);
            append(&nums, &row);
        }
        append(body, &nums);
    }

    append(body, &text_el("h3", "d-sub", &format!("{} discoveries in this field", f.nodes.len())));
    let list = el("ol", "d-list");
    for n in f.nodes {
        let li = el("li", "");
        let mut extra = n.year.to_string();
        if n.landmark {
            extra.push_str(" · ★ landmark");
        }
        if n.recent {
            extra.push_str(" · new");
        }
        append(&li, &link_button(n.id, n.title, &extra));
        append(&list, &li);
    }
    append(body, &list);
    nav(body, idx_prev(idx).map(|i| (data::FIELDS[i].id, data::FIELDS[i].title)),
        data::FIELDS.get(idx + 1).map(|x| (x.id, x.title)));
}

fn idx_prev(i: usize) -> Option<usize> {
    i.checked_sub(1)
}

fn fill_node(body: &Element, f: &'static Field, n: &'static Node) {
    attr(body, "style", &format!("--h:{}", f.hue));
    heading(body, f.title, n.title);

    let meta = el("p", "d-meta");
    append(&meta, &text_el("span", "d-year", n.year));
    if !n.people.is_empty() {
        append(&meta, &text_el("span", "d-people", n.people));
    }
    append(body, &meta);

    if n.landmark || n.recent || n.red {
        let badges = el("p", "d-badges");
        if n.landmark {
            append(&badges, &text_el("span", "badge star wide", "★ Landmark discovery"));
        }
        if n.recent {
            append(&badges, &text_el("span", "badge new wide", "Recent breakthrough"));
        }
        if n.red {
            append(&badges, &text_el("span", "badge redb wide", "Linked to my RED project"));
        }
        append(body, &badges);
    }

    if let Some(ph) = photos::for_node(n.id) {
        append(body, &figure(ph));
    }

    append(body, &text_el("p", "d-text", n.summary));

    if !n.why.is_empty() {
        let why = el("div", "d-why");
        append(&why, &text_el("h3", "", "Why it matters"));
        append(&why, &text_el("p", "", n.why));
        append(body, &why);
    }

    if n.red {
        let p = el("p", "d-red");
        p.set_text_content(Some("This is part of the science behind my project on membrane diffusion and reverse electrodialysis (RED)."));
        append(body, &p);
    }

    append(body, &sources(n));

    let i = f.nodes.iter().position(|x| x.id == n.id).unwrap_or(0);
    nav(
        body,
        idx_prev(i).map(|j| (f.nodes[j].id, f.nodes[j].title)),
        f.nodes.get(i + 1).map(|x| (x.id, x.title)),
    );
    let up = link_button(f.id, &format!("All of {}", f.title), "field overview");
    toggle_class(&up, "d-up", true);
    append(body, &up);
}

fn nav(body: &Element, prev: Option<(&'static str, &'static str)>, next: Option<(&'static str, &'static str)>) {
    let n = el("div", "d-nav");
    if let Some((id, t)) = prev {
        append(&n, &link_button(id, &format!("← {t}"), ""));
    } else {
        append(&n, &el("span", ""));
    }
    if let Some((id, t)) = next {
        let b = link_button(id, &format!("{t} →"), "");
        toggle_class(&b, "next", true);
        append(&n, &b);
    }
    append(body, &n);
}

fn link_button(id: &'static str, title: &str, sub: &str) -> Element {
    let b = el("button", "d-link");
    attr(&b, "type", "button");
    append(&b, &text_el("span", "d-link-title", title));
    if !sub.is_empty() {
        append(&b, &text_el("span", "d-link-sub", sub));
    }
    on(&b, "click", move |_| go(id));
    b
}

fn ext_link(label: &str, href: &str) -> Element {
    let a = text_el("a", "", label);
    attr(&a, "href", href);
    attr(&a, "target", "_blank");
    attr(&a, "rel", "noopener");
    a
}

/// The paper (with DOI link) or named source, plus any further sources.
pub fn sources(n: &Node) -> Element {
    let box_ = el("div", "d-sources");
    append(&box_, &text_el("h3", "", if n.doi.is_empty() { "Source" } else { "Paper" }));
    append(&box_, &text_el("p", "d-cite", n.cite));
    if !n.doi.is_empty() {
        let p = el("p", "d-doi");
        append(&p, &text_el("span", "", "DOI: "));
        append(&p, &ext_link(n.doi, &format!("https://doi.org/{}", n.doi)));
        append(&box_, &p);
    } else {
        append(&box_, &text_el("p", "d-nodoi", "No DOI: this source is not a journal paper."));
    }
    if !n.more.is_empty() {
        append(&box_, &text_el("p", "d-more-h", "Further sources"));
        let ul = el("ul", "d-more");
        for (label, url) in n.more {
            let li = el("li", "");
            append(&li, &ext_link(label, url));
            append(&ul, &li);
        }
        append(&box_, &ul);
    }
    box_
}

fn figure(ph: &Photo) -> Element {
    let fig = el("figure", if ph.diagram { "d-fig diagram" } else { "d-fig" });
    let img = el("img", "");
    attr(&img, "src", ph.src);
    attr(&img, "alt", ph.caption);
    attr(&img, "width", &ph.w.to_string());
    attr(&img, "height", &ph.h.to_string());
    attr(&img, "loading", "lazy");
    attr(&img, "decoding", "async");
    append(&fig, &img);
    let cap = el("figcaption", "");
    append(&cap, &text_el("span", "d-fig-cap", ph.caption));
    let credit = el("span", "d-fig-credit");
    let who = if ph.author.is_empty() { String::new() } else { format!("{} · ", ph.author) };
    credit.set_text_content(Some(&format!("Image: {who}")));
    if ph.licence_url.is_empty() {
        append(&credit, &text_el("span", "", ph.licence));
    } else {
        append(&credit, &ext_link(ph.licence, ph.licence_url));
    }
    append(&credit, &text_el("span", "", " · "));
    append(&credit, &ext_link("Wikimedia Commons", ph.page));
    append(&cap, &credit);
    append(&fig, &cap);
    fig
}
