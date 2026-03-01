use ratatui::style::Style;

pub fn get_style(active: bool) -> Style {
    if active {
        Style::new().white()
    } else {
        Style::new().gray()
    }
}