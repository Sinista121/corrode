use iced::Color;
use std::sync::{LazyLock, RwLock};

#[derive(Clone, Copy)]
pub enum Theme {
  OneDark,
  Dracula,
  SolarizedDark,
  SolarizedLight,
  Nord,
  Monokai,
  MaterialDark,
  MaterialLight,
  GruvboxDark,
  GruvboxLight,
}

static CURRENT_THEME: LazyLock<RwLock<Theme>> = LazyLock::new(|| RwLock::new(Theme::OneDark));

#[derive(Clone, Copy)]
pub enum Colors {
  Default,
  White,
  Red,
  Green,
  Yellow,
  Blue,
  Purple,
  Orange,
  Gray,
  Cyan,
  Teal,

  // Theme Colors
  Primary,
  Secondary,
  Dark,
  Surface,
  Scroller,
  Border,
  Background,
  Highlight,
  IndentHighlight,
}

impl Colors {
  pub fn get_color(self) -> Color {
    match self {
      Colors::Default => Color::from_rgba(0.0, 0.0, 0.0, 0.0),
      Colors::White => Color::from_rgba(1.0, 1.0, 1.0, 0.7),
      Colors::Red => Color::from_rgba(0.88, 0.42, 0.46, 1.0),
      Colors::Green => Color::from_rgba(0.6, 0.77, 0.47, 1.0),
      Colors::Yellow => Color::from_rgba(0.9, 0.75, 0.48, 1.0),
      Colors::Blue => Color::from_rgba(0.4, 0.69, 0.94, 1.0),
      Colors::Purple => Color::from_rgba(0.77, 0.47, 0.87, 1.0),
      Colors::Orange => Color::from_rgba(0.9, 0.65, 0.43, 1.0),
      Colors::Gray => Color::from_rgba(0.5, 0.5, 0.5, 1.0),
      Colors::Cyan => Color::from_rgba(0.34, 0.71, 0.76, 1.0),
      Colors::Teal => Color::from_rgba(0.337, 0.714, 0.761, 1.0),

      role => {
        let theme = *CURRENT_THEME.read().unwrap();
        match theme {
          Theme::OneDark => match role {
            Colors::Primary => Color::from_rgba(0.16, 0.17, 0.2, 1.0),
            Colors::Secondary => Color::from_rgba(0.26, 0.27, 0.3, 1.0),
            Colors::Dark => Color::from_rgba(0.11, 0.12, 0.15, 1.0),
            Colors::Surface => Color::from_rgba(0.13, 0.14, 0.17, 1.0),
            Colors::Scroller => Color::from_rgba(0.26, 0.27, 0.3, 0.4),
            Colors::Border => Color::from_rgba(0.21, 0.22, 0.25, 1.0),
            Colors::Background => Color::from_rgba(0.12, 0.13, 0.16, 1.0),
            Colors::Highlight => Color::from_rgba(1.0, 1.0, 1.0, 0.1),
            Colors::IndentHighlight => Color::from_rgba(1.0, 1.0, 1.0, 0.2),
            _ => unreachable!(),
          },
          Theme::Dracula => match role {
            Colors::Primary => Color::from_rgba(0.28, 0.24, 0.35, 1.0),
            Colors::Secondary => Color::from_rgba(0.36, 0.32, 0.47, 1.0),
            Colors::Dark => Color::from_rgba(0.15, 0.12, 0.20, 1.0),
            Colors::Surface => Color::from_rgba(0.40, 0.36, 0.52, 1.0),
            Colors::Scroller => Color::from_rgba(0.90, 0.75, 0.90, 0.25),
            Colors::Border => Color::from_rgba(0.55, 0.45, 0.65, 1.0),
            Colors::Background => Color::from_rgba(0.18, 0.16, 0.22, 1.0),
            Colors::Highlight => Color::from_rgba(0.96, 0.56, 0.76, 0.40),
            Colors::IndentHighlight => Color::from_rgba(0.96, 0.56, 0.76, 0.55),
            _ => unreachable!(),
          },

          Theme::SolarizedDark => match role {
            Colors::Primary => Color::from_rgba(0.00, 0.17, 0.21, 1.0),
            Colors::Secondary => Color::from_rgba(0.07, 0.21, 0.25, 1.0),
            Colors::Dark => Color::from_rgba(0.02, 0.13, 0.16, 1.0),
            Colors::Surface => Color::from_rgba(0.09, 0.23, 0.27, 1.0),
            Colors::Scroller => Color::from_rgba(0.42, 0.48, 0.50, 0.35),
            Colors::Border => Color::from_rgba(0.27, 0.36, 0.38, 1.0),
            Colors::Background => Color::from_rgba(0.00, 0.15, 0.18, 1.0),
            Colors::Highlight => Color::from_rgba(0.57, 0.63, 0.00, 0.40),
            Colors::IndentHighlight => Color::from_rgba(0.57, 0.63, 0.00, 0.55),
            _ => unreachable!(),
          },

          Theme::SolarizedLight => match role {
            Colors::Primary => Color::from_rgba(0.93, 0.91, 0.84, 1.0),
            Colors::Secondary => Color::from_rgba(0.88, 0.86, 0.79, 1.0),
            Colors::Dark => Color::from_rgba(0.82, 0.80, 0.73, 1.0),
            Colors::Surface => Color::from_rgba(0.95, 0.93, 0.87, 1.0),
            Colors::Scroller => Color::from_rgba(0.42, 0.48, 0.50, 0.35),
            Colors::Border => Color::from_rgba(0.70, 0.68, 0.61, 1.0),
            Colors::Background => Color::from_rgba(0.97, 0.95, 0.89, 1.0),
            Colors::Highlight => Color::from_rgba(0.42, 0.55, 0.75, 0.40),
            Colors::IndentHighlight => Color::from_rgba(0.42, 0.55, 0.75, 0.55),
            _ => unreachable!(),
          },

          Theme::Nord => match role {
            Colors::Primary => Color::from_rgba(0.18, 0.20, 0.25, 1.0),
            Colors::Secondary => Color::from_rgba(0.24, 0.27, 0.33, 1.0),
            Colors::Dark => Color::from_rgba(0.12, 0.13, 0.16, 1.0),
            Colors::Surface => Color::from_rgba(0.28, 0.31, 0.37, 1.0),
            Colors::Scroller => Color::from_rgba(0.53, 0.65, 0.76, 0.35),
            Colors::Border => Color::from_rgba(0.37, 0.43, 0.51, 1.0),
            Colors::Background => Color::from_rgba(0.17, 0.19, 0.23, 1.0),
            Colors::Highlight => Color::from_rgba(0.36, 0.54, 0.67, 0.40),
            Colors::IndentHighlight => Color::from_rgba(0.36, 0.54, 0.67, 0.55),
            _ => unreachable!(),
          },

          Theme::Monokai => match role {
            Colors::Primary => Color::from_rgba(0.15, 0.15, 0.12, 1.0),
            Colors::Secondary => Color::from_rgba(0.19, 0.20, 0.15, 1.0),
            Colors::Dark => Color::from_rgba(0.10, 0.10, 0.08, 1.0),
            Colors::Surface => Color::from_rgba(0.22, 0.22, 0.18, 1.0),
            Colors::Scroller => Color::from_rgba(0.90, 0.80, 0.45, 0.35),
            Colors::Border => Color::from_rgba(0.50, 0.50, 0.45, 1.0),
            Colors::Background => Color::from_rgba(0.12, 0.12, 0.10, 1.0),
            Colors::Highlight => Color::from_rgba(0.96, 0.47, 0.20, 0.40),
            Colors::IndentHighlight => Color::from_rgba(0.96, 0.47, 0.20, 0.55),
            _ => unreachable!(),
          },

          Theme::MaterialDark => match role {
            Colors::Primary => Color::from_rgba(0.12, 0.12, 0.12, 1.0),
            Colors::Secondary => Color::from_rgba(0.18, 0.18, 0.18, 1.0),
            Colors::Dark => Color::from_rgba(0.08, 0.08, 0.08, 1.0),
            Colors::Surface => Color::from_rgba(0.22, 0.22, 0.22, 1.0),
            Colors::Scroller => Color::from_rgba(0.25, 0.60, 0.90, 0.35),
            Colors::Border => Color::from_rgba(0.40, 0.40, 0.40, 1.0),
            Colors::Background => Color::from_rgba(0.10, 0.10, 0.10, 1.0),
            Colors::Highlight => Color::from_rgba(0.25, 0.60, 0.90, 0.40),
            Colors::IndentHighlight => Color::from_rgba(0.25, 0.60, 0.90, 0.55),
            _ => unreachable!(),
          },

          Theme::MaterialLight => match role {
            Colors::Primary => Color::from_rgba(0.95, 0.95, 0.95, 1.0),
            Colors::Secondary => Color::from_rgba(0.92, 0.92, 0.92, 1.0),
            Colors::Dark => Color::from_rgba(0.82, 0.82, 0.82, 1.0),
            Colors::Surface => Color::from_rgba(0.98, 0.98, 0.98, 1.0),
            Colors::Scroller => Color::from_rgba(0.25, 0.60, 0.90, 0.35),
            Colors::Border => Color::from_rgba(0.75, 0.75, 0.75, 1.0),
            Colors::Background => Color::from_rgba(0.97, 0.97, 0.97, 1.0),
            Colors::Highlight => Color::from_rgba(0.25, 0.60, 0.90, 0.40),
            Colors::IndentHighlight => Color::from_rgba(0.25, 0.60, 0.90, 0.55),
            _ => unreachable!(),
          },

          Theme::GruvboxDark => match role {
            Colors::Primary => Color::from_rgba(0.16, 0.13, 0.10, 1.0),
            Colors::Secondary => Color::from_rgba(0.22, 0.18, 0.13, 1.0),
            Colors::Dark => Color::from_rgba(0.10, 0.08, 0.05, 1.0),
            Colors::Surface => Color::from_rgba(0.26, 0.20, 0.15, 1.0),
            Colors::Scroller => Color::from_rgba(0.92, 0.73, 0.23, 0.35),
            Colors::Border => Color::from_rgba(0.45, 0.35, 0.25, 1.0),
            Colors::Background => Color::from_rgba(0.15, 0.12, 0.08, 1.0),
            Colors::Highlight => Color::from_rgba(0.92, 0.73, 0.23, 0.40),
            Colors::IndentHighlight => Color::from_rgba(0.92, 0.73, 0.23, 0.55),
            _ => unreachable!(),
          },

          Theme::GruvboxLight => match role {
            Colors::Primary => Color::from_rgba(0.98, 0.95, 0.90, 1.0),
            Colors::Secondary => Color::from_rgba(0.92, 0.87, 0.79, 1.0),
            Colors::Dark => Color::from_rgba(0.85, 0.80, 0.72, 1.0),
            Colors::Surface => Color::from_rgba(0.96, 0.91, 0.83, 1.0),
            Colors::Scroller => Color::from_rgba(0.80, 0.53, 0.20, 0.35),
            Colors::Border => Color::from_rgba(0.70, 0.65, 0.58, 1.0),
            Colors::Background => Color::from_rgba(0.98, 0.94, 0.88, 1.0),
            Colors::Highlight => Color::from_rgba(0.80, 0.53, 0.20, 0.40),
            Colors::IndentHighlight => Color::from_rgba(0.80, 0.53, 0.20, 0.55),
            _ => unreachable!(),
          },
        }
      }
    }
  }
}

pub fn set_theme(theme: Theme) {
  *CURRENT_THEME.write().unwrap() = theme;
}
