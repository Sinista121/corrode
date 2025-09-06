use crate::{
  EditorEngine,
  engines::{/*helix_engine::HelixEngine, kakoune_engine::KakouneEngine,*/ vim_engine::VimEngine,},
  extenders::TextEditor::Binding,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum VisualKind {
  CharWise,
  LineWise,
  BlockWise,
}

#[derive(Debug, Copy, Clone, PartialEq)]
pub enum EditorMode {
  Normal,
  Insert,
  Visual(VisualKind),
}

#[derive(Debug, Copy, Clone, PartialEq)]
pub enum EngineMessage {
  UpdateMode(EditorMode)
}

pub trait EngineTrait {
  fn handle_key<Message>(&self, c: char) -> Option<Binding<Message>>;
  fn handle_escape<Message>(&self) -> Option<Binding<Message>>;

}

#[derive(Debug, Copy, Clone, PartialEq)]
pub enum EngineWrapper {
  Vim(VimEngine),
  // Kakoune(KakouneEngine),
  // Helix(HelixEngine),
}

use EngineWrapper::Vim;

impl EngineWrapper {
  pub fn new(engine: EditorEngine) -> Self {
    match engine {
      //EditorEngine::Vim => Vim(VimEngine::new()),
      // EditorEngine::Kakoune => Kakoune(KakouneEngine::new()),
      // EditorEngine::Helix => Helix(HelixEngine::new()),
      _ => Vim(VimEngine::new()),
    }
  }

  pub fn handle_key<Message>(&self, c: char) -> Option<Binding<Message>> {
    match self {
      Vim(v) => v.handle_key(c),
      // Kakoune(k) => k.handle_key(c),
      // Helix(h) => h.handle_key(c),
    }
  }

  pub fn get_state(&self) -> EditorMode {
    match self {
      Vim(v) => v.state(),
    }
  }

  pub fn handle_escape<Message>(&self) -> Option<Binding<Message>> {
    match self {
      Vim(v) => v.handle_escape(),
    }
  }
}
