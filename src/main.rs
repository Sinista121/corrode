use async_recursion::async_recursion;
use iced::Size;
use iced::mouse::Interaction;
use iced::widget::scrollable::AbsoluteOffset;
use iced::widget::text::LineHeight;
use iced::widget::{canvas, pane_grid};
use iced::window::{Direction, Id};
use iced::{
  Color, Font, Point, Renderer, Subscription, Task, Theme,
  event::{self, Event},
};
use std::collections::HashMap;
use std::mem;
use std::path::PathBuf;
use tokio::fs;
use windows_sys::Win32::Graphics::Dwm::{
  DWM_WINDOW_CORNER_PREFERENCE, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND, DwmSetWindowAttribute,
};

use crate::app::update::update;
use crate::app::view::view;
use crate::extenders::TextEditor;
use crate::highlighter::Highlighter;
use crate::message::Message;
use crate::terminal::Terminal;

// mod editor;
mod colors;
mod formatter;
mod highlighter;
mod lsp;
mod message;
mod palette;
mod terminal;

mod langs {
  pub mod rust;
  pub mod typescript;
}

//iced_core re-export
pub use iced_core as core;

#[macro_use]
mod helper;
use colors::Colors;

mod extenders;
mod components {
  pub mod text_editor;
}

mod app {
  pub mod update;
  pub mod view;
}

#[derive(Debug, Clone)]
struct Folder {
  name: String,
  path: String,
  tree: HashMap<String, TreeChild>,
}

enum Panes {
  DirectoryPane,
  EditorPane,
  TerminalPane,
}

use frozen_term::{Style, local_terminal::LocalTerminal};

struct Editor {
  theme: Theme,
  folder: Folder,
  editor_state: EditorState,
  content: extenders::TextEditor::Content,
  terminal_content: extenders::TextEditor::Content,
  highlighter_instance: Highlighter,
  text_column: Vec<Vec<(String, Color)>>,
  pane_state: pane_grid::State<Panes>,
  panes: Vec<pane_grid::Pane>,
  terminal: Terminal,
  terminal_lines: Vec<String>,
  maximized: bool,
  local_term: LocalTerminal,
  focused_bracket: Option<((usize, usize), (usize, usize))>,
  window_id: Id,
  window_size: Size,
  window_resizing: bool,
  window_interaction: Interaction,
  window_resize_direction: Option<Direction>,
}

#[derive(Debug, Clone)]
enum TreeChild {
  Dir {
    is_open: bool,
    path: PathBuf,
    children: Vec<String>,
  },
  File {
    is_open: bool,
    path: PathBuf,
    content: String,
  },
  New,
}

const IBM_FONT: Font = Font {
  family: iced::font::Family::Name("IBM Plex Sans"),
  weight: iced::font::Weight::Medium,
  stretch: iced::font::Stretch::Normal,
  style: iced::font::Style::Normal,
};

const CODE_FONT: Font = Font {
  family: iced::font::Family::Name("JetBrains Mono"),
  weight: iced::font::Weight::Medium,
  stretch: iced::font::Stretch::Normal,
  style: iced::font::Style::Normal,
};

const EDITOR_FONT_SIZE: f32 = 17.0;
const LINE_HEIGHT_PX: f32 = EDITOR_FONT_SIZE + 6.0;
const LINE_HEIGHT: LineHeight = LineHeight::Absolute(iced::Pixels(LINE_HEIGHT_PX));
const EDITOR_CONTEXT_MENU_WIDTH: f32 = 200.0;
const EDITOR_CONTEXT_MENU_HEIGHT: f32 = 150.0;
const EDITOR_INDENT_SIZE: f32 = 2.0;

#[derive(Clone, Debug)]
struct CreationData {
  format: String,
  content: String,
}

#[derive(Clone, Debug)]
struct CreationState {
  folder: String,
  data: Option<CreationData>,
}

struct EditorState {
  focused: i32,
  col: i32,
  open_file: String,
  context_menu: Option<Point>,
  scroll_offset: Option<AbsoluteOffset>,
  indent_lines: IndentLines,
  bounds: iced::Rectangle<f32>,
  creation_state: CreationState,
}

impl EditorState {
  fn new() -> Self {
    Self {
      focused: -1,
      col: -1,
      open_file: String::new(),
      context_menu: None,
      scroll_offset: None,
      indent_lines: IndentLines::new(),
      bounds: iced::Rectangle::default(),
      creation_state: CreationState {
        folder: String::new(),
        data: None,
      },
    }
  }

  fn update_scroll_offset(&mut self, offset: Option<AbsoluteOffset>) {
    self.scroll_offset = offset;
  }

  fn update_context_menu(&mut self, pos: Option<Point>) {
    self.context_menu = pos;
  }

  fn update_col(&mut self, i: i32) {
    self.col = i;
  }

  fn update_focused(&mut self, i: i32) {
    self.focused = i;
  }
}

struct IndentLines {
  lines: Vec<String>,
  cache: canvas::Cache,
  focused_bracket: Option<((usize, usize), (usize, usize))>,
}

impl IndentLines {
  fn new() -> Self {
    Self {
      lines: vec![],
      cache: canvas::Cache::new(),
      focused_bracket: None,
    }
  }

  fn redraw(&mut self) {
    self.cache.clear();
  }
}

fn get_indent(line: &String) -> i32 {
  let mut indent_level = 0;
  let mut line_copy = line.as_str();
  let indent_size = EDITOR_INDENT_SIZE as usize;

  while line_copy.starts_with(&" ".repeat(indent_size)) {
    indent_level += 1;
    line_copy = &line_copy[indent_size..line_copy.len()];
  }

  indent_level
}

impl<Message> canvas::Program<Message> for IndentLines {
  type State = ();

  fn draw(
    &self,
    _: &Self::State,
    renderer: &Renderer,
    _: &iced::Theme,
    bounds: iced::Rectangle,
    _: iced_core::mouse::Cursor,
  ) -> Vec<canvas::Geometry> {
    let geometry = self.cache.draw(renderer, bounds.size(), |frame| {
      let indent_width = 1.0;
      let stroke = canvas::Stroke {
        width: indent_width,
        style: canvas::stroke::Style::Solid(Colors::get_color(Colors::Secondary)),
        line_cap: canvas::LineCap::Butt,
        line_join: canvas::LineJoin::Miter,
        line_dash: canvas::LineDash::default(),
      };

      let mut last_indent_level = 0;

      for (i, line) in self.lines.iter().enumerate() {
        let indent_size = EDITOR_INDENT_SIZE as usize;
        let line_height = LINE_HEIGHT_PX;

        let mut indent_level = get_indent(line);
        if line.len() == 0 {
          indent_level = last_indent_level;
        }

        for level in 0..indent_level {
          let mut x = ((level as f32) * (EDITOR_FONT_SIZE * 0.64) * indent_size as f32).round();
          if x == 0.0 {
            x += indent_width;
          }

          let y1 = i as f32 * line_height;
          let y2 = y1 + line_height;

          let path = canvas::Path::line(Point::new(x, y1), Point::new(x, y2));

          if let Some(bracket) = self.focused_bracket {
            let line = &self.lines[bracket.0.0];
            let indent = get_indent(line);

            if i > bracket.0.0 && i < bracket.1.0 && level == indent {
              frame.stroke(
                &path,
                stroke.with_color(Colors::get_color(Colors::IndentHighlight)),
              )
            } else {
              frame.stroke(&path, stroke);
            }
          } else {
            frame.stroke(&path, stroke);
          }
        }

        last_indent_level = indent_level;
      }
    });

    vec![geometry]
  }
}

fn vec_to_string(row: &Vec<(String, Color)>) -> String {
  let mut line = String::new();
  for span in row {
    line.push_str(&span.0);
  }

  line
}

fn get_text_column<'a>(
  highlighter: &'a mut Highlighter,
  editor_state: &'a EditorState,
  content: &'a extenders::TextEditor::Content,
  text_column: &'a Vec<Vec<(String, Color)>>,
) -> Vec<Vec<(String, Color)>> {
  println!("[HIGHLIGHTER]: Highlighting...");
  let focused = editor_state.focused;
  println!("FOCUSED LINE: {:?}", focused);

  let mut column = vec![];

  fn empty_highlight() -> Vec<(String, Color)> {
    vec![(String::new(), Colors::get_color(Colors::White))]
  }

  if text_column.len() > 0 {
    for (index, row) in text_column.iter().enumerate() {
      let nth = content.lines().nth(index);
      if let Some(hline) = nth {
        column.push(if focused != (index as i32) {
          row.to_owned()
        } else {
          let highlight_result =
            Highlighter::highlight_code(highlighter, index, (hline.text).to_string());
          if highlight_result.len() == 0 {
            empty_highlight()
          } else {
            highlight_result
          }
        })
      }
    }
  } else {
    for i in 0..content.lines().count() {
      let nth = content.lines().nth(i);
      if let Some(line) = nth {
        let parsed_line = (line.text).to_string();
        column.push(if parsed_line.len() == 0 {
          empty_highlight()
        } else {
          Highlighter::highlight_code(highlighter, i, parsed_line)
        })
      }
    }
  }

  println!("[HIGHLIGHTER]: Highlight Complete");
  column
}

#[async_recursion]
async fn read_d(tree: &mut HashMap<String, TreeChild>, path: &PathBuf) -> Vec<String> {
  let mut directory = fs::read_dir(path).await.expect("ERR reading directory");
  let ignore = vec![".git", "node_modules", ".next", "target"];
  let mut children: Vec<String> = vec![];

  while let Some(entry) = directory.next_entry().await.expect("Next item fail") {
    let entry_path = entry.path();
    if let Some(epath) = entry_path.to_str() {
      children.push(epath.to_string());

      if entry_path.is_dir() {
        if let Some(dname) = entry_path.file_name().and_then(|d| d.to_str()) {
          if !ignore.contains(&dname) {
            // println!("Directory: {}", entry_path.display());
            let dir_children = read_d(tree, &entry_path).await;
            tree.insert(
              epath.to_string(),
              TreeChild::Dir {
                path: entry_path,
                children: dir_children,
                is_open: false,
              },
            );
          }
        }
      } else {
        // println!("File: {}", entry_path.display());
        tree.insert(
          epath.to_string(),
          TreeChild::File {
            path: entry_path.clone(),
            content: fs::read_to_string(entry_path).await.unwrap_or_default(),
            is_open: false,
          },
        );
      }
    }
  }

  children
}

async fn get_directory_tree(folder_path: &PathBuf) -> HashMap<String, TreeChild> {
  let mut tree = HashMap::new();
  read_d(&mut tree, folder_path).await;
  tree
}

impl Editor {
  fn new() -> (Self, Task<Message>) {
    let custom_theme = iced::Theme::custom(String::from("ide_theme"), palette::get_palette());
    let (mut state, pane) = pane_grid::State::<Panes>::new(Panes::DirectoryPane);

    let (epane, esplit) = state
      .split(pane_grid::Axis::Vertical, pane, Panes::EditorPane)
      .unwrap();

    state.resize(esplit, 0.2);

    let (mut local_term, task) = LocalTerminal::start(|_, _| false);

    local_term.set_style(Style {
      background_color: Colors::get_color(Colors::Background),
      line_height: LINE_HEIGHT,
      text_size: None,
      padding: iced::Padding::from(10),
      foreground_color: Colors::get_color(Colors::White),
      font: CODE_FONT,
      ..Default::default()
    });

    (
      Self {
        theme: custom_theme,
        editor_state: EditorState::new(),
        highlighter_instance: Highlighter::new(),
        text_column: vec![],
        pane_state: state,
        panes: vec![pane, epane],
        content: TextEditor::Content::new(),
        terminal_content: TextEditor::Content::new(),
        terminal: Terminal::new(),
        terminal_lines: vec![],
        local_term: local_term,
        focused_bracket: None,
        maximized: true,
        window_id: Id::unique(),
        window_resize_direction: None,
        window_resizing: false,
        window_size: Size::INFINITE,
        window_interaction: Interaction::Pointer,
        folder: Folder {
          path: String::new(),
          name: String::new(),
          tree: HashMap::new(),
        },
      },
      Task::batch(vec![
        task.map(Message::Terminal),
        iced::window::get_latest().and_then(|id| {
          iced::window::run_with_handle::<Message>(id, move |handle| match handle.as_ref() {
            iced::window::raw_window_handle::RawWindowHandle::Win32(h) => {
              let hwnd = h.hwnd;
              let preference = DWMWCP_ROUND;

              unsafe {
                DwmSetWindowAttribute(
                  hwnd.into(),
                  DWMWA_WINDOW_CORNER_PREFERENCE as u32,
                  &(preference as DWM_WINDOW_CORNER_PREFERENCE) as *const _ as _,
                  mem::size_of::<DWM_WINDOW_CORNER_PREFERENCE>() as _,
                );
              }

              println!("WINDOW ID: {}", id);
              Message::SetWindowId(id)
            }
            _ => Message::SetWindowId(id),
          })
        }),
      ]),
    )
  }

  fn get_content_lines(&self) -> Vec<String> {
    self
      .content
      .lines()
      .map(|line| line.text.to_string())
      .collect::<Vec<String>>()
  }

  fn update(&mut self, message: Message) -> Task<Message> {
    update(self, message)
  }

  fn title(&self) -> String {
    String::from("Corrode")
  }

  fn theme(&self) -> Theme {
    self.theme.clone()
  }

  fn subscription(&self) -> Subscription<Message> {
    Subscription::batch([
      event::listen().map(Message::Event),
      event::listen_with(|event, _, _| match event {
        Event::Mouse(mouse_event) => match mouse_event {
          iced::mouse::Event::ButtonPressed(_) => Some(Message::MouseClick()),
          _ => None,
        },
        _ => None,
      }),
    ])
  }

  fn view(&self) -> iced::Element<'_, Message> {
    view(self)
  }
}

fn main() -> iced::Result {
  let img = image::open("logo.png")
    .expect("Failed to open image")
    .to_rgba8();

  let app = iced::application(Editor::new, Editor::update, Editor::view)
    .title(Editor::title)
    .theme(Editor::theme)
    .subscription(Editor::subscription)
    .font(include_bytes!("../fonts/IBM-M.ttf").as_slice())
    .font(include_bytes!("../fonts/Code-M.ttf").as_slice())
    .font(include_bytes!("../fonts/Manrope-M.ttf").as_slice())
    .default_font(IBM_FONT)
    .window(iced::window::Settings {
      maximized: true,
      decorations: false,
      icon: Some(
        iced::window::icon::from_rgba(img.to_vec(), img.width(), img.height())
          .expect("Failed to load logo!"),
      ),
      ..Default::default()
    });

  app.run()
}
