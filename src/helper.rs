use crate::colors::Colors;
use iced::{Background, Color, border::Radius, widget};
use std::path::PathBuf;

//FUNCTIONS
pub fn border_radius(r: f32) -> Radius {
  Radius::new(iced::Pixels(r))
}

pub fn background_color(c: Color) -> Option<Background> {
  Some(Background::Color(c))
}

pub fn line(direction: &str, size: f32) -> widget::Rule<'static> {
  let mut rule = widget::rule::horizontal(size);

  if direction == "vertical" {
    rule = widget::rule::vertical(size);
  }

  rule.style(|_| widget::rule::Style {
    color: Colors::Secondary.get_color(),
    radius: border_radius(0.0),
    fill_mode: widget::rule::FillMode::Full,
    snap: false,
  })
}

pub fn get_language_svg(ext: String) -> &'static str {
  match ext.as_str() {
    "js" | "mjs" | "cjs" => "js.svg",
    "jsx" | "tsx" => "react.svg",
    "ts" => "ts.svg",
    "rs" => "rust.svg",
    "py" => "python.svg",
    "css" => "css.svg",
    "html" => "html.svg",
    "svg" => "svg.svg",
    "ico" | "png" | "jpg" | "jpeg" | "webp" | "gif" => "img.svg",
    "md" => "md.svg",
    "json" => "json.svg",
    "gitignore" => "git.svg",
    "lock" => "lock.svg",
    "toml" => "toml.svg",
    _ => "file-white.svg",
  }
}

pub fn get_language_emoji(ext: String) -> &'static str {
  match ext.as_str() {
    "toml" => "A",
    "ts" => "B",
    "md" => "C",
    "css" => "D",
    "gitignore" => "E",
    "html" => "F",

    // "js" | "mjs" | "cjs" => "js.svg",
    // "jsx" | "tsx" => "react.svg",
    // "rs" => "rust.svg",
    // "py" => "python.svg",
    // "svg" => "svg.svg",
    // "ico" | "png" | "jpg" | "jpeg" | "webp" | "gif" => "img.svg",
    // "json" => "json.svg",
    // "lock" => "lock.svg",
    _ => "NONE",
  }
}

pub fn get_path(p: String) -> PathBuf {
  if let Ok(manifest_dir) = std::env::var("CARGO_MANIFEST_DIR") {
    return std::path::PathBuf::from(manifest_dir).join(p);
  } else {
    return std::env::current_exe()
      .expect("Failed to get exe path")
      .parent()
      .expect("Failed to get parent dir")
      .join(p);
  };
}

pub fn svg(path: &str, size: f32) -> widget::Svg<'_> {
  let mut split = path.split("-");
  let svg_name = split.next().unwrap().replace(".svg", "");

  let svg_path = get_path(format!("svg/{svg_name}.svg"));
  let svg = widget::svg(iced::advanced::svg::Handle::from_path(svg_path))
    .width(size)
    .height(size);

  if let Some(color) = split.next() {
    match color.replace(".svg", "").as_str() {
      "white" => svg.style(|_, _| widget::svg::Style {
        color: Some(Colors::White.get_color()),
      }),
      "orange" => svg.style(|_, _| widget::svg::Style {
        color: Some(Colors::Orange.get_color()),
      }),
      "red" => svg.style(|_, _| widget::svg::Style {
        color: Some(Colors::Red.get_color()),
      }),
      _ => svg,
    }
  } else {
    svg
  }
}

//MACROS
#[macro_export]
macro_rules! padding {
  // This matches (top = 10.0, bottom = 10.0) etc..
  ($($key:ident = $value:expr),*) => {{
    let mut pad = iced::Padding {
      top: 0.0,
      bottom: 0.0,
      left: 0.0,
      right: 0.0
    };

    // modifies the struct with key and value.
    $(pad.$key = $value;)*
    pad
  }}
}

#[macro_export]
macro_rules! border {
  ($($key:ident = $value:expr),*) => {{
    use crate::colors::Colors;

    #[allow(unused_mut)]
    let mut bord = iced::Border {
      color: Colors::get_color(Colors::Default),
      width: 0.0,
      radius: crate::helper::border_radius(0.0),
    };

    $(bord.$key = $value;)*
    bord
  }}
}

#[macro_export]
macro_rules! button_style {
  ($($key:ident = $value:expr),*) => {{
    use crate::colors::Colors;

    let default_color = Colors::get_color(Colors::Default);

    #[allow(unused_mut)]
    let mut style = iced::widget::button::Style {
      snap: true,
      background: crate::helper::background_color(default_color),
      text_color: Colors::get_color(Colors::White),
      border: border!(),
      shadow: iced::Shadow {
        color: default_color,
        offset: iced::Vector::new(0.0, 0.0),
        blur_radius: 0.0,
      },
    };

    $(style.$key = $value;)*
    style
  }}
}

#[macro_export]
macro_rules! container_style {
  ($($key:ident = $value:expr),*) => {{
    use crate::colors::Colors;

    let default_color = Colors::get_color(Colors::Default);

    #[allow(unused_mut)]
    let mut style = iced::widget::container::Style {
      snap: true,
      background: crate::helper::background_color(default_color),
      text_color: Some(Colors::get_color(Colors::White)),
      border: border!(),
      shadow: iced::Shadow {
        color: default_color,
        offset: iced::Vector::new(0.0, 0.0),
        blur_radius: 0.0,
      },
    };

    $(style.$key = $value;)*
    style
  }}
}
