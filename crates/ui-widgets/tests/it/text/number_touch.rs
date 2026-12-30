//! One finger on a number field: it takes the keyboard when the finger lifts as a tap, never on the press, so a finger
//! that starts a scroll there leaves the keyboard down.

use craft_ui::contract::{Bind, Show as _};
use craft_ui::testing::{Fixture, trial};
use craft_ui::text::NumberField;
use egui::{Event, Modifiers, PointerButton, Pos2, TouchDeviceId, TouchId, TouchPhase, vec2};

/// The events egui-winit sends for one finger: the touch, and the pointer it stands in for.
fn finger(phase: TouchPhase, pos: Pos2) -> Vec<Event> {
    let touch = Event::Touch { device_id: TouchDeviceId(1), id: TouchId(1), phase, pos, force: None };
    let button = |pressed| Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
    match phase {
        TouchPhase::Start => vec![touch, Event::PointerMoved(pos), button(true)],
        TouchPhase::Move => vec![touch, Event::PointerMoved(pos)],
        TouchPhase::End | TouchPhase::Cancel => vec![touch, button(false), Event::PointerGone],
    }
}

fn field() -> (Fixture, Pos2) {
    let mut fixture = Fixture::new(|ui| {
        let mut value = Some(5.0);
        NumberField::new("Width", Bind::bound(&mut value)).range(0.0..=100.0).show(ui);
    });
    fixture.settle();
    let at = fixture.by_label("Width").expect("the field").center();
    (fixture, at)
}

#[trial]
fn a_finger_that_scrolls_from_a_number_field_never_focuses_it() {
    let (mut fixture, at) = field();
    fixture.frame(finger(TouchPhase::Start, at)).idle(2);
    assert!(!fixture.ctx().text_edit_focused(), "the finger is only down");
    fixture.frame(finger(TouchPhase::Move, at - vec2(0.0, 30.0))).frame(finger(TouchPhase::End, at - vec2(0.0, 30.0))).settle();
    assert!(!fixture.ctx().text_edit_focused(), "the finger scrolled");
}

#[trial]
fn a_finger_tap_on_a_number_field_focuses_it() {
    let (mut fixture, at) = field();
    fixture.frame(finger(TouchPhase::Start, at)).idle(1);
    fixture.frame(finger(TouchPhase::End, at)).settle();
    assert!(fixture.ctx().text_edit_focused(), "a tap edits the field");
}
