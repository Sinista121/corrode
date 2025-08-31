use std::{collections::HashMap, path::PathBuf};

use crate::{extenders::TextEditor::Action, Folder, SettingsCategory, TreeChild};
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
  EditContent(Action),
  ScrollNumbers(AbsoluteOffset),
  ScrollContent(AbsoluteOffset),
  FormatDocument(),
  EditorBounds(Option<iced::Rectangle>),
  ResizePanes(pane_grid::ResizeEvent),
  ToggleTerminal(),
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
  DirectoryClick(),
  SetSettingsCategory(SettingsCategory),
  ToggleSettings()
}
