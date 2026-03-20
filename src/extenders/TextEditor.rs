use crate::colors::Colors;
use crate::core::alignment;
use crate::core::clipboard::{self, Clipboard};
use crate::core::input_method;
use crate::core::keyboard;
use crate::core::keyboard::key;
use crate::core::layout::{self, Layout};
use crate::core::mouse;
use crate::core::renderer;
use crate::core::text::editor::{Cursor, Editor as _};
use crate::core::text::highlighter::{self, Highlighter};
use crate::core::text::{self, LineHeight, Text, Wrapping};
use crate::core::time::{Duration, Instant};
use crate::core::widget::operation;
use crate::core::widget::{self, Widget};
use crate::core::window;
use crate::core::{
  Background, Border, Color, Element, Event, InputMethod, Length, Padding, Pixels, Point,
  Rectangle, Shell, Size, SmolStr, Theme, Vector,
};
use crate::engines::wrapper::{EditorMode, EngineMessage, EngineWrapper};
use crate::extenders::Click::{Click, Kind};
use crate::extenders::Highlighter::CustomHighlighter;
use crate::{CODE_FONT, EDITOR_FONT_SIZE, EDITOR_INDENT_SIZE, LINE_HEIGHT_PX, get_indent};

use std::borrow::Cow;
use std::cell::RefCell;
use std::fmt;
use std::ops::DerefMut;
use std::ops::Range;
use std::sync::Arc;

use iced::advanced::graphics::text::Paragraph;
use iced::border::Radius;
use iced::widget::text_editor::{Action as TAction, Motion};

use iced_core::text::editor::Selection;
pub use text::editor::{Edit, Line, LineEnding};

#[derive(Clone, Debug)]
pub enum Action {
  /// Apply a [`Motion`].
  Move(Motion),
  /// Select text with a given [`Motion`].
  Select(Motion),
  /// Select the word at the current cursor.
  SelectWord,
  /// Select the line at the current cursor.
  SelectLine,
  /// Select the entire buffer.
  SelectAll,
  /// Perform an [`Edit`].
  Edit(Edit),
  /// Click the [`Editor`] at the given [`Point`].
  Click(Point),
  /// Right Click the [`Editor`] at the given [`Point`].
  RightClick(Point),
  /// Drag the mouse on the [`Editor`] to the given [`Point`].
  Drag(Point),
  /// Move/Hover the mouse on the [`Editor`] to the given [`Point`].
  Mouse(Point),
  // Gives the editor bounds.
  Bounds(Size),
  /// Update the text engine.
  UpdateEngine(EngineMessage),
  /// Scroll the [`Editor`] a certain amount of lines.
  Scroll {
    /// The amount of lines to scroll.
    lines: i32,
  },
}

/// A cursor movement.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum _TMotion {
  /// Move left.
  Left,
  /// Move right.
  Right,
  /// Move up.
  Up,
  /// Move down.
  Down,
  /// Move to the left boundary of a word.
  WordLeft,
  /// Move to the right boundary of a word.
  WordRight,
  /// Move to the start of the line.
  Home,
  /// Move to the end of the line.
  End,
  /// Move to the start of the previous window.
  PageUp,
  /// Move to the start of the next window.
  PageDown,
  /// Move to the start of the text.
  DocumentStart,
  /// Move to the end of the text.
  DocumentEnd,
}

impl From<Action> for Option<TAction> {
  fn from(action: Action) -> Self {
    match action {
      Action::Move(m) => Some(TAction::Move(m)),
      Action::Select(m) => Some(TAction::Select(m)),
      Action::Click(pos) => Some(TAction::Click(pos)),
      Action::Drag(p) => Some(TAction::Drag(p)),
      Action::Edit(e) => Some(TAction::Edit(e)),
      Action::SelectAll => Some(TAction::SelectAll),
      Action::Scroll { lines } => Some(TAction::Scroll { lines }),
      Action::SelectLine => Some(TAction::SelectLine),
      Action::SelectWord => Some(TAction::SelectWord),
      Action::RightClick(_) => None,
      Action::Bounds(_) => None,
      Action::UpdateEngine(_) => None,
      Action::Mouse(_) => None,
    }
  }
}

/// A multi-line text input.
#[allow(missing_debug_implementations)]
pub struct TextEditor<'a, Highlighter, Message, Theme = crate::Theme, Renderer = crate::Renderer>
where
  Highlighter: text::Highlighter,
  Theme: Catalog,
  Renderer: text::Renderer,
{
  pub content: &'a Content<Renderer>,
  placeholder: Option<text::Fragment<'a>>,
  font: Option<Renderer::Font>,
  text_size: Option<Pixels>,
  line_height: LineHeight,
  bounds: Size,
  bounds_initiated: bool,
  width: Length,
  min_width: f32,
  height: Length,
  min_height: f32,
  max_height: f32,
  padding: Padding,
  wrapping: Wrapping,
  class: Theme::Class<'a>,
  key_binding: Option<Box<dyn Fn(KeyPress) -> Option<Binding<Message>> + 'a>>,
  on_edit: Option<Box<dyn Fn(Action) -> Message + 'a>>,
  highlighter_settings: Highlighter::Settings,
  highlighter_format: fn(&Highlighter::Highlight, &Theme) -> highlighter::Format<Renderer::Font>,
  last_status: Option<Status>,
  blink: bool,
  is_modal: bool,
  engine: &'a Option<EngineWrapper>,
  focused: bool,
}

impl<'a, Message, Theme, Renderer> TextEditor<'a, highlighter::PlainText, Message, Theme, Renderer>
where
  Theme: Catalog,
  Renderer: text::Renderer,
{
  /// Creates new [`TextEditor`] with the given [`Content`].
  pub fn new(
    content: &'a Content<Renderer>,
    engine: &'a Option<EngineWrapper>,
    is_modal: bool,
    focused: bool,
  ) -> Self {
    Self {
      content,
      placeholder: None,
      font: None,
      text_size: None,
      line_height: LineHeight::default(),
      bounds: Size::new(0.0, 0.0),
      bounds_initiated: false,
      width: Length::Fill,
      height: Length::Shrink,
      min_height: 0.0,
      min_width: 0.0,
      max_height: f32::INFINITY,
      padding: Padding::new(5.0),
      wrapping: Wrapping::default(),
      class: Theme::default(),
      key_binding: None,
      on_edit: None,
      highlighter_settings: (),
      highlighter_format: |_highlight, _theme| highlighter::Format::default(),
      last_status: None,
      blink: true,
      is_modal,
      engine,
      focused,
    }
  }
}

impl<'a, Highlighter, Message, Theme, Renderer>
  TextEditor<'a, Highlighter, Message, Theme, Renderer>
where
  Highlighter: text::Highlighter,
  Theme: Catalog,
  Renderer: text::Renderer,
{
  /// Sets the placeholder of the [`TextEditor`].
  pub fn placeholder(mut self, placeholder: impl text::IntoFragment<'a>) -> Self {
    self.placeholder = Some(placeholder.into_fragment());
    self
  }

  /// Sets whether the cursor should blink in the [`TextEditor`].
  pub fn set_blink(mut self, blink: bool) -> Self {
    self.blink = blink;
    self
  }

  pub fn set_old_bounds(mut self, bounds: Size) -> Self {
    self.bounds = bounds;
    self
  }

  /// Sets the width of the [`TextEditor`].
  pub fn width(mut self, width: impl Into<Pixels>) -> Self {
    self.width = Length::from(width.into());
    self
  }

  /// Sets the height of the [`TextEditor`].
  pub fn height(mut self, height: impl Into<Length>) -> Self {
    self.height = height.into();
    self
  }

  pub fn set_bound(mut self, state: bool) -> Self {
    self.bounds_initiated = state;
    self
  }

  /// Sets the minimum width of the [`TextEditor`].
  pub fn min_width(mut self, min_width: impl Into<Pixels>) -> Self {
    self.min_width = min_width.into().0;
    self
  }

  /// Sets the minimum height of the [`TextEditor`].
  pub fn min_height(mut self, min_height: impl Into<Pixels>) -> Self {
    self.min_height = min_height.into().0;
    self
  }

  /// Sets the maximum height of the [`TextEditor`].
  pub fn max_height(mut self, max_height: impl Into<Pixels>) -> Self {
    self.max_height = max_height.into().0;
    self
  }

  /// Sets the message that should be produced when some action is performed in
  /// the [`TextEditor`].
  ///
  /// If this method is not called, the [`TextEditor`] will be disabled.
  pub fn on_action(mut self, on_edit: impl Fn(Action) -> Message + 'a) -> Self {
    self.on_edit = Some(Box::new(on_edit));
    self
  }

  /// Sets the [`Font`] of the [`TextEditor`].
  ///
  /// [`Font`]: text::Renderer::Font
  pub fn font(mut self, font: impl Into<Renderer::Font>) -> Self {
    self.font = Some(font.into());
    self
  }

  /// Sets the text size of the [`TextEditor`].
  pub fn size(mut self, size: impl Into<Pixels>) -> Self {
    self.text_size = Some(size.into());
    self
  }

  /// Sets the [`text::LineHeight`] of the [`TextEditor`].
  pub fn line_height(mut self, line_height: impl Into<text::LineHeight>) -> Self {
    self.line_height = line_height.into();
    self
  }

  /// Sets the [`Padding`] of the [`TextEditor`].
  pub fn padding(mut self, padding: impl Into<Padding>) -> Self {
    self.padding = padding.into();
    self
  }

  /// Sets the [`Wrapping`] strategy of the [`TextEditor`].
  pub fn wrapping(mut self, wrapping: Wrapping) -> Self {
    self.wrapping = wrapping;
    self
  }

  /// Highlights the [`TextEditor`] using the given syntax and theme.
  // #[cfg(feature = "highlighter")]
  // pub fn highlight(
  //   self,
  //   syntax: &str,
  //   theme: iced::Theme,
  // ) -> TextEditor<'a, Highlighter, Message, Theme, Renderer>
  // where
  //   Renderer: text::Renderer<Font = crate::core::Font>,
  // {
  //   self.highlight_with::<Highlighter>(
  //    Highlighter::Settings {
  //       theme,
  //       token: syntax.to_owned(),
  //     },
  //     |highlight, _theme| highlight.to_format(),
  //   )
  // }

  /// Highlights the [`TextEditor`] with the given [`Highlighter`] and
  /// a strategy to turn its highlights into some text format.
  pub fn highlight_with<H: text::Highlighter>(
    self,
    settings: H::Settings,
    to_format: fn(&H::Highlight, &Theme) -> highlighter::Format<Renderer::Font>,
  ) -> TextEditor<'a, H, Message, Theme, Renderer> {
    TextEditor {
      content: self.content,
      placeholder: self.placeholder,
      font: self.font,
      text_size: self.text_size,
      line_height: self.line_height,
      bounds: self.bounds,
      bounds_initiated: self.bounds_initiated,
      width: self.width,
      min_width: self.min_width,
      height: self.height,
      min_height: self.min_height,
      max_height: self.max_height,
      padding: self.padding,
      wrapping: self.wrapping,
      class: self.class,
      key_binding: self.key_binding,
      on_edit: self.on_edit,
      highlighter_settings: settings,
      highlighter_format: to_format,
      last_status: self.last_status,
      blink: self.blink,
      is_modal: self.is_modal,
      engine: self.engine,
      focused: self.focused,
    }
  }

  /// Sets the closure to produce key bindings on key presses.
  ///
  /// See [`Binding`] for the list of available bindings.
  pub fn key_binding(
    mut self,
    key_binding: impl Fn(KeyPress) -> Option<Binding<Message>> + 'a,
  ) -> Self {
    self.key_binding = Some(Box::new(key_binding));
    self
  }

  /// Sets the style of the [`TextEditor`].
  #[must_use]
  pub fn style(mut self, style: impl Fn(&Theme, Status) -> Style + 'a) -> Self
  where
    Theme::Class<'a>: From<StyleFn<'a, Theme>>,
  {
    self.class = (Box::new(style) as StyleFn<'a, Theme>).into();
    self
  }

  fn input_method<'b>(
    &self,
    state: &'b State<CustomHighlighter>,
    renderer: &Renderer,
    layout: Layout<'_>,
  ) -> InputMethod<&'b str> {
    let Some(Focus {
      is_window_focused: true,
      ..
    }) = &state.focus
    else {
      return InputMethod::Disabled;
    };

    let bounds = layout.bounds();
    let internal = self.content.0.borrow_mut();

    let text_bounds = bounds.shrink(self.padding);
    let translation = text_bounds.position() - Point::ORIGIN;

    let cur = internal.editor.cursor();
    let mut cursor = cur.position;
    if let Some(selection) = cur.selection {
      cursor = selection;
    }

    let line_height = self
      .line_height
      .to_absolute(self.text_size.unwrap_or_else(|| renderer.default_size()));

    let cursor_position = Vector::new(cursor.line as f32, cursor.column as f32)
      + translation
      + Vector::new(0.0, f32::from(line_height));

    InputMethod::Enabled {
      cursor: Rectangle {
        x: cursor_position.x,
        y: cursor_position.y,
        width: 0.0,
        height: 0.0,
      },
      purpose: input_method::Purpose::Normal,
      preedit: state.preedit.as_ref().map(input_method::Preedit::as_ref),
    }
  }
}

use iced::advanced::graphics;

pub struct Content<R = crate::Renderer>(pub RefCell<Internal<R>>)
where
  R: text::Renderer;

#[derive(Clone)]
pub struct Internal<R>
where
  R: text::Renderer,
{
  pub editor: R::Editor,
  is_dirty: bool,
}

impl<R> Content<R>
where
  R: text::Renderer,
{
  /// Creates an empty [`Content`].
  pub fn new() -> Self {
    Self::with_text("")
  }

  /// Creates a [`Content`] with the given text.
  pub fn with_text(text: &str) -> Self {
    Self(RefCell::new(Internal {
      editor: R::Editor::with_text(text),
      is_dirty: true,
    }))
  }

  /// Performs an [`Action`] on the [`Content`].
  pub fn perform(&mut self, action: Action) {
    let internal = self.0.get_mut();

    // internal.editor.perform(action);
    if let Some(iced_action) = action.into() {
      internal.editor.perform(iced_action);
    }

    internal.is_dirty = true;
  }

  /// Returns the amount of lines of the [`Content`].
  pub fn line_count(&self) -> usize {
    self.0.borrow().editor.line_count()
  }

  /// Returns the text of the line at the given index, if it exists.
  pub fn line(&self, index: usize) -> Option<Line<'_>> {
    let internal = self.0.borrow();
    let line = internal.editor.line(index)?;

    Some(Line {
      text: Cow::Owned(line.text.into_owned()),
      ending: line.ending,
    })
  }

  /// Returns an iterator of the text of the lines in the [`Content`].
  pub fn lines(&self) -> impl Iterator<Item = Line<'_>> {
    (0..)
      .map(|i| self.line(i))
      .take_while(Option::is_some)
      .flatten()
  }

  /// Returns the text of the [`Content`].
  pub fn text(&self) -> String {
    let mut contents = String::new();
    let mut lines = self.lines().peekable();

    while let Some(line) = lines.next() {
      contents.push_str(&line.text);

      if lines.peek().is_some() {
        contents.push_str(if line.ending == LineEnding::None {
          LineEnding::default().as_str()
        } else {
          line.ending.as_str()
        });
      }
    }

    contents
  }

  /// Returns the kind of [`LineEnding`] used for separating lines in the [`Content`].
  pub fn line_ending(&self) -> Option<LineEnding> {
    Some(self.line(0)?.ending)
  }

  /// Returns the selected text of the [`Content`].
  pub fn selection(&self) -> Option<String> {
    if let Selection::Range(range) = self.0.borrow().editor.selection() {
      return None;
    }

    None
  }

  /// Returns the current cursor position of the [`Content`].
  pub fn cursor_position(&self) -> (usize, usize) {
    let pos = self.0.borrow().editor.cursor().position;
    (pos.line, pos.column)
  }
}

impl<Renderer> Clone for Content<Renderer>
where
  Renderer: text::Renderer,
{
  fn clone(&self) -> Self {
    Self::with_text(&self.text())
  }
}

impl<Renderer> Default for Content<Renderer>
where
  Renderer: text::Renderer,
{
  fn default() -> Self {
    Self::new()
  }
}

impl<Renderer> fmt::Debug for Content<Renderer>
where
  Renderer: text::Renderer,
  Renderer::Editor: fmt::Debug,
{
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    let internal = self.0.borrow();

    f.debug_struct("Content")
      .field("editor", &internal.editor)
      .field("is_dirty", &internal.is_dirty)
      .finish()
  }
}

/// The state of a [`TextEditor`].
#[derive(Debug)]
pub struct State<Highlighter: text::Highlighter> {
  focus: Option<Focus>,
  preedit: Option<input_method::Preedit>,
  last_click: Option<Click>,
  drag_click: Option<Kind>,
  partial_scroll: f32,
  highlighter: RefCell<Highlighter>,
  highlighter_settings: Highlighter::Settings,
  highlighter_format_address: usize,
  glyph_width: f32,
}

#[derive(Debug, Clone)]
struct Focus {
  updated_at: Instant,
  now: Instant,
  is_window_focused: bool,
}

impl Focus {
  const CURSOR_BLINK_INTERVAL_MILLIS: u128 = 500;

  fn now() -> Self {
    let now = Instant::now();

    Self {
      updated_at: now,
      now,
      is_window_focused: true,
    }
  }

  fn is_cursor_visible(&self) -> bool {
    self.is_window_focused
      && ((self.now - self.updated_at).as_millis() / Self::CURSOR_BLINK_INTERVAL_MILLIS) % 2 == 0
  }
}

impl<Highlighter: text::Highlighter> State<Highlighter> {
  /// Returns whether the [`TextEditor`] is currently focused or not.
  #[allow(unused)]
  pub fn is_focused(&self) -> bool {
    self.focus.is_some()
  }
}

impl<Highlighter: text::Highlighter> operation::Focusable for State<Highlighter> {
  fn is_focused(&self) -> bool {
    self.focus.is_some()
  }

  fn focus(&mut self) {
    self.focus = Some(Focus::now());
  }

  fn unfocus(&mut self) {
    self.focus = None;
  }
}

impl<Highlighter, Message, Theme, Renderer> Widget<Message, Theme, Renderer>
  for TextEditor<'_, Highlighter, Message, Theme, Renderer>
where
  Highlighter: text::Highlighter,
  Theme: Catalog,
  Renderer: iced_core::Renderer + text::Renderer,
{
  fn tag(&self) -> widget::tree::Tag {
    widget::tree::Tag::of::<State<Highlighter>>()
  }

  fn state(&self) -> widget::tree::State {
    let editor = graphics::text::Editor::with_text("u");
    let buff_line = editor.buffer().lines[0].clone();
    let layout = buff_line.layout_opt().unwrap()[0].clone();
    let cwidth = layout.glyphs[0].w;

    widget::tree::State::new(State {
      focus: None,
      preedit: None,
      last_click: None,
      drag_click: None,
      partial_scroll: 0.0,
      highlighter: RefCell::new(Highlighter::new(&self.highlighter_settings)),
      highlighter_settings: self.highlighter_settings.clone(),
      highlighter_format_address: self.highlighter_format as usize,
      glyph_width: cwidth,
    })
  }

  fn size(&self) -> Size<Length> {
    Size {
      width: self.width,
      height: self.height,
    }
  }

  fn layout(
    &mut self,
    tree: &mut widget::Tree,
    renderer: &Renderer,
    limits: &layout::Limits,
  ) -> crate::core::layout::Node {
    let mut internal = self.content.0.borrow_mut();

    // if !self.bounds_initiated {
    //   self.width = Length::Fixed(internal.editor.min_bounds().width + 50.0);
    // }

    // self.content.perform();

    let state = tree.state.downcast_mut::<State<Highlighter>>();

    if state.highlighter_format_address != self.highlighter_format as usize {
      state.highlighter.borrow_mut().change_line(0);

      state.highlighter_format_address = self.highlighter_format as usize;
    }

    if state.highlighter_settings != self.highlighter_settings {
      state
        .highlighter
        .borrow_mut()
        .update(&self.highlighter_settings);

      state.highlighter_settings = self.highlighter_settings.clone();
    }

    let limits = limits
      .width(self.width)
      .height(self.height)
      .min_width(self.min_width)
      .min_height(self.min_height)
      .max_height(self.max_height);

    internal.editor.update(
      limits.shrink(self.padding).max(),
      self.font.unwrap_or_else(|| renderer.default_font()),
      self.text_size.unwrap_or_else(|| renderer.default_size()),
      self.line_height,
      self.wrapping,
      None,
      state.highlighter.borrow_mut().deref_mut(),
    );

    match self.height {
      Length::Fill | Length::FillPortion(_) | Length::Fixed(_) => layout::Node::new(limits.max()),
      Length::Shrink => {
        let min_bounds = internal.editor.min_bounds();

        layout::Node::new(
          limits
            .height(min_bounds.height)
            .max()
            .expand(Size::new(0.0, self.padding.top)),
        )
      }
    }
  }

  fn update(
    &mut self,
    tree: &mut widget::Tree,
    event: &Event,
    layout: Layout<'_>,
    cursor: mouse::Cursor,
    renderer: &Renderer,
    clipboard: &mut dyn Clipboard,
    shell: &mut Shell<'_, Message>,
    _viewport: &Rectangle,
  ) {
    let Some(on_edit) = self.on_edit.as_ref() else {
      return;
    };

    //BOUNDS LOGIC
    if !self.bounds_initiated {
      let min_bounds = {
        let internal = self.content.0.borrow_mut();
        internal.editor.min_bounds()
      };

      shell.publish(on_edit(Action::Bounds(min_bounds)));
    }

    let state = tree.state.downcast_mut::<State<CustomHighlighter>>();
    let is_redraw = matches!(event, Event::Window(window::Event::RedrawRequested(_now)),);

    match event {
      Event::Window(window::Event::Unfocused) => {
        if let Some(focus) = &mut state.focus {
          focus.is_window_focused = false;
        }
      }
      Event::Window(window::Event::Focused) => {
        if let Some(focus) = &mut state.focus {
          focus.is_window_focused = true;
          focus.updated_at = Instant::now();

          shell.request_redraw();
        }
      }
      Event::Window(window::Event::RedrawRequested(now)) => {
        if let Some(focus) = &mut state.focus
          && focus.is_window_focused
          && self.blink
        {
          focus.now = *now;

          let elapsed = (focus.now - focus.updated_at).as_millis();
          let millis_until_redraw =
            Focus::CURSOR_BLINK_INTERVAL_MILLIS - elapsed % Focus::CURSOR_BLINK_INTERVAL_MILLIS;

          shell.request_redraw_at(focus.now + Duration::from_millis(millis_until_redraw as u64));
        }
      }
      _ => {}
    }

    if let Some(update) = Update::from_event(
      event,
      state,
      layout.bounds(),
      self.padding,
      cursor,
      self.key_binding.as_deref(),
      self.engine,
    ) {
      match update {
        Update::Mouse(point) => {
          shell.publish(on_edit(Action::Mouse(point)));
        }

        Update::Click(click) => {
          let action = match click.kind() {
            Kind::Single => match click.button() {
              mouse::Button::Right => Action::RightClick(click.position()),
              _ => {
                state.focus = Some(Focus::now());
                state.last_click = Some(click);
                state.drag_click = Some(click.kind());

                Action::Click(click.position())
              }
            },
            Kind::Double => Action::SelectWord,
            Kind::Triple => Action::SelectLine,
          };

          shell.publish(on_edit(action));
          shell.capture_event();
        }
        Update::Drag(position) => {
          shell.publish(on_edit(Action::Drag(position)));
        }
        Update::Release => {
          state.drag_click = None;
        }
        Update::Scroll(lines) => {
          let bounds = self.content.0.borrow().editor.bounds();

          if bounds.height >= i32::MAX as f32 {
            return;
          }

          let lines = lines + state.partial_scroll;
          state.partial_scroll = lines.fract();

          shell.publish(on_edit(Action::Scroll {
            lines: lines as i32,
          }));
          shell.capture_event();
        }
        Update::InputMethod(update) => match update {
          Ime::Toggle(is_open) => {
            state.preedit = is_open.then(input_method::Preedit::new);

            shell.request_redraw();
          }
          Ime::Preedit { content, selection } => {
            state.preedit = Some(input_method::Preedit {
              content,
              selection,
              text_size: self.text_size,
            });

            shell.request_redraw();
          }
          Ime::Commit(text) => {
            shell.publish(on_edit(Action::Edit(Edit::Paste(Arc::new(text)))));
          }
        },
        Update::Binding(binding) => {
          fn apply_binding<R: text::Renderer, Message>(
            binding: Binding<Message>,
            content: &Content<R>,
            state: &mut State<CustomHighlighter>,
            on_edit: &dyn Fn(Action) -> Message,
            clipboard: &mut dyn Clipboard,
            shell: &mut Shell<'_, Message>,
          ) {
            let mut publish = |action| shell.publish(on_edit(action));

            match binding {
              Binding::Unfocus => {
                state.focus = None;
                state.drag_click = None;
              }
              Binding::Copy => {
                if let Some(selection) = content.selection() {
                  clipboard.write(clipboard::Kind::Standard, selection);
                }
              }
              Binding::Cut => {
                if let Some(selection) = content.selection() {
                  clipboard.write(clipboard::Kind::Standard, selection);
                  publish(Action::Edit(Edit::Delete));
                }
              }
              Binding::Paste => {
                if let Some(contents) = clipboard.read(clipboard::Kind::Standard) {
                  publish(Action::Edit(Edit::Paste(Arc::new(contents))));
                }
              }
              Binding::Move(motion) => {
                publish(Action::Move(motion));
              }
              Binding::Select(motion) => {
                publish(Action::Select(motion));
              }
              Binding::SelectWord => {
                publish(Action::SelectWord);
              }
              Binding::SelectLine => {
                publish(Action::SelectLine);
              }
              Binding::SelectAll => {
                publish(Action::SelectAll);
              }
              Binding::Insert(c) => {
                publish(Action::Edit(Edit::Insert(c)));
              }
              Binding::Enter => {
                publish(Action::Edit(Edit::Enter));
              }
              Binding::Backspace => {
                publish(Action::Edit(Edit::Backspace));
              }
              Binding::Delete => {
                publish(Action::Edit(Edit::Delete));
              }
              Binding::Indent => {
                publish(Action::Edit(Edit::Indent));
              }
              Binding::UpdateEngine(engine) => {
                publish(Action::UpdateEngine(engine));
              }
              Binding::Custom(message) => {
                shell.publish(message);
              }
            }
          }

          if !matches!(binding, Binding::Unfocus) {
            shell.capture_event();
          }

          apply_binding(binding, self.content, state, on_edit, clipboard, shell);

          if let Some(focus) = &mut state.focus {
            focus.updated_at = Instant::now();
          }
        }
      }
    }

    let status = {
      let is_disabled = self.on_edit.is_none();
      let is_hovered = cursor.is_over(layout.bounds());

      if is_disabled {
        Status::Disabled
      } else if state.focus.is_some() {
        Status::Focused { is_hovered }
      } else if is_hovered {
        Status::Hovered
      } else {
        Status::Active
      }
    };

    if is_redraw {
      self.last_status = Some(status);

      shell.request_input_method(&self.input_method(state, renderer, layout));
    } else if self
      .last_status
      .is_some_and(|last_status| status != last_status)
    {
      shell.request_redraw();
    }
  }

  fn draw(
    &self,
    tree: &widget::Tree,
    renderer: &mut Renderer,
    theme: &Theme,
    _defaults: &renderer::Style,
    layout: Layout<'_>,
    _cursor: mouse::Cursor,
    viewport: &Rectangle,
  ) {
    let bounds = layout.bounds();

    let mut internal = self.content.0.borrow_mut();
    let state = tree.state.downcast_ref::<State<Highlighter>>();

    let font = self.font.unwrap_or_else(|| renderer.default_font());

    internal.editor.highlight(
      font,
      state.highlighter.borrow_mut().deref_mut(),
      |highlight| (self.highlighter_format)(highlight, theme),
    );

    let style = theme.style(&self.class, self.last_status.unwrap_or(Status::Active));

    renderer.fill_quad(
      renderer::Quad {
        bounds,
        border: style.border,
        ..renderer::Quad::default()
      },
      style.background,
    );

    let text_bounds = bounds.shrink(self.padding);

    if internal.editor.is_empty() {
      if let Some(placeholder) = self.placeholder.clone() {
        renderer.fill_text(
          Text {
            content: placeholder.into_owned(),
            bounds: text_bounds.size(),
            size: self.text_size.unwrap_or_else(|| renderer.default_size()),
            line_height: self.line_height,
            font,
            align_x: text::Alignment::Default,
            align_y: alignment::Vertical::Top,
            shaping: text::Shaping::Advanced,
            wrapping: self.wrapping,
            hint_factor: None,
          },
          text_bounds.position(),
          style.placeholder,
          text_bounds,
        );
      }
    } else {
      renderer.fill_editor(
        &internal.editor,
        text_bounds.position(),
        style.value,
        text_bounds,
      );
    }

    let translation = text_bounds.position() - Point::ORIGIN;

    if let Some(intersection_bounds) = text_bounds.intersection(viewport) {
      renderer.with_layer(intersection_bounds, |r| {
        let lines = (0..)
          .map(|i| internal.editor.line(i))
          .take_while(Option::is_some)
          .flatten();

        let indent_width = 1.0;
        let mut last_indent_level = 0;

        for (i, curr_line) in lines.enumerate() {
          let indent_size = EDITOR_INDENT_SIZE as usize;
          let line_height = LINE_HEIGHT_PX;
          let char_size = Size::new(indent_width, line_height);

          let line = curr_line.text.to_string();

          let mut indent_level = get_indent(&line);
          if line.len() == 0 {
            indent_level = last_indent_level;
          }

          let gwidth = state.glyph_width;
          let cwidth = ((gwidth * 100.0).round() / 100.0) + 0.03; //0.56 - 0.60 approx.

          for level in 0..indent_level {
            let mut x = ((level as f32) * (EDITOR_FONT_SIZE * cwidth) * indent_size as f32).round();
            if x == 0.0 {
              x += indent_width;
            }

            let y = (i as f32 * line_height).round();

            // if let Some(bracket) = self.focused_bracket {
            //   let line = &self.lines[bracket.0.0];
            //   let indent = get_indent(line);

            //   if i > bracket.0.0 && i < bracket.1.0 && level == indent {
            //     frame.stroke(
            //       &path,
            //       stroke.with_color(Colors::get_color(Colors::IndentHighlight)),
            //     )
            //   } else {
            //     frame.stroke(&path, stroke);
            //   }
            // } else {}

            let rect = Rectangle::new(Point { x, y } + translation, char_size);

            r.fill_quad(
              renderer::Quad {
                bounds: rect,
                snap: false,
                ..renderer::Quad::default()
              },
              Colors::IndentHighlight.get_color(),
            );
          }

          last_indent_level = indent_level;
        }
      });
    }

    if let Some(focus) = state.focus.as_ref()
      && self.focused
    {
      match internal.editor.selection() {
        Selection::Caret(position) if focus.is_cursor_visible() => {
          let cursor_size = Size::new(
            style.cursor_width,
            self
              .line_height
              .to_absolute(self.text_size.unwrap_or_else(|| renderer.default_size()))
              .into(),
          );

          let cursor = Rectangle::new(position + translation, cursor_size);
          let cursor_position = internal.editor.cursor().position;
          let char = internal
            .editor
            .line(cursor_position.line)
            .and_then(|line| line.text.chars().nth(cursor_position.column));

          if let Some(intersection) = text_bounds.intersection(viewport) {
            if let Some(clipped_cursor) = text_bounds.intersection(&cursor) {
              if let Some(EngineWrapper::Vim(v)) = *self.engine {
                renderer.with_layer(intersection, |r| {
                  if v.mode != EditorMode::Insert {
                    r.fill_quad(
                      renderer::Quad {
                        bounds: clipped_cursor,
                        ..renderer::Quad::default()
                      },
                      style.cursor,
                    );

                    if let Some(character) = char {
                      r.fill_text(
                        Text {
                          content: character.to_string(),
                          bounds: cursor_size,
                          size: self.text_size.unwrap_or_else(|| r.default_size()),
                          line_height: self.line_height,
                          font,
                          align_x: text::Alignment::Default,
                          align_y: alignment::Vertical::Top,
                          shaping: text::Shaping::Advanced,
                          wrapping: self.wrapping,
                          hint_factor: None,
                        },
                        position + translation + iced::Vector::new(0.0, 0.5),
                        Color::BLACK,
                        text_bounds,
                      );
                    }
                  } else {
                    r.fill_quad(
                      renderer::Quad {
                        bounds: clipped_cursor,
                        snap: false,
                        ..renderer::Quad::default()
                      },
                      style.cursor,
                    );
                  }
                });
              }
            }
          }
        }
        Selection::Range(ranges) => {
          // println!(
          //   "TOTAL: {} | RANGES: {}",
          //   all_lines.clone().count(),
          //   ranges.len()
          // );

          // let mut count = 0;
          for range in ranges
            .into_iter()
            .filter_map(|range| text_bounds.intersection(&(range + translation)))
          {
            // println!("RANGE: {:#?}", range);
            renderer.fill_quad(
              renderer::Quad {
                bounds: range,
                border: border!(
                  radius = Radius {
                    bottom_left: 0.0,
                    bottom_right: 3.0,
                    top_left: 0.0,
                    top_right: 0.0
                  }
                ),
                ..renderer::Quad::default()
              },
              style.selection,
            );

            renderer.fill_quad(
              renderer::Quad {
                bounds: Rectangle {
                  x: range.x + range.width - 1.0,
                  y: range.y,
                  width: 10.0,
                  height: range.height,
                },
                border: border!(
                  radius = Radius {
                    bottom_left: 0.0,
                    bottom_right: -3.0,
                    top_left: 0.0,
                    top_right: -3.0
                  }
                ),
                ..renderer::Quad::default()
              },
              style.selection,
            );

            // count += 1;
          }
        }
        _ => {}
      }

      /*match internal.editor.cursor() {
        Cursor::Caret(position) if focus.is_cursor_visible() => {
          let cursor_size = Size::new(
            style.cursor_width,
            self
              .line_height
              .to_absolute(self.text_size.unwrap_or_else(|| renderer.default_size()))
              .into(),
          );

          let cursor = Rectangle::new(position + translation, cursor_size);
          let cursor_position = internal.editor.cursor().position;
          let char = internal
            .editor
            .line(cursor_position.line)
            .and_then(|line| line.text.chars().nth(cursor_position.column));

          if let Some(intersection) = text_bounds.intersection(viewport) {
            if let Some(clipped_cursor) = text_bounds.intersection(&cursor) {
              if let Some(EngineWrapper::Vim(v)) = *self.engine {
                renderer.with_layer(intersection, |r| {
                  if v.mode != EditorMode::Insert {
                    r.fill_quad(
                      renderer::Quad {
                        bounds: clipped_cursor,
                        ..renderer::Quad::default()
                      },
                      style.cursor,
                    );

                    if let Some(character) = char {
                      r.fill_text(
                        Text {
                          content: character.to_string(),
                          bounds: cursor_size,
                          size: self.text_size.unwrap_or_else(|| r.default_size()),
                          line_height: self.line_height,
                          font,
                          align_x: text::Alignment::Default,
                          align_y: alignment::Vertical::Top,
                          shaping: text::Shaping::Advanced,
                          wrapping: self.wrapping,
                          hint_factor: None,
                        },
                        position + translation + iced::Vector::new(0.0, 0.5),
                        Color::BLACK,
                        text_bounds,
                      );
                    }
                  } else {
                    r.fill_quad(
                      renderer::Quad {
                        bounds: clipped_cursor,
                        snap: false,
                        ..renderer::Quad::default()
                      },
                      style.cursor,
                    );
                  }
                });
              }
            }
          }
        }
        Cursor::Selection(ranges) => {
          // println!(
          //   "TOTAL: {} | RANGES: {}",
          //   all_lines.clone().count(),
          //   ranges.len()
          // );

          let mut count = 0;
          for range in ranges
            .into_iter()
            .filter_map(|range| text_bounds.intersection(&(range + translation)))
          {
            // println!("RANGE: {:#?}", range);
            renderer.fill_quad(
              renderer::Quad {
                bounds: range,
                border: border!(
                  radius = Radius {
                    bottom_left: 0.0,
                    bottom_right: 3.0,
                    top_left: 0.0,
                    top_right: 0.0
                  }
                ),
                ..renderer::Quad::default()
              },
              style.selection,
            );

            renderer.fill_quad(
              renderer::Quad {
                bounds: Rectangle {
                  x: range.x + range.width - 1.0,
                  y: range.y,
                  width: 10.0,
                  height: range.height,
                },
                border: border!(
                  radius = Radius {
                    bottom_left: 0.0,
                    bottom_right: -3.0,
                    top_left: 0.0,
                    top_right: -3.0
                  }
                ),
                ..renderer::Quad::default()
              },
              style.selection,
            );

            count += 1;
          }
        }
        _ => {}
      }*/
    }
  }

  fn mouse_interaction(
    &self,
    _state: &widget::Tree,
    layout: Layout<'_>,
    cursor: mouse::Cursor,
    _viewport: &Rectangle,
    _renderer: &Renderer,
  ) -> mouse::Interaction {
    let is_disabled = self.on_edit.is_none();

    if cursor.is_over(layout.bounds()) {
      if is_disabled {
        mouse::Interaction::NotAllowed
      } else {
        mouse::Interaction::Text
      }
    } else {
      mouse::Interaction::default()
    }
  }

  fn operate(
    &mut self,
    tree: &mut widget::Tree,
    layout: Layout<'_>,
    _renderer: &Renderer,
    operation: &mut dyn widget::Operation,
  ) {
    println!("OPERATE 1");
    let state = tree.state.downcast_mut::<State<Highlighter>>();
    println!("OPERATE 2");

    operation.focusable(None, layout.bounds(), state);
  }
}

impl<'a, Highlighter, Message, Theme, Renderer>
  From<TextEditor<'a, Highlighter, Message, Theme, Renderer>>
  for Element<'a, Message, Theme, Renderer>
where
  Highlighter: text::Highlighter,
  Message: 'a,
  Theme: Catalog + 'a,
  Renderer: text::Renderer,
{
  fn from(text_editor: TextEditor<'a, Highlighter, Message, Theme, Renderer>) -> Self {
    Self::new(text_editor)
  }
}

/// A binding to an action in the [`TextEditor`].
#[derive(Debug, Clone, PartialEq)]
pub enum Binding<Message> {
  /// Unfocus the [`TextEditor`].
  Unfocus,
  /// Copy the selection of the [`TextEditor`].
  Copy,
  /// Cut the selection of the [`TextEditor`].
  Cut,
  /// Paste the clipboard contents in the [`TextEditor`].
  Paste,
  /// Apply a [`Motion`].
  Move(Motion),
  /// Select text with a given [`Motion`].
  Select(Motion),
  /// Select the word at the current cursor.
  SelectWord,
  /// Select the line at the current cursor.
  SelectLine,
  /// Select the entire buffer.
  SelectAll,
  /// Insert the given character.
  Insert(char),
  /// Break the current line.
  Enter,
  /// Delete the previous character.
  Backspace,
  /// Delete the next character.
  Delete,
  // Insert Indent (TAB) character.
  Indent,
  /// Produce the given message.
  Custom(Message),
  /// Update Engine
  UpdateEngine(EngineMessage),
}

/// A key press.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyPress {
  /// The key pressed.
  pub key: keyboard::Key,
  /// The state of the keyboard modifiers.
  pub modifiers: keyboard::Modifiers,
  /// The text produced by the key press.
  pub text: Option<SmolStr>,
  /// The current [`Status`] of the [`TextEditor`].
  pub status: Status,
}

impl<Message> Binding<Message> {
  /// Returns the default [`Binding`] for the given key press.
  pub fn from_key_press(engine: &Option<EngineWrapper>, event: KeyPress) -> Option<Self> {
    let KeyPress {
      key,
      modifiers,
      text,
      status,
    } = event;

    if !matches!(status, Status::Focused { .. }) {
      return None;
    }

    match key.as_ref() {
      keyboard::Key::Named(key::Named::Enter) => Some(Self::Enter),
      keyboard::Key::Named(key::Named::Backspace) => {
        if let Some(e) = engine {
          match e.get_state() {
            EditorMode::Normal => return Some(Self::Move(Motion::Left)),
            EditorMode::Visual(_) => return Some(Self::Select(Motion::Left)),
            _ => {}
          }
        }

        Some(Self::Backspace)
      }
      keyboard::Key::Named(key::Named::Escape) => {
        if let Some(e) = engine {
          return e.handle_escape();
        }

        None
      }
      keyboard::Key::Named(key::Named::Tab) => Some(Self::Indent),
      keyboard::Key::Named(key::Named::Delete)
        if text.is_none() || text.as_deref() == Some("\u{7f}") =>
      {
        Some(Self::Delete)
      }
      keyboard::Key::Character("c") if modifiers.command() => Some(Self::Copy),
      keyboard::Key::Character("x") if modifiers.command() => Some(Self::Cut),
      keyboard::Key::Character("v") if modifiers.command() && !modifiers.alt() => Some(Self::Paste),
      keyboard::Key::Character("a") if modifiers.command() => Some(Self::SelectAll),
      _ => {
        if let Some(text) = text {
          let c = text.chars().find(|c| !c.is_control())?;

          if let Some(e) = engine {
            let res = e.handle_key::<Message>(c);
            res
          } else {
            Some(Self::Insert(c))
          }
        } else {
          let motion = motion(key)?;

          let motion = if modifiers.macos_command() {
            match motion {
              Motion::Left => Motion::Home,
              Motion::Right => Motion::End,
              _ => motion,
            }
          } else {
            motion
          };

          let motion = if modifiers.jump() {
            motion.widen()
          } else {
            motion
          };

          Some(if modifiers.shift() {
            Self::Select(motion)
          } else {
            Self::Move(motion)
          })
        }
      }
    }
  }
}

enum Update<Message> {
  Click(Click),
  Drag(Point),
  Release,
  Scroll(f32),
  InputMethod(Ime),
  Binding(Binding<Message>),
  Mouse(Point),
}

enum Ime {
  Toggle(bool),
  Preedit {
    content: String,
    selection: Option<Range<usize>>,
  },
  Commit(String),
}

impl<Message> Update<Message> {
  fn from_event<H: Highlighter>(
    event: &Event,
    state: &State<H>,
    bounds: Rectangle,
    padding: Padding,
    cursor: mouse::Cursor,
    key_binding: Option<&dyn Fn(KeyPress) -> Option<Binding<Message>>>,
    engine: &Option<EngineWrapper>,
  ) -> Option<Self> {
    let binding = |binding| Some(Update::Binding(binding));

    match event {
      Event::Mouse(event) => match event {
        mouse::Event::ButtonPressed(mouse::Button::Right) => {
          if let Some(cursor_position) = cursor.position_in(bounds) {
            let cursor_position = cursor_position - Vector::new(padding.top, padding.left);

            let click = Click::new(cursor_position, mouse::Button::Right, state.last_click);
            Some(Update::Click(click))
          } else if state.focus.is_some() {
            binding(Binding::Unfocus)
          } else {
            None
          }
        }
        mouse::Event::ButtonPressed(mouse::Button::Left) => {
          if let Some(cursor_position) = cursor.position_in(bounds) {
            let cursor_position = cursor_position - Vector::new(padding.top, padding.left);

            let click = Click::new(cursor_position, mouse::Button::Left, state.last_click);

            Some(Update::Click(click))
          } else if state.focus.is_some() {
            binding(Binding::Unfocus)
          } else {
            None
          }
        }
        mouse::Event::ButtonReleased(mouse::Button::Right) => Some(Update::Release),
        mouse::Event::ButtonReleased(mouse::Button::Left) => Some(Update::Release),
        mouse::Event::CursorMoved { .. } => match state.drag_click {
          Some(Kind::Single) => {
            let cursor_position =
              cursor.position_in(bounds)? - Vector::new(padding.top, padding.left);

            Some(Update::Drag(cursor_position))
          }
          _ => {
            let cursor_position =
              cursor.position_in(bounds)? - Vector::new(padding.top, padding.left);

            Some(Update::Mouse(cursor_position))
          }
        },
        mouse::Event::WheelScrolled { delta } if cursor.is_over(bounds) => {
          Some(Update::Scroll(match delta {
            mouse::ScrollDelta::Lines { y, .. } => {
              if y.abs() > 0.0 {
                y.signum() * -(y.abs() * 4.0).max(1.0)
              } else {
                0.0
              }
            }
            mouse::ScrollDelta::Pixels { y, .. } => -y / 4.0,
          }))
        }
        _ => None,
      },
      Event::InputMethod(event) => match event {
        input_method::Event::Opened | input_method::Event::Closed => Some(Update::InputMethod(
          Ime::Toggle(matches!(event, input_method::Event::Opened)),
        )),
        input_method::Event::Preedit(content, selection) if state.focus.is_some() => {
          Some(Update::InputMethod(Ime::Preedit {
            content: content.clone(),
            selection: selection.clone(),
          }))
        }
        input_method::Event::Commit(content) if state.focus.is_some() => {
          Some(Update::InputMethod(Ime::Commit(content.clone())))
        }
        _ => None,
      },
      Event::Keyboard(keyboard::Event::KeyPressed {
        key,
        modifiers,
        text,
        ..
      }) => {
        let status = if state.focus.is_some() {
          Status::Focused {
            is_hovered: cursor.is_over(bounds),
          }
        } else {
          Status::Active
        };

        let key_press = KeyPress {
          key: key.clone(),
          modifiers: *modifiers,
          text: text.clone(),
          status,
        };

        if let Some(key_binding) = key_binding {
          key_binding(key_press)
        } else {
          Binding::from_key_press(engine, key_press)
        }
        .map(Self::Binding)
      }
      _ => None,
    }
  }
}

fn motion(key: key::Key) -> Option<Motion> {
  match key {
    key::Key::Named(named) => match named {
      key::Named::ArrowLeft => Some(Motion::Left),
      key::Named::ArrowRight => Some(Motion::Right),
      key::Named::ArrowUp => Some(Motion::Up),
      key::Named::ArrowDown => Some(Motion::Down),
      key::Named::Home => Some(Motion::Home),
      key::Named::End => Some(Motion::End),
      key::Named::PageUp => Some(Motion::PageUp),
      key::Named::PageDown => Some(Motion::PageDown),
      _ => None,
    },

    _ => None,
  }
}

/// The possible status of a [`TextEditor`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
  /// The [`TextEditor`] can be interacted with.
  Active,
  /// The [`TextEditor`] is being hovered.
  Hovered,
  /// The [`TextEditor`] is focused.
  Focused {
    /// Whether the [`TextEditor`] is hovered, while focused.
    is_hovered: bool,
  },
  /// The [`TextEditor`] cannot be interacted with.
  Disabled,
}

/// The appearance of a text input.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Style {
  /// The [`Background`] of the text input.
  pub background: Background,
  /// The [`Border`] of the text input.
  pub border: Border,
  /// The [`Color`] of the placeholder of the text input.
  pub placeholder: Color,
  /// The [`Color`] of the value of the text input.
  pub value: Color,
  /// The [`Color`] of the selection of the text input.
  pub selection: Color,
  /// The [`Color`] of the selection of the text input.
  pub cursor: Color,
  /// Sets the width of the caret of the text input.
  pub cursor_width: f32,
}

/// The theme catalog of a [`TextEditor`].
pub trait Catalog {
  /// The item class of the [`Catalog`].
  type Class<'a>;

  /// The default class produced by the [`Catalog`].
  fn default<'a>() -> Self::Class<'a>;

  /// The [`Style`] of a class with the given status.
  fn style(&self, class: &Self::Class<'_>, status: Status) -> Style;
}

/// A styling function for a [`TextEditor`].
pub type StyleFn<'a, Theme> = Box<dyn Fn(&Theme, Status) -> Style + 'a>;

impl Catalog for Theme {
  type Class<'a> = StyleFn<'a, Self>;

  fn default<'a>() -> Self::Class<'a> {
    Box::new(default)
  }

  fn style(&self, class: &Self::Class<'_>, status: Status) -> Style {
    class(self, status)
  }
}

/// The default style of a [`TextEditor`].
pub fn default(theme: &Theme, status: Status) -> Style {
  let palette = theme.extended_palette();

  let active = Style {
    background: Background::Color(palette.background.base.color),
    border: Border {
      radius: 2.0.into(),
      width: 1.0,
      color: palette.background.strong.color,
    },
    placeholder: palette.secondary.base.color,
    value: palette.background.base.text,
    cursor: palette.background.base.text,
    selection: palette.primary.weak.color,
    cursor_width: 1.0,
  };

  match status {
    Status::Active => active,
    Status::Hovered => Style {
      border: Border {
        color: palette.background.base.text,
        ..active.border
      },
      ..active
    },
    Status::Focused { .. } => Style {
      border: Border {
        color: palette.primary.strong.color,
        ..active.border
      },
      ..active
    },
    Status::Disabled => Style {
      background: Background::Color(palette.background.weak.color),
      value: active.placeholder,
      placeholder: palette.background.strongest.color,
      ..active
    },
  }
}
