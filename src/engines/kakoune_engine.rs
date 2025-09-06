use iced_core::text::editor::Motion;

use crate::{engines::wrapper::EngineTrait, extenders::TextEditor::Binding};

#[derive(Debug, Copy, Clone)]
enum EditorMode {
  Normal,
  Insert,
  Visual(VisualKind),
}

#[derive(Clone, Copy, Debug)]
enum VisualKind {
  CharWise,
  LineWise,
  BlockWise,
}

#[derive(Debug, Copy, Clone)]
pub struct KakouneEngine {
  mode: EditorMode,
}

impl KakouneEngine {
  pub fn new() -> Self {
    Self {
      mode: EditorMode::Normal,
    }
  }
}

impl EngineTrait for KakouneEngine {
  fn handle_key<Message>(&mut self, c: char) -> Option<Binding<Message>> {
    match self.mode {
      EditorMode::Normal => match c {
        'i' => {
          self.mode = EditorMode::Insert;
          None
        }
        'v' => {
          self.mode = EditorMode::Visual(VisualKind::BlockWise);
          None
        }
        _ => self.common_motions(c).map(Binding::Move),
      },
      EditorMode::Insert => {
        if c == '\u{1b}' {
          self.mode = EditorMode::Normal;
          None
        } else {
          // In insert mode: you’d pass the raw character to the text buffer
          None
        }
      }
      EditorMode::Visual(v) => {
        if c == '\u{1b}' {
          self.mode = EditorMode::Normal;
          None
        } else {
          // Visual behaves like Normal but with selection
          // For now reuse Normal’s motions
          self.common_motions(c).map(Binding::Select)
        }
      }
    }
  }

  fn handle_escape(&mut self) {
    self.mode = EditorMode::Normal;
  }
}

impl KakouneEngine {
  fn common_motions(&self, c: char) -> Option<Motion> {
    match c {
      'h' => Some(Motion::Left),
      'l' => Some(Motion::Right),
      'j' => Some(Motion::Down),
      'k' => Some(Motion::Up),
      '0' => Some(Motion::Home),
      '$' => Some(Motion::End),
      'w' => Some(Motion::WordRight),
      'b' => Some(Motion::WordLeft),
      'e' => Some(Motion::WordRight),
      _ => None,
    }
  }
}
