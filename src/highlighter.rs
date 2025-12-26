use std::{cell::RefCell, collections::HashMap, rc::Rc};

use iced::Color;
use tree_sitter_highlight::{
  Highlight, HighlightConfiguration, HighlightEvent, Highlighter as TSHighlighter,
};

use tree_sitter_javascript::{
  HIGHLIGHT_QUERY as JS_HQ, INJECTIONS_QUERY as JS_INJ, JSX_HIGHLIGHT_QUERY as JSX_HQ,
  LANGUAGE as JS_LANG,
};
use tree_sitter_python::{HIGHLIGHTS_QUERY as PY_HQ, LANGUAGE as PY_LANG};
use tree_sitter_rust::{
  HIGHLIGHTS_QUERY as RUST_HQ, INJECTIONS_QUERY as RUST_INJ, LANGUAGE as RUST_LANG,
};
// use tree_sitter_typescript::{
//   HIGHLIGHTS_QUERY as TS_HQ, LANGUAGE_TSX as TSX_LANG, LANGUAGE_TYPESCRIPT as TS_LANG,
// };

use crate::colors::Colors;

const HIGHLIGHT_RULES: [(&str, Colors); 29] = [
  ("keyword", Colors::Purple),
  ("function", Colors::Blue),
  ("string", Colors::Green),
  ("comment", Colors::Gray),
  ("number", Colors::Orange),
  ("type", Colors::Yellow),
  ("operator", Colors::Cyan),
  ("variable", Colors::Red),
  ("module", Colors::Blue),
  ("constant", Colors::Yellow),
  ("property", Colors::Red),
  ("attribute", Colors::Green),
  ("constructor", Colors::Yellow),
  ("enum", Colors::Purple),
  ("interface", Colors::Blue),
  ("method", Colors::Orange),
  ("parameter", Colors::Yellow),
  ("field", Colors::Red),
  ("namespace", Colors::Purple),
  ("identifier", Colors::Yellow),
  ("variable.parameter", Colors::Red),
  ("variable.builtin", Colors::Purple),
  ("punctuation.bracket", Colors::Orange),
  ("type.builtin", Colors::Yellow),
  ("function.call", Colors::Purple),
  ("variable.builtin", Colors::Yellow),
  ("mutable", Colors::Orange),
  ("string.special", Colors::Yellow),
  ("format_specifier", Colors::Yellow),
];

fn highlight_names() -> Vec<&'static str> {
  HIGHLIGHT_RULES.iter().map(|(name, _)| *name).collect()
}

fn highlight_color(code: Highlight) -> Color {
  let idx = code.0;
  if idx < HIGHLIGHT_RULES.len() {
    Colors::get_color(HIGHLIGHT_RULES[idx].1)
  } else {
    Colors::get_color(Colors::White)
  }
}

#[derive(Debug)]
pub struct BracketData {
  pub start: (usize, usize),
  pub end: Option<(usize, usize)>,
}

pub struct Highlighter {
  configs: HashMap<String, LanguageData>,
  current_config: Rc<HighlightConfiguration>,
  highlighter: RefCell<TSHighlighter>,
  pub brackets: Vec<BracketData>,
}

struct LanguageData {
  config: Rc<HighlightConfiguration>,
}

impl Highlighter {
  pub fn new() -> Self {
    let mut config =
      HighlightConfiguration::new(RUST_LANG.into(), "rs", RUST_HQ, RUST_INJ, "").unwrap();
    config.configure(&highlight_names());

    // println!("HIGHLIGHTS: \n{}", RUST_HQ);

    Self {
      configs: HashMap::new(),
      highlighter: RefCell::new(TSHighlighter::new()),
      brackets: vec![],
      current_config: Rc::new(config),
    }
  }

  pub fn set_extension(&mut self, extension: &str) {
    let current_ld = self.get_config(extension);
    self.current_config = current_ld.config.clone();
  }

  fn get_config(&mut self, extension: &str) -> &mut LanguageData {
    if !self.configs.contains_key(extension) {
      let (language, highlights, injections) = match extension {
        "rs" | "rust" => (RUST_LANG, RUST_HQ, RUST_INJ),
        "js" | "javascript" => (JS_LANG, JS_HQ, JS_INJ),
        "jsx" => (JS_LANG, JSX_HQ, JS_INJ),
        "py" | "python" => (PY_LANG, PY_HQ, ""),
        "ts" | "typescript" => (JS_LANG, JS_HQ, JS_INJ),
        "tsx" => (JS_LANG, JS_HQ, JS_INJ),
        _ => (RUST_LANG, RUST_HQ, RUST_INJ),
      };

      let mut config =
        HighlightConfiguration::new(language.into(), extension, highlights, injections, "")
          .unwrap();

      config.configure(&highlight_names());

      self.configs.insert(
        extension.to_string(),
        LanguageData {
          config: Rc::new(config),
        },
      );
    }

    self.configs.get_mut(extension).unwrap()
  }

  pub fn highlight_code<'a>(
    &'a mut self,
    current_line: usize,
    code_line: String,
  ) -> Vec<(String, Color, (usize, usize))> {
    let config = &self.current_config;

    let mut m_highlight = (self.highlighter).borrow_mut();
    let mut highlight_row = vec![];

    let highlights = m_highlight
      .highlight(config, code_line.as_bytes(), None, |_| None)
      .unwrap();

    let start_bracks = ["[", "{", "("];
    let end_bracks = ["]", "}", ")"];

    let mut current = None;
    for event in highlights {
      match event.unwrap() {
        HighlightEvent::HighlightStart(s) => current = Some(s),
        HighlightEvent::HighlightEnd => current = None,
        HighlightEvent::Source { start, end } => {
          let text = code_line.get(start..end).unwrap_or("").to_owned();

          if start_bracks.contains(&text.as_str()) {
            self.brackets.push(BracketData {
              start: (current_line, end),
              end: None,
            });
          } else if end_bracks.contains(&text.as_str()) {
            let mut filtered: Vec<&mut BracketData> = vec![];
            for data in self.brackets.iter_mut() {
              if data.end.is_none() {
                filtered.push(data);
              }
            }
            if let Some(pair) = filtered.last_mut() {
              pair.end = Some((current_line, end));
            }
          }

          let color = if let Some(code) = current {
            highlight_color(code)
          } else {
            Colors::get_color(Colors::White)
          };

          highlight_row.push((text, color, (start, end)));
        }
      }
    }

    highlight_row
  }
}
