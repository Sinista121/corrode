use iced::{Color, theme::Palette};
use crate::colors::Colors;

pub fn get_palette() -> Palette {
  Palette {
    background: Color::from_rgba(0.15, 0.15, 0.15, 0.0),
    text: Colors::get_color(Colors::White),
    primary: Color::from_rgba(1.0, 0.45, 0.0, 1.0),
    danger: Colors::get_color(Colors::Red),
    success: Colors::get_color(Colors::Green),
    warning: Colors::get_color(Colors::Orange)
  }
}
