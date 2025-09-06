use iced_core::text::editor::Motion;

use crate::{
  engines::wrapper::{EditorMode, EngineMessage, EngineTrait, EngineWrapper, VisualKind},
  extenders::TextEditor::Binding,
};

#[derive(Debug, Copy, Clone, PartialEq)]
pub struct VimEngine {
  pub mode: EditorMode,
}

impl VimEngine {
  pub fn new() -> Self {
    Self {
      mode: EditorMode::Normal,
    }
  }
}

impl EngineTrait for VimEngine {
  fn handle_key<Message>(&self, c: char) -> Option<Binding<Message>> {
    let mut binding = None;

    match self.mode {
      EditorMode::Normal => match c {
        'i' | 'a' | 'o' => {
          println!("YES HM.. {c}");
          binding = Some(Binding::UpdateEngine(EngineMessage::UpdateMode(
            EditorMode::Insert,
          )));
        }
        'v' => {
          binding = Some(Binding::UpdateEngine(EngineMessage::UpdateMode(
            EditorMode::Visual(VisualKind::CharWise),
          )));
        }
        _ => binding = self.common_motions(c).map(Binding::Move),
      },
      EditorMode::Insert => {
        binding = Some(Binding::Insert(c));
      }
      EditorMode::Visual(v) => binding = self.common_motions(c).map(Binding::Select),
    }

    binding
  }

  fn handle_escape<Message>(&self) -> Option<Binding<Message>> {
    Some(Binding::UpdateEngine(EngineMessage::UpdateMode(
      EditorMode::Normal,
    )))
  }
}

impl VimEngine {
  pub fn state(&self) -> EditorMode {
    self.mode
  }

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
