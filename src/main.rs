#![cfg_attr(
  all(not(debug_assertions), target_os = "windows"),
  windows_subsystem = "windows"
)]

use async_recursion::async_recursion;
use iced::advanced::graphics::geometry;
use iced::mouse::Interaction;
use iced::widget::scrollable::AbsoluteOffset;
use iced::widget::text::LineHeight;
use iced::widget::{self, canvas, markdown, pane_grid};
use iced::window::{Direction, Id};
use iced::{
  Color, Font, Point, Renderer, Subscription, Task, Theme,
  event::{self, Event},
};
use iced::{Element, Size};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::mem;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;
use tokio::fs;
use tokio::sync::Mutex;
use wasmtime::{Caller, Engine, Instance, Linker, Module};
use windows_sys::Win32::Graphics::Dwm::{
  DWM_WINDOW_CORNER_PREFERENCE, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND, DwmSetWindowAttribute,
};

use crate::app::update::update;
use crate::app::view::view;
use crate::engines::wrapper::EngineWrapper;
use crate::extenders::TextEditor;
use crate::helper::get_path;
use crate::highlighter::Highlighter;
use crate::lsp::LspServer;
use crate::message::Message;

// mod editor;
mod colors;
mod formatter;
mod highlighter;
mod icon;
mod lsp;
mod message;
mod palette;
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
  // pub mod typescript;
}

//iced_core re-export
pub use iced_core as core;
//iced_runtime re-export
pub use iced_runtime as runtime;

#[macro_use]
mod helper;
use colors::Colors;

mod semantics;

mod extenders;
mod components {
  pub mod pick_list;
  pub mod scrollable;
  pub mod text_editor;
}

#[derive(Debug, Clone)]
pub struct Folder {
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

#[derive(Debug, Clone, serde::Deserialize)]
struct ExtensionData {
  id: String,
  name: String,
  description: String,
  author: String,
  categories: Vec<String>,
  version: String,
  verified: bool,
  repository: String,
  download_url: String,
  icon_url: String,
}

struct Extensions {
  is_open: bool,
  results: Vec<ExtensionData>,
  extension_icons: HashMap<String, widget::image::Handle>,
  installing_queue: HashSet<String>,
  installed: HashSet<String>,
}

struct Editor {
  theme: Theme,
  folder: Folder,
  editor_state: EditorState,
  content: extenders::TextEditor::Content,
  pane_state: pane_grid::State<Panes>,
  panes: Vec<pane_grid::Pane>,
  maximized: bool,
  local_term: LocalTerminal,
  focused_bracket: Option<((usize, usize), (usize, usize))>,
  window_id: Id,
  window_size: Size,
  window_resizing: bool,
  window_interaction: Interaction,
  window_resize_direction: Option<Direction>,
  settings: Settings,
  extensions: Extensions,
  directory_hovered: bool,
  lsp_server: Option<Arc<Mutex<LspServer>>>,
}

#[derive(Debug, Clone)]
pub enum TreeChild {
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
    version: u32,
    unsaved: bool,
  },
  New,
}

const IBM_FONT: Font = Font {
  family: iced::font::Family::Name("IBM Plex Sans"),
  weight: iced::font::Weight::Medium,
  stretch: iced::font::Stretch::Normal,
  style: iced::font::Style::Normal,
};

const EMOJI_FONT: Font = Font::with_name("emoticons");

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

#[derive(Debug)]
pub struct HoverData {
  pub value: String,
  pub range: (u32, u32),
  pub line: u32,
  pub point: Point,
  pub markdown_data: Vec<iced::widget::markdown::Item>,
}

struct EditorState {
  focused: i32,
  col: i32,
  open_file: String,
  last_open: String,
  context_menu: Option<Point>,
  scroll_offset: Option<AbsoluteOffset>,
  scrollable_offset: f32,
  manual_scroll: bool,
  manual_scroll_number: bool,
  canvas: EditorCanvas,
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
  mouse_pos: Point,
  last_mouse_move: Instant,
  hover_data: Option<HoverData>,
  diagnostics: HashMap<String, Vec<DiagnosticData>>,
  hover_markdown_bounds: iced::Rectangle<f32>,
  hover_markdown_point: Point,
  hover_markdown_hovered: bool,
  completion_data: Option<Vec<CompletionChoice>>,
  completion_selection: Option<CompletionChoice>,
  completion_point: Point,
  completion_text: String,
  markdown_highlighter: RefCell<Highlighter>,
}

impl EditorState {
  fn new() -> Self {
    Self {
      focused: -1,
      col: -1,
      open_file: String::new(),
      last_open: String::new(),
      context_menu: None,
      scroll_offset: Some(AbsoluteOffset { x: 0.0, y: 0.0 }),
      canvas: EditorCanvas::new(),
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
      mouse_pos: Point { x: 0.0, y: 0.0 },
      last_mouse_move: Instant::now(),
      hover_data: None,
      diagnostics: HashMap::new(),
      hover_markdown_bounds: iced::Rectangle::default(),
      hover_markdown_point: Point::new(0.0, 0.0),
      hover_markdown_hovered: false,
      markdown_highlighter: RefCell::new(Highlighter::new()),
      completion_data: None,
      completion_selection: None,
      completion_point: Point::new(0.0, 0.0),
      completion_text: String::new(),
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

#[derive(Clone)]
pub struct DiagnosticData {
  message: String,
  line: f32,
  range: (f32, f32),
  severity: u32,
}

struct EditorCanvas {
  lines: Vec<String>,
  cache: canvas::Cache,
  focused_bracket: Option<((usize, usize), (usize, usize))>,
  focused_line: Option<f32>,
  hover_data: Option<(u32, (u32, u32))>,
  diagnostics: Option<Vec<DiagnosticData>>,
}

impl EditorCanvas {
  fn new() -> Self {
    Self {
      lines: vec![],
      cache: canvas::Cache::new(),
      focused_bracket: None,
      focused_line: None,
      hover_data: None,
      diagnostics: None,
    }
  }

  fn set_hover_data(&mut self, hover_data: Option<(u32, (u32, u32))>) {
    self.hover_data = hover_data;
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

impl<Message> canvas::Program<Message> for EditorCanvas {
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

      if let Some(diagnostics) = &self.diagnostics {
        for diag in diagnostics {
          if diag.severity <= 2 {
            let underline_path = canvas::Path::new(|builder| {
              let scale_factor = 10.25;
              let start_x = diag.range.0 * scale_factor;
              let end_x = diag.range.1 * scale_factor;
              let y = diag.line * LINE_HEIGHT_PX;

              builder.move_to(Point::new(start_x, y));

              let amplitude = 3.0;
              let wavelength = 8.0;

              let mut x = start_x;

              while x <= end_x {
                let mid_x = x + wavelength / 2.0;
                builder.quadratic_curve_to(
                  Point::new(x + wavelength / 4.0, y - amplitude),
                  Point::new(mid_x, y),
                );

                let next_x = x + wavelength;
                builder.quadratic_curve_to(
                  Point::new(mid_x + wavelength / 4.0, y + amplitude),
                  Point::new(next_x, y),
                );

                x = next_x;
              }
            });

            frame.stroke(
              &underline_path,
              canvas::Stroke {
                style: geometry::Style::Solid(if diag.severity == 1 {
                  Colors::Red.get_color()
                } else {
                  Colors::Orange.get_color()
                }),
                ..Default::default()
              },
            );
          } else {
            let circle_path = canvas::Path::new(|builder| {
              let start_x = diag.range.0 * 10.0;
              // let end_x = diag.range.1 * 10.0;
              let y = diag.line * LINE_HEIGHT_PX;
              let radii = 1.5;
              let diameter = radii * 2.0;

              builder.move_to(Point::new(start_x, y));

              for i in 0..3 {
                let float_i = i as f32;
                builder.circle(
                  Point::new(
                    start_x + ((float_i + 1.0) * diameter) + (float_i * radii),
                    y,
                  ),
                  radii,
                );
              }
            });

            frame.fill(
              &circle_path,
              canvas::Fill {
                style: geometry::Style::Solid(Colors::White.get_color()),
                ..Default::default()
              },
            );
          }
        }
      }

      if let Some(hover_data) = &self.hover_data {
        frame.fill_rectangle(
          Point {
            x: (EDITOR_FONT_SIZE * 0.6) * (hover_data.1.0 as f32),
            y: LINE_HEIGHT_PX * (hover_data.0 as f32),
          },
          Size {
            height: LINE_HEIGHT_PX,
            width: (EDITOR_FONT_SIZE * 0.6) * ((hover_data.1.1 - hover_data.1.0) as f32),
          },
          canvas::Fill {
            rule: canvas::fill::Rule::NonZero,
            style: canvas::Style::Solid(Color::from_rgba(0.9, 0.9, 0.9, 0.1)),
          },
        );
      }
    });

    vec![geometry]
  }
}

#[derive(Debug, Clone, PartialEq)]
pub struct CompletionChoice {
  pub label: String,
  pub kind: CompletionKind,
}

#[derive(Debug, Clone, PartialEq)]
pub enum CompletionKind {
  Struct,
  Function,
  Module,
  Variable,
}

impl std::fmt::Display for CompletionChoice {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    let icon = match self.kind {
      CompletionKind::Struct => "🛠️",
      CompletionKind::Function => "🔧",
      CompletionKind::Module => "📦",
      CompletionKind::Variable => "🔹",
    };

    write!(f, "{} {}", icon, self.label)
  }
}

pub struct CustomMarkdownViewer<'a> {
  highlighter: &'a RefCell<Highlighter>,
}

impl<'a> markdown::Viewer<'a, Message> for CustomMarkdownViewer<'a> {
  fn on_link_click(url: markdown::Uri) -> Message {
    Message::MarkdownUrl(url)
  }

  fn code_block(
    &self,
    _settings: markdown::Settings,
    language: Option<&'a str>,
    code: &'a str,
    _lines: &'a [markdown::Text],
  ) -> Element<'a, Message> {
    // let mut highlighter = Highlighter::new();
    let mut highlighter = self.highlighter.borrow_mut();
    highlighter.set_extension(language.unwrap_or("rs"));

    let mut code_column = widget::column![];

    for line in code.lines() {
      let highlights = highlighter.highlight_code(0, line.to_string());
      let mut line_row = widget::row![];

      for highlight in highlights {
        line_row = line_row.push(
          widget::text!("{}", highlight.0)
            .line_height(LINE_HEIGHT)
            .font(CODE_FONT)
            .style(move |_| widget::text::Style {
              color: Some(highlight.1),
            }),
        )
      }

      code_column = code_column.push(line_row)
    }

    widget::container(code_column).into()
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
            version: 1,
            unsaved: false,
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

async fn load_extensions() -> HashSet<String> {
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

  // ===== VISUAL EXTENSION FUNCTIONS =====

  //update file content
  // linker
  //   .func_wrap(
  //     "env",
  //     "host_update_file_content",
  //     |mut caller: Caller<'_, ()>, ptr: i32, len: i32| {
  //       let mem = caller.get_export("memory").unwrap().into_memory().unwrap();
  //       let mut buf = vec![0u8; len as usize];
  //       mem.read(&caller, ptr as usize, &mut buf).unwrap();

  //       let new_content = String::from_utf8_lossy(&buf);
  //       println!("✏️  Extension updated content: {} bytes", new_content.len());
  //       // Update your editor buffer - user saves manually
  //     },
  //   )
  //   .unwrap();

  // // host_show_notification - visual extension shows a message
  // linker
  //   .func_wrap(
  //     "env",
  //     "host_show_notification",
  //     |mut caller: Caller<'_, ()>, msg_ptr: i32, msg_len: i32, level: i32| {
  //       let mem = caller.get_export("memory").unwrap().into_memory().unwrap();
  //       let mut buf = vec![0u8; msg_len as usize];
  //       mem.read(&caller, msg_ptr as usize, &mut buf).unwrap();

  //       let message = String::from_utf8_lossy(&buf);
  //       let level_str = match level {
  //         0 => "INFO",
  //         1 => "WARNING",
  //         2 => "ERROR",
  //         _ => "UNKNOWN",
  //       };

  //       println!("🔔 [{}] {}", level_str, message);
  //     },
  //   )
  //   .unwrap();

  use corrode_abi::{LspLaunchConfig, Platform};

  //host_get_platform
  linker
    .func_wrap("env", "host_get_platform", || -> i32 {
      let platform = match (std::env::consts::OS, std::env::consts::ARCH) {
        ("linux", "x86_64") => Platform::LinuxX64,
        ("linux", "aarch64") => Platform::LinuxArm64,
        ("macos", "x86_64") => Platform::MacosX64,
        ("macos", "aarch64") => Platform::MacosArm64,
        ("windows", "x86_64") => Platform::WindowsX64,
        ("windows", "aarch64") => Platform::WindowsArm64,
        _ => Platform::Unknown,
      };
      platform as i32
    })
    .unwrap();

  //host_start_lsp
  linker
    .func_wrap(
      "env",
      "host_start_lsp",
      |mut caller: Caller<'_, ()>, config_ptr: i32| {
        let mem = caller.get_export("memory").unwrap().into_memory().unwrap();

        let mut raw = [0u8; std::mem::size_of::<LspLaunchConfig>()];
        mem.read(&caller, config_ptr as usize, &mut raw).unwrap();

        let config: LspLaunchConfig = unsafe { std::ptr::read(raw.as_ptr() as *const _) };
        let mut buf = vec![0u8; config.language_len];

        println!("LSP CONFIG: {}", config.language_len);

        match mem.read(&caller, config.language_ptr as usize, &mut buf) {
          Ok(_) => {
            let language = String::from_utf8_lossy(&buf);
            let id = 1;

            println!("🚀 Started LSP `{}` (id = {})", language, id);
            return Ok(());
          }
          Err(e) => {
            println!("Failed to read WASM memory: {:?}", e);
            return Ok(());
          }
        }
      },
    )
    .unwrap();

  let extensions_dir = get_path(String::from("extensions"));
  let mut paths = fs::read_dir(&extensions_dir).await.unwrap();
  let mut installed_extensions = HashSet::new();

  while let Some(entry) = paths.next_entry().await.expect("Next Extension fail.") {
    let path = entry.path();
    if path.extension().and_then(|s| s.to_str()) == Some("wasm") {
      println!("📦 Loading extension: {}", path.display());

      installed_extensions.insert(
        entry
          .file_name()
          .into_string()
          .unwrap()
          .replace(".wasm", ""),
      );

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

  installed_extensions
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
        local_term: local_term,
        focused_bracket: None,
        maximized: true,
        window_id: Id::unique(),
        window_resize_direction: None,
        window_resizing: false,
        window_size: Size::INFINITE,
        directory_hovered: false,
        window_interaction: Interaction::Pointer,
        lsp_server: None,
        settings: Settings {
          is_open: false,
          category: SettingsCategory::General,
        },
        extensions: Extensions {
          is_open: false,
          results: vec![],
          extension_icons: HashMap::new(),
          installing_queue: HashSet::new(),
          installed: HashSet::new(),
        },
        folder: Folder {
          path: String::new(),
          name: String::new(),
          tree: HashMap::new(),
        },
      },
      Task::batch(vec![
        Task::perform(
          async move {
            println!("[Extensions]: Initializing..");
            return load_extensions().await;
          },
          |ext| Message::InstalledExtensionList(ext),
        ),
        task.map(Message::Terminal),
        iced::window::latest()
          .and_then(iced::window::scale_factor)
          .map(|factor| dbg!(factor))
          .discard(),
        iced::window::latest().and_then(|id| {
          iced::window::run::<Message>(id, move |handle| match handle.window_handle().unwrap().as_raw() {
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
    view::view(self)
  }
}

fn main() -> iced::Result {
  let log_path = std::env::current_exe()
    .ok()
    .and_then(|p| p.parent().map(|p| p.join("startup.log")))
    .unwrap_or_else(|| std::path::PathBuf::from("startup.log"));

  let mut log = std::fs::File::create(&log_path).unwrap();
  use std::io::Write;

  writeln!(log, "=== APP STARTED ===").unwrap();
  writeln!(log, "Exe: {:?}", std::env::current_exe()).unwrap();
  writeln!(log, "Initializing app...").unwrap();

  log.flush().unwrap();

  let exe_dir = std::env::current_exe()
    .unwrap()
    .parent()
    .unwrap()
    .to_path_buf();

  let logo_path = if let Ok(manifest_dir) = std::env::var("CARGO_MANIFEST_DIR") {
    std::path::PathBuf::from(manifest_dir).join("logo.png")
  } else {
    exe_dir.join("logo.png")
  };

  let img = match image::open(&logo_path) {
    Ok(img) => {
      writeln!(log, "Logo loaded successfully!").unwrap();
      log.flush().unwrap();
      img.to_rgba8()
    }
    Err(e) => {
      writeln!(log, "Failed to load logo: {:?}", e).unwrap();
      log.flush().unwrap();
      panic!("Cannot load logo");
    }
  };

  log.flush().unwrap();

  let app = iced::application(Editor::new, Editor::update, Editor::view)
    .title(Editor::title)
    .theme(Editor::theme)
    .subscription(Editor::subscription)
    .font(include_bytes!("../fonts/IBM-M.ttf").as_slice())
    .font(include_bytes!("../fonts/Code-M.ttf").as_slice())
    .font(include_bytes!("../fonts/Manrope-M.ttf").as_slice())
    .font(include_bytes!("../fonts/Emoticons.ttf").as_slice())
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
