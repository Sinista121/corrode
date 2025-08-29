use iced::widget::text_editor;
use iced::{Color, widget};

use crate::message;

pub fn editor(content: &text_editor::Content) -> iced::Element<message::Message> {
  widget::text_editor(&content)
    .on_action(message::Message::Edit)
    .placeholder("Type your code...")
    .height(50)
    .padding(10)
    .style(|_, status: text_editor::Status| match status {
      _ => text_editor::Style {
        background: iced::Background::Color(Colors::get_color(Colors::Secondary)),
        border: iced::Border {
          color: iced::Colors::get_color(Colors::Border),
          width: 2.0,
          radius: iced::border::Radius::new(iced::Pixels(5.0)),
        },
        placeholder: Color::from_rgba(1.0, 1.0, 1.0, 0.8),
        icon: Color::from_rgba(0.3, 0.67, 0.3, 0.2),
        value: Colors::get_color(Colors::White),
        selection: Color::from_rgba(1.0, 1.0, 1.0, 0.3),
      },
    })
    .into()
}
