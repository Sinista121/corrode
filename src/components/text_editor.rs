use crate::core::text;
use crate::extenders::TextEditor::{Catalog, Content, TextEditor};

pub fn text_editor<'a, Message, Theme, Renderer>(
  content: &'a Content<Renderer>,
) -> TextEditor<'a, text::highlighter::PlainText, Message, Theme, Renderer>
where
  Message: Clone,
  Theme: Catalog + 'a,
  Renderer: text::Renderer,
{
  TextEditor::new(content)
}
