use std::{cell::RefCell, collections::HashMap, rc::Rc};

use iced::Color;
use tree_sitter_highlight::{
  Highlight, HighlightConfiguration, HighlightEvent, Highlighter as TSHighlighter,
};

use tree_sitter_javascript::{
  HIGHLIGHT_QUERY as JS_HQ, JSX_HIGHLIGHT_QUERY as JSX_HQ, LANGUAGE as JS_LANG,
};
use tree_sitter_python::{HIGHLIGHTS_QUERY as PY_HQ, LANGUAGE as PY_LANG};
use tree_sitter_rust::{HIGHLIGHTS_QUERY as RUST_HQ, LANGUAGE as RUST_LANG};
// use tree_sitter_typescript::{
//   HIGHLIGHTS_QUERY as TS_HQ, LANGUAGE_TSX as TSX_LANG, LANGUAGE_TYPESCRIPT as TS_LANG,
// };

use crate::colors::Colors;

const HIGHLIGHT_NAMES: [&str; 25] = [
  "keyword",
  "function",
  "string",
  "comment",
  "number", //5
  "type",
  "operator",
  "variable",
  "module",
  "constant", //10
  "property",
  "attribute",
  "class",
  "constructor",
  "enum", //15
  "interface",
  "method",
  "parameter",
  "field",
  "namespace", //20
  "identifier",
  "variable.parameter",
  "punctuation.bracket",
  "type.builtin",
  "function.call",
];

const HIGHLIGHT_COLORS: [Colors; 25] = [
  Colors::Purple,
  Colors::Blue,
  Colors::Green,
  Colors::Gray,
  Colors::Orange,
  Colors::Yellow,
  Colors::Cyan,
  Colors::Red,
  Colors::Blue,
  Colors::Yellow,
  Colors::Blue,
  Colors::Green,
  Colors::Red,
  Colors::Yellow,
  Colors::Cyan,
  Colors::Blue,
  Colors::Orange,
  Colors::Yellow,
  Colors::Red,
  Colors::Purple,
  Colors::Red,
  Colors::Red,
  Colors::Orange,
  Colors::Yellow,
  Colors::Purple,
];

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
    println!("[HIGHLIGHTER]: INITIALIZED");

    Self {
      configs: HashMap::new(),
      highlighter: RefCell::new(TSHighlighter::new()),
      brackets: vec![],
      current_config: Rc::new(
        HighlightConfiguration::new(JS_LANG.into(), "js", JS_HQ, "", "").unwrap(),
      ),
    }
  }

  pub fn set_extension(&mut self, extension: &str) {
    println!(
      "[HIGHLIGHTER]: Extension Set -> .{}",
      extension.to_lowercase()
    );

    let current_ld = self.get_config(extension);
    self.current_config = current_ld.config.clone();
  }

  fn get_config(&mut self, extension: &str) -> &mut LanguageData {
    if !self.configs.contains_key(extension) {
      let (language, highlights) = match extension {
        "rs" => (RUST_LANG, RUST_HQ),
        "js" => (JS_LANG, JS_HQ),
        "jsx" => (JS_LANG, JSX_HQ),
        "py" => (PY_LANG, PY_HQ),
        "ts" => (JS_LANG, JS_HQ),
        "tsx" => (JS_LANG, JS_HQ),
        _ => (JS_LANG, JS_HQ),
      };

      let mut config =
        HighlightConfiguration::new(language.into(), extension, highlights, "", "").unwrap();

      config.configure(&HIGHLIGHT_NAMES);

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
      .highlight(&config, code_line.as_bytes(), None, |_| None)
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
            // println!("BRACKET POS: {}, {}, {}", text, current_line, end);

            self.brackets.push(BracketData {
              start: (current_line, end),
              end: None,
            });
          } else if end_bracks.contains(&text.as_str()) {
            // println!("END BRACKET POS: {}, {}, {}", text, current_line, end);

            let mut filtered: Vec<&mut BracketData> = vec![];

            for data in self.brackets.iter_mut() {
              if let None = data.end {
                filtered.push(data);
              }
            }

            let last = filtered.last_mut();
            if let Some(pair) = last {
              pair.end = Some((current_line, end));
            }
          }

          highlight_row.push((text, Highlighter::colorize(current), (start, end)));
        }
      }
    }

    highlight_row
  }

  fn colorize<'a>(group: Option<Highlight>) -> Color {
    if let Some(code) = group {
      Colors::get_color(HIGHLIGHT_COLORS[code.0])
    } else {
      Colors::get_color(Colors::White)
    }
  }
}
