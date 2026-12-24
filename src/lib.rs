//! Membrane Map — a roadmap-style mind map of membrane science.
//!
//! The whole page (map, connectors, drawer, filters, highlight cards) is built
//! here in Rust and compiled to WebAssembly; `docs/index.html` only provides an
//! empty shell and loads the wasm-bindgen module.

mod app;
mod diagrams;
mod pores;
mod sheet;
mod timeline;
mod drawer;
mod glossary;
mod highlights;
mod map;
mod photos;
mod data;
mod dom;

use wasm_bindgen::prelude::*;

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    console_error_panic_hook::set_once();
    app::mount()
}
