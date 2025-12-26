use crate::core::text;
use crate::engines::wrapper::EngineWrapper;
use crate::extenders::TextEditor::{Catalog, Content, TextEditor};

pub fn text_editor<'a, Message, Theme, Renderer>(
  content: &'a Content<Renderer>,
  engine: &'a Option<EngineWrapper>,
  is_modal: bool,
  focused: bool,
) -> TextEditor<'a, text::highlighter::PlainText, Message, Theme, Renderer>
where
  Message: Clone,
  Theme: Catalog + 'a,
  Renderer: text::Renderer,
{
  TextEditor::new(content, engine, is_modal, focused)
}
