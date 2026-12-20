//! "What each membrane holds back": a log-scale chart of membrane pore sizes
//! against the sizes of what they separate. Built as HTML (not a scaled SVG)
//! so its text stays readable on a phone.

use web_sys::Element;

use crate::dom::*;
use crate::drawer;

/// Axis from 0.1 nm to 100 µm: six decades.
const MIN_LOG: f64 = -1.0;
const DECADES: f64 = 6.0;

fn pos(nm: f64) -> f64 {
    (nm.log10() - MIN_LOG) / DECADES * 100.0
}

struct Item {
    name: &'static str,
    lo: f64,
    hi: f64,
    range: &'static str,
    dense: bool,
}

const fn it(name: &'static str, lo: f64, hi: f64, range: &'static str) -> Item {
    Item { name, lo, hi, range, dense: false }
}

static MEMBRANES: &[Item] = &[
    it("Microfiltration (MF)", 100.0, 10_000.0, "pores 0.1–10 µm"),
    it("Ultrafiltration (UF)", 2.0, 100.0, "pores 2–100 nm"),
    it("Nanofiltration (NF)", 0.5, 2.0, "pores about 0.5–2 nm"),
    Item { name: "Reverse osmosis (RO)", lo: 0.1, hi: 0.6, range: "dense film, no fixed pores", dense: true },
];

static PARTICLES: &[Item] = &[
    it("Water molecule", 0.26, 0.30, "about 0.28 nm"),
    it("Salt ions (Na⁺, Cl⁻) with their water shell", 0.6, 0.8, "about 0.7 nm"),
    it("Sugars, dyes, small organics", 0.7, 2.0, "about 0.7–2 nm"),
    it("Proteins", 2.0, 20.0, "about 2–20 nm"),
    it("Viruses", 20.0, 300.0, "about 20–300 nm"),
    it("Bacteria", 300.0, 5_000.0, "about 0.3–5 µm"),
    it("Red blood cells", 6_000.0, 8_000.0, "about 7 µm"),
    it("Human hair (width)", 50_000.0, 100_000.0, "about 50–100 µm"),
];

const TICKS: [(f64, &str); 7] = [
    (0.1, "0.1 nm"),
    (1.0, "1 nm"),
    (10.0, "10 nm"),
    (100.0, "100 nm"),
    (1_000.0, "1 µm"),
    (10_000.0, "10 µm"),
    (100_000.0, "100 µm"),
];

pub fn render() -> Element {
    let s = el("section", "pores");
    attr(&s, "id", "pore-sizes");
    attr(&s, "aria-labelledby", "pc-title");

    let h = text_el("h2", "", "What each membrane holds back");
    attr(&h, "id", "pc-title");
    append(&s, &h);
    append(
        &s,
        &text_el(
            "p",
            "pc-lede",
            "Pressure-driven membranes are sorted by the size of what they stop. Each step from microfiltration down \
holds back smaller things, until reverse osmosis stops even dissolved salt. The scale is logarithmic: every gridline \
is ten times the one before.",
        ),
    );

    let chart = el("div", "pc");
    attr(&chart, "role", "img");
    attr(
        &chart,
        "aria-label",
        "Log-scale chart: microfiltration 0.1–10 µm, ultrafiltration 2–100 nm, nanofiltration 0.5–2 nm, \
reverse osmosis dense. Bacteria 0.3–5 µm, viruses 20–300 nm, proteins 2–20 nm, salt ions about 0.7 nm, water 0.28 nm.",
    );
    append(&chart, &axis());
    append(&chart, &group("Membranes", MEMBRANES, "pc-bar mem"));
    append(&chart, &group("What they separate", PARTICLES, "pc-bar part"));
    append(&s, &chart);

    let note = el("p", "pc-note");
    note.set_text_content(Some(
        "Ranges are typical values; manufacturers and textbooks draw the borders a little differently. \
RO membranes have no permanent pores: water moves through gaps between polymer chains, which is why the \
solution–diffusion model was used for 60 years. ",
    ));
    let b = text_el("button", "pc-link", "Is that still true? See the 2023 debate →");
    attr(&b, "type", "button");
    on(&b, "click", |_| drawer::go("pore-flow"));
    append(&note, &b);
    append(&s, &note);

    append(&s, &table());
    append(
        &s,
        &text_el(
            "p",
            "pc-src",
            "Sources: R. W. Baker, Membrane Technology and Applications (Wiley); M. Mulder, Basic Principles of \
Membrane Technology (Kluwer). Particle sizes are typical diameters.",
        ),
    );
    s
}

fn axis() -> Element {
    let row = el("div", "pc-row pc-axisrow");
    attr(&row, "aria-hidden", "true");
    append(&row, &el("div", "pc-label"));
    let scale = el("div", "pc-scale");
    for (nm, label) in TICKS {
        let t = text_el("span", "pc-tick", label);
        attr(&t, "style", &format!("left:{:.3}%", pos(nm)));
        append(&scale, &t);
    }
    append(&row, &scale);
    row
}

fn group(title: &str, items: &[Item], bar_class: &str) -> Element {
    let g = el("div", "pc-group");
    append(&g, &text_el("p", "pc-gtitle", title));
    for item in items {
        let row = el("div", "pc-row");
        let label = el("div", "pc-label");
        append(&label, &text_el("span", "pc-name", item.name));
        append(&label, &text_el("span", "pc-range", item.range));
        append(&row, &label);

        let track = el("div", "pc-track");
        let mut cls = bar_class.to_string();
        if item.dense {
            cls.push_str(" dense");
        }
        let bar = el("span", &cls);
        let left = pos(item.lo);
        let width = (pos(item.hi) - left).max(0.9);
        attr(&bar, "style", &format!("left:{left:.3}%;width:{width:.3}%"));
        attr(&bar, "title", &format!("{}: {}", item.name, item.range));
        append(&track, &bar);
        append(&row, &track);
        append(&g, &row);
    }
    g
}

fn table() -> Element {
    let d = el("details", "pc-table");
    append(&d, &text_el("summary", "", "Show the numbers as a table"));
    let t = el("table", "");
    let head = el("tr", "");
    append(&head, &text_el("th", "", "Item"));
    append(&head, &text_el("th", "", "Typical size"));
    append(&t, &head);
    for item in MEMBRANES.iter().chain(PARTICLES.iter()) {
        let tr = el("tr", "");
        append(&tr, &text_el("td", "", item.name));
        append(&tr, &text_el("td", "", item.range));
        append(&t, &tr);
    }
    append(&d, &t);
    d
}
