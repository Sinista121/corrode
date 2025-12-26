// use crate::core::Color;
// use crate::core::text::highlighter::{self};

// use std::ops::Range;
// use std::usize;

// use crate::highlighter::Highlighter as TSHighlighter;

// /// A syntax highlighter.
// pub struct CustomHighlighter {
//   current_line: usize,
//   ts_highlighter: TSHighlighter,
//   col: usize,
//   extension: String,
//   cursor_visible: bool,
//   cursor_line: usize,
//   cache: Vec<Vec<(Range<usize>, Highlight)>>,
//   file: String,
// }

// impl highlighter::Highlighter for CustomHighlighter {
//   type Settings = CustomSettings;
//   type Highlight = Highlight;

//   type Iterator<'a> = Box<dyn Iterator<Item = (Range<usize>, Self::Highlight)> + 'a>;

//   fn new(settings: &Self::Settings) -> Self {
//     let mut ts_highlighter = TSHighlighter::new();
//     ts_highlighter.set_extension(&settings.token);

//     Self {
//       current_line: 0,
//       ts_highlighter: ts_highlighter,
//       col: settings.col,
//       cursor_line: settings.line,
//       extension: String::new(),
//       cursor_visible: false,
//       cache: vec![],
//       file: settings.file.clone(),
//     }
//   }

//   fn update(&mut self, new_settings: &Self::Settings) {
//     self.col = new_settings.col;
//     self.cursor_line = new_settings.line;
//     self.cursor_visible = true;
//     self.current_line = 0;

//     if self.file != new_settings.file {
//       self.cache = vec![];
//       self.current_line = 0;
//       self.file = new_settings.file.clone();
//     }

//     if self.extension != new_settings.token {
//       self.extension = new_settings.token.clone();
//       self.ts_highlighter.set_extension(&new_settings.token);
//     }
//   }

//   fn change_line(&mut self, line: usize) {
//     // println!("LINE CHANGES SIR {}", line);
//     if self.cache.len() > 0 {
//       self.cache[line] = vec![];
//     }

//     self.current_line = 0;
//   }

//   fn highlight_line(&mut self, line: &str) -> Self::Iterator<'_> {
//     fn leading_spaces(s: &str) -> usize {
//       s.chars().take_while(|c| *c == ' ').count()
//     }

//     let code_line = line.to_string();
//     self.current_line += 1;

//     let base_highlights: Vec<(Range<usize>, Highlight)> =
//     // if let Some(cached) =
//     //   self.cache.get(line_index)
//     //   && cached.len() > 0
//     // {
//     //   cached.clone()
//     // } else
//     {
//       let cloned_line = code_line.clone();

//       let computed: Vec<(Range<usize>, Highlight)> = self
//         .ts_highlighter
//         .highlight_code(self.current_line, line.trim().to_string())
//         .into_iter()
//         .map(move |(_, color, (start, end))| {
//           let spaces = leading_spaces(&cloned_line);
//           (
//             Range {
//               start: spaces + start,
//               end: spaces + end,
//             },
//             Highlight(color),
//           )
//         })
//         .collect();

//       self.cache.push(computed.clone());
//       computed
//     };

//     Box::new(base_highlights.into_iter())
//   }

//   fn current_line(&self) -> usize {
//     self.current_line
//   }
// }

// /// The settings of a [`Highlighter`].
// #[derive(Debug, Clone, PartialEq)]
// pub struct CustomSettings {
//   /// The [`Highlighter`] will use the token to automatically determine
//   /// the grammar to use for highlighting.
//   pub token: String,

//   // The current cursor column.
//   pub col: usize,

//   // The current cursor line.
//   pub line: usize,

//   // The current file path.
//   pub file: String,

//   // Whether the engine is non modal.
//   pub is_modal: bool,
// }

// /// A highlight produced by a [`Highlighter`].
// #[derive(Debug, Clone)]
// pub struct Highlight(Color);

// impl Highlight {
//   /// Returns the color of this [`Highlight`].
//   pub fn color(&self) -> Color {
//     self.0
//   }
// }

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
  cache: Vec<Option<Vec<(Range<usize>, Highlight)>>>,
  file_path: String,
  last_text: Vec<String>,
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
      extension: settings.token.clone(),
      cursor_visible: false,
      cache: vec![],
      file_path: settings.file_path.clone(),
      last_text: vec![],
    }
  }

  fn update(&mut self, new_settings: &Self::Settings) {
    self.col = new_settings.col;
    self.cursor_line = new_settings.line;
    self.cursor_visible = true;

    self.current_line = 0;

    if self.file_path != new_settings.file_path {
      self.invalidate_cache();
      self.file_path = new_settings.file_path.clone();
    }

    if self.extension != new_settings.token {
      self.extension = new_settings.token.clone();
      self.ts_highlighter.set_extension(&new_settings.token);
      self.invalidate_cache();
    }
  }

  fn change_line(&mut self, line: usize) {
    if line < self.cache.len() {
      for i in line..self.cache.len() {
        self.cache[i] = None;
      }

      if line < self.last_text.len() {
        self.last_text.truncate(line);
      }
    }

    self.current_line = 0;
  }

  fn highlight_line(&mut self, line: &str) -> Self::Iterator<'_> {
    fn leading_spaces(s: &str) -> usize {
      s.chars().take_while(|c| *c == ' ').count()
    }

    let line_index = self.current_line;
    self.current_line += 1;

    while self.cache.len() <= line_index {
      self.cache.push(None);
    }

    while self.last_text.len() <= line_index {
      self.last_text.push(String::new());
    }

    let cache_valid = if let Some(_) = &self.cache[line_index] {
      self
        .last_text
        .get(line_index)
        .map_or(false, |last| last == line)
    } else {
      false
    };

    let base_highlights: Vec<(Range<usize>, Highlight)> = if cache_valid {
      // Use cached highlights
      self.cache[line_index].as_ref().unwrap().clone()
    } else {
      // Compute new highlights
      let trimmed_line = line.trim();
      let spaces = leading_spaces(line);

      let computed: Vec<(Range<usize>, Highlight)> = self
        .ts_highlighter
        .highlight_code(line_index, trimmed_line.to_string())
        .into_iter()
        .map(|(_, color, (start, end))| {
          (
            Range {
              start: spaces + start,
              end: spaces + end,
            },
            Highlight(color),
          )
        })
        .collect();

      // Cache the result and the line content
      self.cache[line_index] = Some(computed.clone());
      self.last_text[line_index] = line.to_string();

      computed
    };

    Box::new(base_highlights.into_iter())
  }

  fn current_line(&self) -> usize {
    self.current_line
  }
}

impl CustomHighlighter {
  /// Completely invalidate the cache (e.g., when file or language changes)
  fn invalidate_cache(&mut self) {
    self.cache.clear();
    self.last_text.clear();
    self.current_line = 0;
    // Reset bracket tracking in the tree-sitter highlighter
    self.ts_highlighter.brackets.clear();
  }
}

#[derive(Debug, Clone, PartialEq)]
pub struct CustomSettings {
  pub token: String,
  pub col: usize,
  pub line: usize,
  pub file_path: String,
  pub is_modal: bool,
}

#[derive(Debug, Clone)]
pub struct Highlight(Color);
impl Highlight {
  pub fn color(&self) -> Color {
    self.0
  }
}
