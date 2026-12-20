use std::time::Duration;

use crossbeam::channel::Sender;
use crossterm::event::{Event, MouseEvent as CrosstermMouseEvent};

use crate::shared::{events::AppEvent, mouse_event::MouseEventTracker};

pub fn init(event_tx: Sender<AppEvent>) -> std::io::Result<std::thread::JoinHandle<()>> {
    std::thread::Builder::new().name("input".to_owned()).spawn(move || input_poll_task(&event_tx))
}

fn input_poll_task(event_tx: &Sender<AppEvent>) {
    // Sometimes there are inputs left in the buffer (because of tmux maybe?)
    // before starting to read inputs (from reading terminal sequences), this
    // results in random stuff happening in the program. Simply drain them.
    drain_crossterm_events();

    let mut mouse_event_tracker = MouseEventTracker::default();
    loop {
        match crossterm::event::poll(Duration::from_millis(250)) {
            Ok(true) => match crossterm::event::read() {
                Ok(ev) => {
                    if !is_supported_event(&ev) {
                        log::warn!(ev:?; "Unexpected event");
                        continue;
                    }

                    match map_event_to_app_event(&ev, &mut mouse_event_tracker) {
                    Some(AppEvent::UserMouseInput(ev)) => {
                        if let Err(err) = event_tx.send(AppEvent::UserMouseInput(ev)) {
                            log::error!(error:? = err; "Failed to send user mouse input");
                        }
                    }
                    Some(AppEvent::UserKeyInput(key)) => {
                        if let Err(err) = event_tx.send(AppEvent::UserKeyInput(key)) {
                            log::error!(error:? = err; "Failed to send user input");
                        }
                    }
                    Some(AppEvent::Resized { columns, rows }) => {
                        if let Err(err) = event_tx.send(AppEvent::Resized { columns, rows }) {
                            log::error!(error:? = err; "Failed to send resize event");
                        }
                    }
                    Some(AppEvent::FocusGained) => {
                        if let Err(err) = event_tx.send(AppEvent::FocusGained) {
                            log::error!(error:? = err; "Failed to send focus gained");
                        }
                    }
                    Some(_) => {}
                    None => {}
                }
                }
                Err(err) => {
                    log::warn!(error:? = err; "Failed to read input event");
                }
            },
            Ok(_) => {}
            Err(e) => log::warn!(error:? = e; "Error when polling for event"),
        }
    }
}

fn drain_crossterm_events() {
    drain_events_with(
        || crossterm::event::poll(Duration::from_millis(0)),
        crossterm::event::read,
    );
}

fn drain_events_with<Poll, Read>(mut poll: Poll, mut read: Read)
where
    Poll: FnMut() -> std::io::Result<bool>,
    Read: FnMut() -> std::io::Result<Event>,
{
    while poll().unwrap_or(false) {
        let _ = read();
    }
}

fn map_event_to_app_event(
    event: &Event,
    mouse_event_tracker: &mut MouseEventTracker,
) -> Option<AppEvent> {
    match event {
        Event::Mouse(mouse) => map_mouse_event(*mouse, mouse_event_tracker),
        Event::Key(key) => Some(AppEvent::UserKeyInput(*key)),
        Event::Resize(columns, rows) => Some(AppEvent::Resized { columns: *columns, rows: *rows }),
        Event::FocusGained => Some(AppEvent::FocusGained),
        _ => None,
    }
}

fn is_supported_event(event: &Event) -> bool {
    matches!(event, Event::Mouse(_) | Event::Key(_) | Event::Resize(_, _) | Event::FocusGained)
}

fn map_mouse_event(
    mouse: CrosstermMouseEvent,
    mouse_event_tracker: &mut MouseEventTracker,
) -> Option<AppEvent> {
    mouse_event_tracker.track_and_get(mouse).map(AppEvent::UserMouseInput)
}

#[cfg(test)]
mod tests {
    use std::{cell::RefCell, io, rc::Rc};

    use crossterm::event::{
        KeyCode,
        KeyEvent,
        KeyEventKind,
        KeyEventState,
        KeyModifiers,
        MouseButton,
        MouseEventKind,
    };

    use super::*;

    fn key_event(code: KeyCode) -> KeyEvent {
        KeyEvent {
            code,
            modifiers: KeyModifiers::NONE,
            kind: KeyEventKind::Press,
            state: KeyEventState::NONE,
        }
    }

    fn mouse_event(kind: MouseEventKind) -> CrosstermMouseEvent {
        CrosstermMouseEvent { kind, column: 7, row: 3, modifiers: KeyModifiers::NONE }
    }

    #[test]
    fn map_event_to_app_event_maps_key_resize_and_focus() {
        let mut tracker = MouseEventTracker::default();

        assert!(matches!(
            map_event_to_app_event(&Event::Key(key_event(KeyCode::Char('x'))), &mut tracker),
            Some(AppEvent::UserKeyInput(_))
        ));
        assert!(matches!(
            map_event_to_app_event(&Event::Resize(120, 40), &mut tracker),
            Some(AppEvent::Resized { columns: 120, rows: 40 })
        ));
        assert!(matches!(
            map_event_to_app_event(&Event::FocusGained, &mut tracker),
            Some(AppEvent::FocusGained)
        ));
    }

    #[test]
    fn map_event_to_app_event_returns_none_for_unsupported_event() {
        let mut tracker = MouseEventTracker::default();
        assert!(map_event_to_app_event(&Event::FocusLost, &mut tracker).is_none());
    }

    #[test]
    fn is_supported_event_matches_expected_inputs() {
        assert!(is_supported_event(&Event::FocusGained));
        assert!(!is_supported_event(&Event::FocusLost));
    }

    #[test]
    fn map_mouse_event_returns_none_for_non_emitting_mouse_input() {
        let mut tracker = MouseEventTracker::default();
        assert!(map_mouse_event(mouse_event(MouseEventKind::Moved), &mut tracker).is_none());
    }

    #[test]
    fn map_mouse_event_maps_supported_mouse_input() {
        let mut tracker = MouseEventTracker::default();
        assert!(matches!(
            map_mouse_event(mouse_event(MouseEventKind::Down(MouseButton::Left)), &mut tracker),
            Some(AppEvent::UserMouseInput(_))
        ));
    }

    #[test]
    fn drain_events_with_consumes_all_ready_events() {
        let pending = Rc::new(RefCell::new(3usize));
        let reads = Rc::new(RefCell::new(0usize));

        let pending_poll = Rc::clone(&pending);
        let pending_read = Rc::clone(&pending);
        let reads_counter = Rc::clone(&reads);

        drain_events_with(
            move || Ok(*pending_poll.borrow() > 0),
            move || {
                let mut pending = pending_read.borrow_mut();
                if *pending > 0 {
                    *pending -= 1;
                    *reads_counter.borrow_mut() += 1;
                    Ok(Event::FocusLost)
                } else {
                    Err(io::Error::other("no event"))
                }
            },
        );

        assert_eq!(*reads.borrow(), 3);
        assert_eq!(*pending.borrow(), 0);
    }
}
