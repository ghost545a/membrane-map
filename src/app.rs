//! App state, mounting, the toolbar (search + filter chips) and filtering.

use std::cell::RefCell;

use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{Element, HtmlInputElement, KeyboardEvent};

use crate::data::{self, FIELDS};
use crate::dom::*;
use crate::{drawer, glossary, highlights, map, pores, timeline};

#[derive(Clone, Copy, PartialEq)]
pub enum Mode {
    All,
    Landmarks,
    Recent,
    Red,
}

impl Mode {
    fn label(self) -> &'static str {
        match self {
            Mode::All => "Everything",
            Mode::Landmarks => "★ Landmarks",
            Mode::Recent => "New (2020–2026)",
            Mode::Red => "My RED field",
        }
    }
    fn key(self) -> &'static str {
        match self {
            Mode::All => "all",
            Mode::Landmarks => "landmarks",
            Mode::Recent => "recent",
            Mode::Red => "red",
        }
    }
}

const MODES: [Mode; 4] = [Mode::All, Mode::Landmarks, Mode::Recent, Mode::Red];

#[derive(Clone, Copy, PartialEq)]
pub enum View {
    Map,
    Timeline,
}

pub struct State {
    pub mode: Mode,
    pub query: String,
    /// Rendered discovery buttons, by id.
    pub nodes: Vec<(&'static str, Element)>,
    /// Rendered field rows: (field id, row element).
    pub rows: Vec<(&'static str, Element)>,
    pub chips: Vec<(Mode, Element)>,
    pub view: View,
    pub view_buttons: Vec<(View, Element)>,
    /// Timeline items (desktop lanes and the phone list), by node id.
    pub tl_items: Vec<(&'static str, Element)>,
    pub lanes: Vec<Element>,
}

thread_local! {
    pub static STATE: RefCell<State> = const { RefCell::new(State {
        mode: Mode::All,
        query: String::new(),
        nodes: Vec::new(),
        rows: Vec::new(),
        chips: Vec::new(),
        view: View::Map,
        view_buttons: Vec::new(),
        tl_items: Vec::new(),
        lanes: Vec::new(),
    }) };
}

pub fn mount() -> Result<(), JsValue> {
    let app = by_id("app").ok_or_else(|| JsValue::from_str("#app missing"))?;
    app.set_inner_html("");

    append(&app, &hero());
    append(&app, &toolbar());
    append(&app, &map::render());
    append(&app, &timeline::render());
    append(&app, &pores::render());
    append(&app, &glossary::render());
    append(&app, &highlights::render());
    append(&document().body().unwrap(), &drawer::render());

    map::install_wire_redraw();
    drawer::install_routing();
    install_shortcuts();
    Ok(())
}

fn hero() -> Element {
    let total = data::all_nodes().count();
    let landmarks = data::all_nodes().filter(|(_, n)| n.landmark).count();
    let recent = data::all_nodes().filter(|(_, n)| n.recent).count();

    let s = el("header", "hero");
    append(&s, &text_el("p", "eyebrow", "Interactive mind map · built in Rust + WebAssembly"));
    append(&s, &text_el("h1", "", "Membrane Map"));
    append(
        &s,
        &text_el(
            "p",
            "lede",
            "Every major field of membrane science and the discoveries that built it, from Nollet's pig bladder \
in 1748 to the osmotic power plants and lithium-sieving membranes of 2025–2026. Click any box to open it.",
        ),
    );
    let stats = el("dl", "stats");
    for (num, label) in [
        (FIELDS.len(), "fields"),
        (total, "discoveries"),
        (landmarks, "landmarks"),
        (recent, "since 2020"),
    ] {
        let d = el("div", "stat");
        append(&d, &text_el("dt", "", &num.to_string()));
        append(&d, &text_el("dd", "", label));
        append(&stats, &d);
    }
    append(&s, &stats);
    s
}

fn toolbar() -> Element {
    let bar = el("div", "toolbar");
    attr(&bar, "role", "search");

    let search = el("input", "search");
    attr(&search, "type", "search");
    attr(&search, "id", "search");
    attr(&search, "placeholder", "Search people, years, topics…");
    attr(&search, "aria-label", "Search the map");
    attr(&search, "autocomplete", "off");
    on(&search, "input", |e| {
        let v = e
            .target()
            .unwrap()
            .dyn_into::<HtmlInputElement>()
            .unwrap()
            .value();
        STATE.with(|s| s.borrow_mut().query = v.trim().to_lowercase());
        apply_filters();
    });
    append(&bar, &search);

    let seg = el("div", "seg");
    attr(&seg, "role", "group");
    attr(&seg, "aria-label", "View");
    for (v, label) in [(View::Map, "Map"), (View::Timeline, "Timeline")] {
        let b = text_el("button", "seg-btn", label);
        attr(&b, "type", "button");
        attr(&b, "aria-pressed", if v == View::Map { "true" } else { "false" });
        on(&b, "click", move |_| set_view(v));
        STATE.with(|s| s.borrow_mut().view_buttons.push((v, b.clone())));
        append(&seg, &b);
    }
    append(&bar, &seg);

    let chips = el("div", "chips");
    attr(&chips, "role", "group");
    attr(&chips, "aria-label", "Filter");
    for m in MODES {
        let b = text_el("button", "chip", m.label());
        attr(&b, "type", "button");
        attr(&b, "data-mode", m.key());
        attr(&b, "aria-pressed", if m == Mode::All { "true" } else { "false" });
        on(&b, "click", move |_| {
            STATE.with(|s| s.borrow_mut().mode = m);
            apply_filters();
        });
        STATE.with(|s| s.borrow_mut().chips.push((m, b.clone())));
        append(&chips, &b);
    }
    append(&bar, &chips);

    let fold = text_el("button", "btn-plain fold", "Collapse all");
    attr(&fold, "type", "button");
    attr(&fold, "id", "fold");
    on(&fold, "click", |e| {
        let btn: Element = e.target().unwrap().dyn_into().unwrap();
        let collapse = btn.text_content().unwrap_or_default().starts_with("Collapse");
        map::set_all_collapsed(collapse);
        btn.set_text_content(Some(if collapse { "Expand all" } else { "Collapse all" }));
    });
    append(&bar, &fold);

    let status = el("p", "filter-status");
    attr(&status, "id", "filter-status");
    attr(&status, "aria-live", "polite");
    append(&bar, &status);
    bar
}

/// Show or hide discoveries (and whole branches) for the current search and mode.
pub fn apply_filters() {
    STATE.with(|s| {
        let s = s.borrow();
        let q = s.query.as_str();
        let filtering = !q.is_empty() || s.mode != Mode::All;

        for (m, chip) in &s.chips {
            attr(chip, "aria-pressed", if *m == s.mode { "true" } else { "false" });
        }

        let mut shown = 0usize;
        for (id, elm) in &s.nodes {
            let vis = visible(id, s.mode, q);
            toggle_class(elm, "is-hidden", !vis);
            toggle_class(elm, "is-match", vis && !q.is_empty());
            if vis {
                shown += 1;
            }
        }
        for (id, elm) in &s.tl_items {
            let vis = visible(id, s.mode, q);
            toggle_class(elm, "is-hidden", !vis);
            toggle_class(elm, "is-match", vis && !q.is_empty());
        }
        for lane in &s.lanes {
            let any = lane
                .query_selector_all(".tl-item:not(.is-hidden)")
                .map(|l| l.length() > 0)
                .unwrap_or(false);
            toggle_class(lane, "is-hidden", !any);
        }

        for (fid, row) in &s.rows {
            let any = row
                .query_selector_all(".node:not(.is-hidden)")
                .map(|l| l.length() > 0)
                .unwrap_or(false);
            let field = FIELDS.iter().find(|f| f.id == *fid).unwrap();
            let field_hit = !q.is_empty() && s.mode == Mode::All && contains_ci(field.title, q);
            toggle_class(row, "is-hidden", filtering && !any && !field_hit);
        }

        if let Some(map) = by_id("map") {
            toggle_class(&map, "filtering", filtering);
        }
        if let Some(st) = by_id("filter-status") {
            st.set_text_content(Some(&if filtering {
                format!("{shown} matching discover{}", if shown == 1 { "y" } else { "ies" })
            } else {
                String::new()
            }));
        }
    });
    map::schedule_wires();
}

fn visible(id: &str, mode: Mode, q: &str) -> bool {
    let Some(found) = data::find(id) else { return false };
    let Some(n) = found.node else { return false };
    let f = found.field;
    let mode_ok = match mode {
        Mode::All => true,
        Mode::Landmarks => n.landmark,
        Mode::Recent => n.recent,
        Mode::Red => n.red || f.id == "blue-energy",
    };
    mode_ok
        && (q.is_empty()
            || [n.title, n.people, n.summary, n.year, n.why, n.cite, n.doi, f.title]
                .iter()
                .any(|t| contains_ci(t, q)))
}

/// Switch between the roadmap and the timeline.
pub fn set_view(v: View) {
    let changed = STATE.with(|s| {
        let mut s = s.borrow_mut();
        let changed = s.view != v;
        s.view = v;
        for (bv, b) in &s.view_buttons {
            attr(b, "aria-pressed", if *bv == v { "true" } else { "false" });
        }
        changed
    });
    if !changed {
        return;
    }
    let show = |id: &str, on: bool| {
        if let Some(e) = by_id(id) {
            if on {
                let _ = e.remove_attribute("hidden");
            } else {
                attr(&e, "hidden", "");
            }
        }
    };
    show("map", v == View::Map);
    show("fold", v == View::Map);
    show("timeline", v == View::Timeline);
    if v == View::Map {
        map::schedule_wires();
    }
}

fn install_shortcuts() {
    on(&document(), "keydown", |e| {
        let k: KeyboardEvent = e.dyn_into().unwrap();
        if k.key() == "Escape" {
            drawer::close();
        } else if k.key() == "/" {
            let in_field = document()
                .active_element()
                .map(|a| a.tag_name() == "INPUT")
                .unwrap_or(false);
            if !in_field {
                if let Some(s) = by_id("search") {
                    k.prevent_default();
                    let _ = html(&s).focus();
                }
            }
        }
    });
}
