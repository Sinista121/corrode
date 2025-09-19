use std::borrow::Borrow;

use iced::overlay;

use crate::extenders::PickList::{Catalog, PickList};

pub fn pick_list<'a, T, L, V, Message, Theme, Renderer>(
  options: L,
  selected: Option<V>,
  on_selected: impl Fn(T) -> Message + 'a,
) -> PickList<'a, T, L, V, Message, Theme, Renderer>
where
  T: ToString + PartialEq + Clone + 'a,
  L: Borrow<[T]> + 'a,
  V: Borrow<T> + 'a,
  Message: Clone,
  Theme: Catalog + overlay::menu::Catalog,
  Renderer: iced::advanced::text::Renderer,
{
  PickList::new(options, selected, on_selected)
}
