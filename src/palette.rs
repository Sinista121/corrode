use crate::colors::Colors;
use iced::{Color, theme::Palette};

pub fn get_palette() -> Palette {
  Palette {
    background: Color::from_rgba(0.15, 0.15, 0.15, 0.2),
    text: Colors::White.get_color(),
    primary: Colors::Highlight.get_color(),
    danger: Colors::Red.get_color(),
    success: Colors::Green.get_color(),
    warning: Colors::Orange.get_color(),
  }
}
