use super::{Action, only_queued_hover};
use crate::runtime::{Env, RuntimeCore};
use crate::text::TextSystem;
use crate::window::surface::{LoopFrame, TouchKind};

#[test]
fn hover_queue_must_be_nonempty_and_have_no_other_actions() {
    let mut rt = RuntimeCore::new((320.0, 200.0), Env::default(), TextSystem::default());
    assert!(!only_queued_hover(&rt));
    rt.frame.queue.push(Action::HoverChange("target".into(), true));
    assert!(only_queued_hover(&rt));
    rt.frame.queue.push(Action::WindowFocus(false));
    assert!(!only_queued_hover(&rt));
}

#[test]
fn hover_touches_do_not_hide_other_input() {
    let mut frame = LoopFrame::default();
    frame.touched_hover();
    frame.touched_hover();
    assert!(!frame.is_untouched());
    assert_eq!(frame.take_touch(), TouchKind::HoverOnly);
    frame.touched_hover();
    frame.touched_wheel();
    assert_eq!(frame.take_touch(), TouchKind::Other);
    frame.touched_wheel();
    frame.touched_hover();
    assert_eq!(frame.take_touch(), TouchKind::Other);
    frame.touched();
    frame.touched_hover();
    assert_eq!(frame.take_touch(), TouchKind::Other);
}
