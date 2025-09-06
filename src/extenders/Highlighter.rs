use crate::core::Color;
use crate::core::text::highlighter::{self};

use std::ops::Range;
use std::usize;

use crate::highlighter::Highlighter as TSHighlighter;

/// A syntax highlighter.
pub struct CustomHighlighter {
  current_line: usize,
  ts_highlighter: TSHighlighter,
  col: usize,
  extension: String,
  cursor_visible: bool,
  cursor_line: usize,
  cache: Vec<Vec<(Range<usize>, Highlight)>>,
  file: String,
}

impl highlighter::Highlighter for CustomHighlighter {
  type Settings = CustomSettings;
  type Highlight = Highlight;

  type Iterator<'a> = Box<dyn Iterator<Item = (Range<usize>, Self::Highlight)> + 'a>;

  fn new(settings: &Self::Settings) -> Self {
    let mut ts_highlighter = TSHighlighter::new();
    ts_highlighter.set_extension(&settings.token);

    Self {
      current_line: 0,
      ts_highlighter: ts_highlighter,
      col: settings.col,
      cursor_line: settings.line,
      extension: String::new(),
      cursor_visible: false,
      cache: vec![],
      file: settings.file.clone(),
    }
  }

  fn update(&mut self, new_settings: &Self::Settings) {
    self.col = new_settings.col;
    self.cursor_line = new_settings.line;
    self.cursor_visible = true;
    self.current_line = 0;

    if self.file != new_settings.file {
      self.cache = vec![];
      self.current_line = 0;
      self.file = new_settings.file.clone();
    }

    if self.extension != new_settings.token {
      self.extension = new_settings.token.clone();
      self.ts_highlighter.set_extension(&new_settings.token);
    }
  }

  fn change_line(&mut self, line: usize) {
    println!("LINE CHANGES SIR {}", line);
    if self.cache.len() > 0 {
      self.cache[line] = vec![];
    }

    self.current_line = 0;
  }

  fn highlight_line(&mut self, line: &str) -> Self::Iterator<'_> {
    fn leading_spaces(s: &str) -> usize {
      s.chars().take_while(|c| *c == ' ').count()
    }

    let code_line = line.to_string();
    self.current_line += 1;

    let base_highlights: Vec<(Range<usize>, Highlight)> = 
    // if let Some(cached) =
    //   self.cache.get(line_index)
    //   && cached.len() > 0
    // {
    //   cached.clone()
    // } else 
    {
      let cloned_line = code_line.clone();

      let computed: Vec<(Range<usize>, Highlight)> = self
        .ts_highlighter
        .highlight_code(self.current_line, line.trim().to_string())
        .into_iter()
        .map(move |(_, color, (start, end))| {
          let spaces = leading_spaces(&cloned_line);
          (
            Range {
              start: spaces + start,
              end: spaces + end,
            },
            Highlight(color),
          )
        })
        .collect();

      self.cache.push(computed.clone());
      computed
    };

    Box::new(base_highlights.into_iter())
  }

  fn current_line(&self) -> usize {
    self.current_line
  }
}

impl CustomHighlighter {
}

/// The settings of a [`Highlighter`].
#[derive(Debug, Clone, PartialEq)]
pub struct CustomSettings {
  /// The [`Highlighter`] will use the token to automatically determine
  /// the grammar to use for highlighting.
  pub token: String,

  // The current cursor column.
  pub col: usize,

  // The current cursor line.
  pub line: usize,

  // The current file path.
  pub file: String,

  // Whether the engine is non modal.
  pub is_modal: bool,
}

/// A highlight produced by a [`Highlighter`].
#[derive(Debug, Clone)]
pub struct Highlight(Color);

impl Highlight {
  /// Returns the color of this [`Highlight`].
  pub fn color(&self) -> Color {
    self.0
  }
}
