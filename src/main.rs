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
use wasmtime::{Caller, Engine, Instance, Linker, Module};
use windows_sys::Win32::Graphics::Dwm::{
  DWM_WINDOW_CORNER_PREFERENCE, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND, DwmSetWindowAttribute,
};

use crate::app::update::update;
use crate::app::view::view;
use crate::colors::Theme as EditorTheme;
use crate::engines::wrapper::EngineWrapper;
use crate::extenders::TextEditor;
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
mod engines {
  pub mod vim_engine;
  pub mod wrapper;
  // pub mod helix_engine;
  // pub mod kakoune_engine;
}

mod app {
  pub mod update;
  pub mod view;
}

mod langs {
  pub mod rust;
  pub mod typescript;
}

//iced_core re-export
pub use iced_core as core;
//iced_runtime re-export
pub use iced_runtime as runtime;

#[macro_use]
mod helper;
use colors::Colors;

mod extenders;
mod components {
  pub mod scrollable;
  pub mod text_editor;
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

#[derive(Debug, Clone, PartialEq)]
pub enum SettingsCategory {
  General,
  Editor,
  Appearance,
}

struct Settings {
  is_open: bool,
  category: SettingsCategory,
}

struct Editor {
  theme: Theme,
  folder: Folder,
  editor_state: EditorState,
  content: extenders::TextEditor::Content,
  pane_state: pane_grid::State<Panes>,
  panes: Vec<pane_grid::Pane>,
  terminal: Terminal,
  maximized: bool,
  local_term: LocalTerminal,
  focused_bracket: Option<((usize, usize), (usize, usize))>,
  window_id: Id,
  window_size: Size,
  window_resizing: bool,
  window_interaction: Interaction,
  window_resize_direction: Option<Direction>,
  settings: Settings,
  directory_hovered: bool,
}

#[derive(Debug, Clone)]
enum TreeChild {
  Dir {
    is_open: bool,
    is_hovered: bool,
    path: PathBuf,
    children: Vec<String>,
  },
  File {
    is_open: bool,
    is_hovered: bool,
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
const EDITOR_ROW_HEIGHT: f32 = 35.0;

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

#[derive(Clone)]
pub struct TabFile {
  path: String,
  is_open: bool,
}

#[derive(Debug, Copy, Clone)]
pub enum EditorEngine {
  Vim,
  Helix,
  Kakoune,
}

struct EditorState {
  focused: i32,
  col: i32,
  open_file: String,
  context_menu: Option<Point>,
  scroll_offset: Option<AbsoluteOffset>,
  scrollable_offset: f32,
  manual_scroll: bool,
  manual_scroll_number: bool,
  indent_lines: IndentLines,
  bounds: iced::Rectangle<f32>,
  editor_bounds: Size,
  creation_state: CreationState,
  open_file_extension: String,
  file_open: bool,
  tabs: Vec<TabFile>,
  drag_item: Option<String>,
  drag_pos: Point,
  dragging: bool,
  editor_drop_active: bool,
  dropped: bool,
  engine: Option<EngineWrapper>,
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
      editor_bounds: Size::new(0.0, 0.0),
      open_file_extension: String::new(),
      manual_scroll: false,
      manual_scroll_number: false,
      file_open: false,
      tabs: vec![],
      drag_item: None,
      dragging: false,
      dropped: false,
      drag_pos: Point { x: 0.0, y: 0.0 },
      editor_drop_active: false,
      engine: Some(EngineWrapper::new(EditorEngine::Vim)),
      scrollable_offset: 0.0,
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
  focused_line: Option<f32>,
}

impl IndentLines {
  fn new() -> Self {
    Self {
      lines: vec![],
      cache: canvas::Cache::new(),
      focused_bracket: None,
      focused_line: None,
    }
  }

  fn reset_lines(&mut self, lines: Vec<String>) {
    self.lines = lines;
    self.focused_bracket = None;
    self.focused_line = None;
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
      if let Some(focused_line) = self.focused_line {
        frame.fill_rectangle(
          Point {
            x: 0.0,
            y: LINE_HEIGHT_PX * focused_line,
          },
          Size {
            height: LINE_HEIGHT_PX,
            width: bounds.width,
          },
          canvas::Fill {
            rule: canvas::fill::Rule::NonZero,
            style: canvas::Style::Solid(Color::from_rgba(1.0, 1.0, 1.0, 0.05)),
          },
        );
      }
    });

    vec![geometry]
  }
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
                is_hovered: false,
              },
            );
          }
        }
      } else {
        tree.insert(
          epath.to_string(),
          TreeChild::File {
            path: entry_path.clone(),
            content: fs::read_to_string(entry_path).await.unwrap_or_default(),
            is_open: false,
            is_hovered: false,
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

async fn load_extensions() {
  let engine = Engine::default();
  let mut linker = Linker::new(&engine);

  // host_register_theme
  linker
    .func_wrap(
      "env",
      "host_register_theme",
      |mut caller: Caller<'_, ()>, ptr: i32, len: i32| {
        let mem = caller.get_export("memory").unwrap().into_memory().unwrap();
        let mut buf = vec![0u8; len as usize];
        mem.read(&caller, ptr as usize, &mut buf).unwrap();
        println!("🎨 Registered theme: {}", String::from_utf8_lossy(&buf));
      },
    )
    .unwrap();

  // host_apply_theme
  linker
    .func_wrap(
      "env",
      "host_apply_theme",
      |mut caller: Caller<'_, ()>, ptr: i32| {
        let mem = caller.get_export("memory").unwrap().into_memory().unwrap();
        let mut raw = [0u8; 9 * 16]; // 9 colors × RGBA f32 (16 bytes)
        mem.read(&caller, ptr as usize, &mut raw).unwrap();

        println!("Theme applied with colors:");
        for i in 0..9 {
          let offset = i * 16;
          let rgba_bytes: [u8; 16] = raw[offset..offset + 16].try_into().unwrap();

          let r = f32::from_le_bytes(rgba_bytes[0..4].try_into().unwrap());
          let g = f32::from_le_bytes(rgba_bytes[4..8].try_into().unwrap());
          let b = f32::from_le_bytes(rgba_bytes[8..12].try_into().unwrap());
          let a = f32::from_le_bytes(rgba_bytes[12..16].try_into().unwrap());

          let name = match i {
            0 => "Primary",
            1 => "Secondary",
            2 => "Dark",
            3 => "Surface",
            4 => "Scroller",
            5 => "Border",
            6 => "Background",
            7 => "Highlight",
            8 => "Indent",
            _ => "Unknown",
          };

          println!(
            "  {:<10} = rgba({:.2}, {:.2}, {:.2}, {:.2})",
            name, r, g, b, a
          );
        }
      },
    )
    .unwrap();

  let mut paths = fs::read_dir("extensions").await.unwrap();
  while let Some(entry) = paths.next_entry().await.expect("Next Extension fail.") {
    let path = entry.path();
    if path.extension().and_then(|s| s.to_str()) == Some("wasm") {
      println!("📦 Loading extension: {}", path.display());

      let module = Module::from_file(&engine, &path).unwrap();
      let mut store = wasmtime::Store::new(&engine, ());

      let instance: Instance = linker.instantiate(&mut store, &module).unwrap();

      if let Ok(on_load) = instance.get_typed_func::<(), ()>(&mut store, "on_load") {
        on_load.call(&mut store, ()).unwrap();
      } else {
        println!("⚠️  Extension {} has no `on_load`", path.display());
      }
    }
  }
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
      cursor_shape: frozen_term::CursorShape::Block,
      ..Default::default()
    });

    (
      Self {
        theme: custom_theme,
        editor_state: EditorState::new(),
        pane_state: state,
        panes: vec![pane, epane],
        content: TextEditor::Content::new(),
        terminal: Terminal::new(),
        local_term: local_term,
        focused_bracket: None,
        maximized: true,
        window_id: Id::unique(),
        window_resize_direction: None,
        window_resizing: false,
        window_size: Size::INFINITE,
        directory_hovered: false,
        window_interaction: Interaction::Pointer,
        settings: Settings {
          is_open: false,
          category: SettingsCategory::General,
        },
        folder: Folder {
          path: String::new(),
          name: String::new(),
          tree: HashMap::new(),
        },
      },
      Task::batch(vec![
        Task::perform(
          async {
            println!("[Extensions]: Initializing..");
            load_extensions().await;
          },
          |_| Message::None(),
        ),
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
