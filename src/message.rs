use std::{collections::HashMap, path::PathBuf, sync::Arc};

use crate::{extenders::TextEditor::Action, Folder, TreeChild};
use frozen_term::local_terminal;
use iced::{
  mouse::Interaction, widget::{pane_grid, scrollable::AbsoluteOffset}, window::{Direction, Id}, Event
};

#[derive(Clone, Debug)]
pub enum Message {
  Callable(fn() -> Message),
  GetFolderDirectory(String, PathBuf),
  SetFolder(Folder),
  OpenFolder(String),
  OpenFile(String, String),
  Creation(String),
  None(),
  EditContent(Action, bool),
  TerminalContent(Action),
  ScrollNumbers(AbsoluteOffset),
  ScrollContent(AbsoluteOffset),
  FormatDocument(),
  EditorBounds(Option<iced::Rectangle>),
  ResizePanes(pane_grid::ResizeEvent),
  ToggleTerminal(),
  UpdateTerminalLines(String),
  Event(Event),
  Terminal(local_terminal::Message),
  SetWindowId(Id),
  UpdateResize(Interaction, Option<Direction>),
  CreationContent(String),
  Create(String),
  EditTree(HashMap<String, TreeChild>),
  CloseWindow(),
  ResizeWindow(),
  ResizeRelease(),
  DragStart(),
  MinimizeWindow(),
  ToggleMaximize(),
  MouseClick(), 
  WatcherInfo(notify::Event),
  WatcherResult(Result<(), std::fmt::Error>),
  DirectoryClick()//AbortTerminal(),
                  // Terminal(frozen_term::Message),
                  // ShellOpened(Arc<(PtyProcess, Receiver<Vec<u8>>)>),
                  // ShellOutput(Vec<u8>),
                  // ShellClosed(),
                  // Terminal(iced_term::Event)
}
