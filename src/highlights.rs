//! "Landmarks & recent breakthroughs": the key discoveries as readable cards
//! below the map, so they can be read without clicking.

use web_sys::Element;

use crate::data::{self, Field, Node};
use crate::dom::*;
use crate::drawer;
use crate::photos;

pub fn render() -> Element {
    let s = el("section", "highlights");
    attr(&s, "id", "highlights");
    attr(&s, "aria-labelledby", "hl-title");

    let h = text_el("h2", "", "Landmarks & recent breakthroughs");
    attr(&h, "id", "hl-title");
    append(&s, &h);
    append(
        &s,
        &text_el(
            "p",
            "hl-lede",
            "The discoveries that changed the field most, then the most important work from 2020 to 2026, each with \
a short explanation.",
        ),
    );

    let mut recent: Vec<(&Field, &Node)> = data::all_nodes().filter(|(_, n)| n.recent).collect();
    recent.sort_by_key(|(_, n)| std::cmp::Reverse(n.y));
    let mut landmarks: Vec<(&Field, &Node)> =
        data::all_nodes().filter(|(_, n)| n.landmark && !n.recent).collect();
    landmarks.sort_by_key(|(_, n)| n.y);

    append(&s, &group("New: 2020–2026", "Newest first", &recent));
    append(&s, &group("★ Landmark discoveries", "In order of date", &landmarks));
    s
}

fn group(title: &str, sub: &str, items: &[(&'static Field, &'static Node)]) -> Element {
    let g = el("div", "hl-group");
    let head = el("div", "hl-head");
    append(&head, &text_el("h3", "", title));
    append(&head, &text_el("span", "hl-sub", sub));
    append(&g, &head);

    let grid = el("div", "hl-grid");
    for (f, n) in items {
        let card = el("article", "hl-card");
        attr(&card, "style", &format!("--h:{}", f.hue));
        let top = el("p", "hl-top");
        append(&top, &text_el("span", "hl-year", n.year));
        append(&top, &text_el("span", "hl-field", f.title));
        append(&card, &top);
        append(&card, &text_el("h4", "", n.title));
        append(&card, &text_el("p", "hl-people", n.people));
        append(&card, &text_el("p", "hl-text", n.summary));
        if !n.why.is_empty() {
            let w = el("p", "hl-why");
            append(&w, &text_el("strong", "", "Why it matters: "));
            append(&w, &text_el("span", "", n.why));
            append(&card, &w);
        }
        if let Some(ph) = photos::for_node(n.id) {
            let img = el("img", if ph.diagram { "hl-img diagram" } else { "hl-img" });
            attr(&img, "src", ph.src);
            attr(&img, "alt", "");
            attr(&img, "loading", "lazy");
            attr(&img, "decoding", "async");
            attr(&img, "width", &ph.w.to_string());
            attr(&img, "height", &ph.h.to_string());
            card.insert_before(&img, card.first_child().as_ref()).unwrap();
        }
        let cite = el("p", "hl-cite");
        if n.doi.is_empty() {
            cite.set_text_content(Some(&format!("Source: {}", n.cite)));
        } else {
            append(&cite, &text_el("span", "", "Paper: "));
            let a = text_el("a", "", &format!("doi:{}", n.doi));
            attr(&a, "href", &format!("https://doi.org/{}", n.doi));
            attr(&a, "target", "_blank");
            attr(&a, "rel", "noopener");
            attr(&a, "title", n.cite);
            append(&cite, &a);
        }
        append(&card, &cite);
        let b = text_el("button", "hl-open", "Show on the map →");
        attr(&b, "type", "button");
        let id = n.id;
        on(&b, "click", move |_| {
            crate::app::set_view(crate::app::View::Map);
            drawer::go(id);
        });
        append(&card, &b);
        append(&grid, &card);
    }
    append(&g, &grid);
    g
}
