use ratatui::{crossterm::event::{Event}, widgets::Widget};

pub trait RatWidget : Widget {
    fn process_event(event: Event);
}