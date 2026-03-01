use ratatui::widgets::Widget;

use crate::tui::rat_widget::RatWidget;

struct Artists {
    
}

impl Artists {
    pub fn new() -> Self {
        Artists {  }
    }
}

impl Widget for Artists {
    fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer)
    where
        Self: Sized {
        todo!()
    }
}

impl RatWidget for Artists {
    fn process_event(event: ratatui::crossterm::event::Event) {
        todo!()
    }
}