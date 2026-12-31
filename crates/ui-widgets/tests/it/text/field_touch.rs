//! One finger tapping a plain text field that has been drawn idle for a while takes the keyboard. AccessKit is off, as on a phone without a screen reader.

use craft_ui::contract::{Bind, Show as _};
use craft_ui::testing::{Fixture, trial};
use craft_ui::text::TextField;
use egui::{Event, Modifiers, PointerButton, Pos2, TouchDeviceId, TouchId, TouchPhase};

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

#[trial]
fn a_finger_tap_on_an_idle_text_field_focuses_it() {
    let mut fixture = Fixture::new(|ui| {
        let mut value = String::from("ff0000");
        TextField::new("Hex", Bind::bound(&mut value)).show(ui);
    });
    fixture.ctx().disable_accesskit();
    fixture.settle();
    let at = fixture.texts().iter().find(|run| run.text == "ff0000").expect("the value is painted").rect.center();
    fixture.idle(3);
    fixture.frame(finger(TouchPhase::Start, at)).idle(5);
    fixture.frame(finger(TouchPhase::End, at)).settle();
    assert!(fixture.ctx().text_edit_focused(), "a tap edits the field");
}

#[trial]
fn a_finger_that_scrolls_from_an_idle_text_field_does_not_focus_it() {
    let mut fixture = Fixture::new(|ui| {
        let mut value = String::from("ff0000");
        TextField::new("Hex", Bind::bound(&mut value)).show(ui);
    });
    fixture.ctx().disable_accesskit();
    fixture.settle();
    let at = fixture.texts().iter().find(|run| run.text == "ff0000").expect("the value is painted").rect.center();
    let to = at - egui::vec2(0.0, 40.0);
    fixture.frame(finger(TouchPhase::Start, at)).idle(2);
    fixture.frame(finger(TouchPhase::Move, to)).frame(finger(TouchPhase::End, to)).settle();
    assert!(!fixture.ctx().text_edit_focused(), "the finger scrolled");
}
