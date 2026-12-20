//! Phone bottom sheet: pull the open drawer down to dismiss it.
//!
//! Follows the finger 1:1 once the drag starts (after 10 px of hysteresis,
//! and only while the sheet's content is scrolled to the top), resists with
//! a rubber band when pulled upward, and on release projects the gesture's
//! momentum (Apple's deceleration-rate projection) to decide between closing
//! and snapping back. The release animation is a critically damped spring
//! that starts at the finger's velocity, and a new touch grabs it mid-flight.

use std::cell::RefCell;

use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{AddEventListenerOptions, Element, TouchEvent};

use crate::dom::*;
use crate::{drawer, map};

/// Movement before a pull counts as a drag.
const HYSTERESIS: f64 = 10.0;
/// The most a sheet can be stretched upward, in px (the rubber band's limit).
const LIFT: f64 = 40.0;
/// UIScrollView's normal deceleration rate.
const DECELERATION: f64 = 0.998;
/// Spring: Apple's "response" (seconds) and damping ratio. Critically damped,
/// because an overshoot past the top would lift the sheet off the screen edge.
const RESPONSE: f64 = 0.3;
const DAMPING: f64 = 1.0;

#[derive(Default)]
struct Sheet {
    /// A touch began while the content was at the top: a pull may follow.
    armed: bool,
    dragging: bool,
    start_y: f64,
    /// Offset when this touch started (non-zero when grabbed mid-animation).
    base: f64,
    /// Current downward offset of the sheet in px.
    offset: f64,
    /// Recent (timestamp ms, y) samples for the release velocity.
    hist: Vec<(f64, f64)>,
    /// Bumped to cancel a running spring.
    generation: u32,
}

thread_local! {
    static SHEET: RefCell<Sheet> = RefCell::new(Sheet::default());
}

fn parts() -> Option<(Element, Element)> {
    Some((by_id("drawer")?, by_id("backdrop")?))
}

/// Remove any inline drag styles (the CSS classes take over again).
pub fn clear(d: &Element, bd: &Element) {
    SHEET.with(|s| {
        let mut s = s.borrow_mut();
        s.generation = s.generation.wrapping_add(1);
        s.offset = 0.0;
        s.dragging = false;
        s.armed = false;
    });
    let _ = d.remove_attribute("style");
    let _ = bd.remove_attribute("style");
}

fn apply(offset: f64) {
    let Some((d, bd)) = parts() else { return };
    let h = d.get_bounding_client_rect().height().max(1.0);
    let ds = html(&d).style();
    let _ = ds.set_property("transition", "none");
    let _ = ds.set_property("transform", &format!("translateY({offset:.2}px)"));
    let bs = html(&bd).style();
    let _ = bs.set_property("transition", "none");
    let _ = bs.set_property("opacity", &format!("{:.3}", (1.0 - offset / h).clamp(0.0, 1.0)));
    SHEET.with(|s| s.borrow_mut().offset = offset);
}

/// Progressive resistance past a boundary (UIScrollView's rubber band).
fn rubberband(overshoot: f64, dimension: f64) -> f64 {
    const C: f64 = 0.55;
    (overshoot * dimension * C) / (dimension + C * overshoot.abs())
}

/// Where a release at `velocity` px/s would come to rest.
fn project(velocity: f64) -> f64 {
    (velocity / 1000.0) * DECELERATION / (1.0 - DECELERATION)
}

fn first_touch_y(e: &TouchEvent) -> Option<f64> {
    e.touches().get(0).or_else(|| e.changed_touches().get(0)).map(|t| f64::from(t.client_y()))
}

fn is_open(d: &Element) -> bool {
    d.class_list().contains("open")
}

pub fn install() {
    let Some((d, _)) = parts() else { return };

    listen(&d, "touchstart", true, |e| {
        let Some((d, _)) = parts() else { return };
        if !map::is_phone() || !is_open(&d) {
            return;
        }
        let Some(y) = first_touch_y(&e) else { return };
        let at_top = d.scroll_top() <= 0;
        SHEET.with(|s| {
            let mut s = s.borrow_mut();
            // Grabbing the sheet while it springs: stop the spring, keep its position.
            s.generation = s.generation.wrapping_add(1);
            s.base = s.offset;
            s.dragging = s.offset > 0.5;
            s.armed = at_top || s.dragging;
            s.start_y = y;
            s.hist.clear();
            s.hist.push((e.time_stamp(), y));
        });
    });

    listen(&d, "touchmove", false, |e| {
        let Some((d, _)) = parts() else { return };
        let Some(y) = first_touch_y(&e) else { return };
        let at_top = d.scroll_top() <= 0;
        let mut next: Option<f64> = None;
        SHEET.with(|s| {
            let mut s = s.borrow_mut();
            if !s.armed {
                return;
            }
            let dy = y - s.start_y;
            if !s.dragging {
                if !at_top || dy < -2.0 {
                    // The reader is scrolling the content, not pulling the sheet.
                    s.armed = false;
                    return;
                }
                // Pulling down at the top has no native effect; keep it ours.
                e.prevent_default();
                if dy > HYSTERESIS {
                    s.dragging = true;
                    s.start_y = y; // start from here, so the sheet doesn't jump 10 px
                }
                return;
            }
            e.prevent_default();
            let raw = s.base + (y - s.start_y);
            next = Some(if raw >= 0.0 { raw } else { -rubberband(-raw, LIFT) });
            let t = e.time_stamp();
            s.hist.push((t, y));
            s.hist.retain(|(ts, _)| t - ts <= 100.0);
        });
        if let Some(o) = next {
            apply(o);
        }
    });

    let end = |_e: TouchEvent| {
        let Some((d, _)) = parts() else { return };
        let release = SHEET.with(|s| {
            let mut s = s.borrow_mut();
            let was = s.dragging;
            s.dragging = false;
            s.armed = false;
            if !was {
                return None;
            }
            let v = match (s.hist.first(), s.hist.last()) {
                (Some(&(t0, y0)), Some(&(t1, y1))) if t1 - t0 > 0.0 => (y1 - y0) / (t1 - t0) * 1000.0,
                _ => 0.0,
            };
            Some((s.offset, v))
        });
        let Some((offset, v)) = release else { return };
        let h = d.get_bounding_client_rect().height();
        let close = offset + project(v) > h * 0.5;
        if reduced_motion() {
            finish(close);
        } else {
            let gen = SHEET.with(|s| s.borrow().generation);
            spring(gen, js_sys::Date::now(), offset, v, if close { h } else { 0.0 }, close);
        }
    };
    listen(&d, "touchend", true, end);
    listen(&d, "touchcancel", true, end);

    // An empty touchstart listener lets iOS show :active press states.
    on(&document(), "touchstart", |_| {});
}

fn finish(close: bool) {
    let Some((d, bd)) = parts() else { return };
    if close {
        drawer::close(); // hide() clears the inline styles
    } else {
        clear(&d, &bd);
    }
}

/// One frame of a damped spring, re-scheduled until it settles.
fn spring(gen: u32, prev_ms: f64, x: f64, v: f64, target: f64, close: bool) {
    next_frame(move || {
        if SHEET.with(|s| s.borrow().generation) != gen {
            return; // grabbed again, or the drawer changed
        }
        let now = js_sys::Date::now();
        let dt = ((now - prev_ms) / 1000.0).clamp(0.001, 1.0 / 30.0);
        let omega = std::f64::consts::TAU / RESPONSE;
        let k = omega * omega;
        let c = 2.0 * DAMPING * omega;
        let a = -k * (x - target) - c * v;
        let v2 = v + a * dt;
        let x2 = x + v2 * dt;
        let settled = (x2 - target).abs() < 0.5 && v2.abs() < 20.0;
        if settled || (close && x2 >= target) {
            finish(close);
        } else {
            apply(x2);
            spring(gen, now, x2, v2, target, close);
        }
    });
}

fn listen<F>(target: &Element, event: &str, passive: bool, f: F)
where
    F: FnMut(TouchEvent) + 'static,
{
    let cb = Closure::<dyn FnMut(TouchEvent)>::new(f);
    let opts = AddEventListenerOptions::new();
    opts.set_passive(passive);
    let _ = target.add_event_listener_with_callback_and_add_event_listener_options(
        event,
        cb.as_ref().unchecked_ref(),
        &opts,
    );
    cb.forget();
}
