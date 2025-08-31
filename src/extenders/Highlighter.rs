use crate::core::Color;
use crate::core::text::highlighter::{self};

use std::ops::Range;

use crate::highlighter::Highlighter as TSHighlighter;

/// A syntax highlighter.
pub struct Highlighter {
  current_line: usize,
  ts_highlighter: TSHighlighter,
}

impl highlighter::Highlighter for Highlighter {
  type Settings = Settings;
  type Highlight = Highlight;

  type Iterator<'a> = Box<dyn Iterator<Item = (Range<usize>, Self::Highlight)> + 'a>;

  fn new(settings: &Self::Settings) -> Self {
    let mut ts_highlighter = TSHighlighter::new();
    ts_highlighter.set_extension(&settings.token);

    Highlighter {
      current_line: 0,
      ts_highlighter: ts_highlighter,
    }
  }

  fn update(&mut self, new_settings: &Self::Settings) {
    self.ts_highlighter.set_extension(&new_settings.token);
  }

  fn change_line(&mut self, line: usize) {
    self.current_line = 0;
  }

  fn highlight_line(&mut self, line: &str) -> Self::Iterator<'_> {
    fn leading_spaces(s: &str) -> usize {
      s.chars().take_while(|c| *c == ' ').count()
    }

    self.current_line += 1;
    let code_line = line.to_string();

    Box::new(
      self
        .ts_highlighter
        .highlight_code(self.current_line, line.trim().to_string())
        .into_iter()
        .map(move |(_, color, (start, end))| {
          let spaces = leading_spaces(&code_line);

          (
            Range {
              start: spaces + start,
              end: spaces + end,
            },
            Highlight(color),
          )
        }),
    )
  }

  fn current_line(&self) -> usize {
    self.current_line
  }
}

/// The settings of a [`Highlighter`].
#[derive(Debug, Clone, PartialEq)]
pub struct Settings {
  /// The [`Highlighter`] will use the token to automatically determine
  /// the grammar to use for highlighting.
  pub token: String,
}

/// A highlight produced by a [`Highlighter`].
#[derive(Debug)]
pub struct Highlight(Color);

impl Highlight {
  /// Returns the color of this [`Highlight`].
  pub fn color(&self) -> Color {
    self.0
  }
}
