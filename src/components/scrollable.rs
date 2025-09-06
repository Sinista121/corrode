use iced::Element;

use crate::extenders::Scrollable::{Scrollable, Catalog};

pub fn scrollable<'a, Message, Theme, Renderer>(
  offset: f32,
  content: impl Into<Element<'a, Message, Theme, Renderer>>,
) -> Scrollable<'a, Message, Theme, Renderer>
where
  Theme: Catalog + 'a,
  Renderer: iced_core::Renderer,
{
  Scrollable::new(content, offset)
}
