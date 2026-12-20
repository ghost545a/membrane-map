//! Small helpers over web-sys so the view code stays readable.

use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{Document, Element, Event, HtmlElement, Window};

pub const SVG_NS: &str = "http://www.w3.org/2000/svg";

pub fn window() -> Window {
    web_sys::window().expect("no window")
}

pub fn document() -> Document {
    window().document().expect("no document")
}

/// Create an element with an optional class list.
pub fn el(tag: &str, class: &str) -> Element {
    let e = document().create_element(tag).expect("create_element");
    if !class.is_empty() {
        e.set_class_name(class);
    }
    e
}

/// Create an element with a class and plain text content.
pub fn text_el(tag: &str, class: &str, text: &str) -> Element {
    let e = el(tag, class);
    e.set_text_content(Some(text));
    e
}

pub fn svg(tag: &str) -> Element {
    document()
        .create_element_ns(Some(SVG_NS), tag)
        .expect("create_element_ns")
}

pub fn attr(e: &Element, name: &str, value: &str) {
    e.set_attribute(name, value).expect("set_attribute");
}

pub fn append(parent: &Element, child: &Element) {
    parent.append_child(child).expect("append_child");
}

pub fn by_id(id: &str) -> Option<Element> {
    document().get_element_by_id(id)
}

pub fn html(e: &Element) -> HtmlElement {
    e.clone().dyn_into::<HtmlElement>().expect("HtmlElement")
}

pub fn toggle_class(e: &Element, class: &str, on: bool) {
    let _ = e.class_list().toggle_with_force(class, on);
}

/// Attach a long-lived event listener (the closure is leaked on purpose: the
/// page lives as long as the listeners do).
pub fn on<F>(target: &web_sys::EventTarget, event: &str, f: F)
where
    F: FnMut(Event) + 'static,
{
    let cb = Closure::<dyn FnMut(Event)>::new(f);
    target
        .add_event_listener_with_callback(event, cb.as_ref().unchecked_ref())
        .expect("add_event_listener");
    cb.forget();
}

/// Run `f` on the next animation frame.
pub fn next_frame<F: FnOnce() + 'static>(f: F) {
    let cb = Closure::once_into_js(f);
    let _ = window().request_animation_frame(cb.unchecked_ref());
}

/// Case-insensitive "contains".
pub fn contains_ci(hay: &str, needle_lower: &str) -> bool {
    hay.to_lowercase().contains(needle_lower)
}

/// True when the reader asked the system to reduce motion.
pub fn reduced_motion() -> bool {
    window()
        .match_media("(prefers-reduced-motion: reduce)")
        .ok()
        .flatten()
        .map(|m| m.matches())
        .unwrap_or(false)
}

/// Smooth scrolling, unless the reader asked for reduced motion.
pub fn scroll_behavior() -> web_sys::ScrollBehavior {
    if reduced_motion() {
        web_sys::ScrollBehavior::Auto
    } else {
        web_sys::ScrollBehavior::Smooth
    }
}

/// Size of 1rem in CSS pixels (follows the reader's browser text size).
pub fn rem() -> f64 {
    document()
        .document_element()
        .and_then(|e| window().get_computed_style(&e).ok().flatten())
        .and_then(|cs| cs.get_property_value("font-size").ok())
        .and_then(|v| v.trim_end_matches("px").parse::<f64>().ok())
        .filter(|v| *v > 0.0)
        .unwrap_or(16.0)
}
