use iced::{
  Color, Element, Length, Theme,
  alignment::{Horizontal, Vertical},
  widget::{self, button, scrollable::Direction},
};

use crate::{
  CODE_FONT, EDITOR_FONT_SIZE, EDITOR_ROW_HEIGHT, Editor, LINE_HEIGHT,
  app::view::{editor_stack::editor_stack, extensions::extensions, settings::settings},
  border, button_style,
  colors::Colors,
  components::scrollable::scrollable,
  container_style, extenders,
  helper::{self, background_color, border_radius, line},
  message::Message,
  padding,
};

pub fn editor_pane(editor: &Editor) -> Element<'_, Message> {
  let mut number_column = widget::column![];
  for i in 1..(editor.content.lines().count() + 1) {
    number_column = number_column.push(widget::container(
      widget::text!("{i}")
        .size(EDITOR_FONT_SIZE)
        .line_height(LINE_HEIGHT)
        .font(CODE_FONT)
        .style(move |_| widget::text::Style {
          color: if editor.editor_state.focused == (i - 1) as i32 {
            Some(Colors::White.get_color())
          } else {
            Some(Colors::IndentHighlight.get_color())
          },
        }),
    ));
  }

  let mut tab_row = widget::row![];
  let tab_font_size = EDITOR_FONT_SIZE;

  for item in editor.editor_state.tabs.clone() {
    let filename = std::path::Path::new(&item.path)
      .file_name()
      .and_then(|s| s.to_str())
      .unwrap_or("")
      .to_string();

    let ext = filename.clone().split(".").last().unwrap_or("").to_string();

    tab_row = tab_row.push(widget::row![
      widget::button(
        widget::row![
          helper::svg(helper::get_language_svg(ext), tab_font_size),
          widget::container(widget::text!("{}", filename).size(tab_font_size - 1.0)),
          button(helper::svg("close-white.svg", tab_font_size))
            .style(|_: &Theme, status: widget::button::Status| {
              match status {
                widget::button::Status::Hovered => {
                  button_style!(
                    border = border!(radius = border_radius(3.0)),
                    background = background_color(Colors::Secondary.get_color())
                  )
                }
                _ => button_style!(),
              }
            })
            .width(Length::Shrink)
            .padding(2)
            .on_press(Message::CloseTab(item.path.clone()))
        ]
        .height(Length::Fill)
        .width(Length::Shrink)
        .align_y(Vertical::Center)
        .spacing(8)
      )
      .padding([5, 10])
      .on_press(Message::ActivateTab(item.path))
      .style(move |_, status: widget::button::Status| {
        match status {
          widget::button::Status::Hovered => {
            button_style!(background = background_color(Colors::Highlight.get_color()))
          }
          _ => {
            if item.is_open {
              button_style!(background = background_color(Colors::Primary.get_color()))
            } else {
              button_style!()
            }
          }
        }
      }),
      line("vertical", 1.0)
    ])
  }

  return widget::container(
    widget::mouse_area(if editor.editor_state.file_open {
      widget::container(widget::column![
        widget::container(widget::row![
          widget::scrollable(tab_row.spacing(0.1))
            .direction(Direction::Horizontal(
              widget::scrollable::Scrollbar::default()
                .width(iced::Pixels(5.0))
                .scroller_width(iced::Pixels(5.0))
            ))
            .width(Length::FillPortion(2)),
          line("vertical", 1.0),
          widget::container(
            widget::row![
              button(helper::svg("save-white.svg", EDITOR_FONT_SIZE + 3.0))
                .style(|_: &Theme, status: widget::button::Status| {
                  match status {
                    widget::button::Status::Hovered => {
                      button_style!(
                        border = border!(radius = border_radius(3.0)),
                        background = background_color(Colors::Secondary.get_color())
                      )
                    }
                    _ => button_style!(),
                  }
                })
                .width(Length::Shrink)
                .padding(2)
                .on_press(Message::None()),
              button(helper::svg("search.svg", EDITOR_FONT_SIZE + 3.0))
                .style(|_: &Theme, status: widget::button::Status| {
                  match status {
                    widget::button::Status::Hovered => {
                      button_style!(
                        border = border!(radius = border_radius(3.0)),
                        background = background_color(Colors::Secondary.get_color())
                      )
                    }
                    _ => button_style!(),
                  }
                })
                .width(Length::Shrink)
                .padding(2)
                .on_press(Message::None())
            ]
            .padding([0, 3])
            .spacing(5)
            .align_y(Vertical::Center)
            .height(Length::Fill)
          )
          .padding(5)
          .width(Length::Shrink)
          .height(Length::Fill)
          .style(|_| container_style!(background = background_color(Colors::Primary.get_color())))
        ])
        .width(Length::Fill)
        .height(EDITOR_ROW_HEIGHT)
        .style(|_| container_style!(background = background_color(Colors::Background.get_color()))),
        line("horizontal", 1.0),
        widget::container(
          widget::row![
            widget::container(
              scrollable(
                editor.editor_state.scrollable_offset,
                widget::column![number_column, widget::container("").height(35)]
              )
              .id("number-column")
              .width(Length::Shrink)
              .style(|_, _| extenders::Scrollable::Style {
                container: container_style!(
                  background = background_color(Colors::Default.get_color())
                ),
                gap: None,
                horizontal_rail: extenders::Scrollable::Rail {
                  background: Some(iced::Background::Color(Colors::get_color(Colors::Default))),
                  border: border!(),
                  scroller: extenders::Scrollable::Scroller {
                    border: border!(),
                    color: Colors::Default.get_color(),
                  },
                },
                vertical_rail: extenders::Scrollable::Rail {
                  background: Some(iced::Background::Color(Colors::get_color(Colors::Default))),
                  border: border!(),
                  scroller: extenders::Scrollable::Scroller {
                    border: border!(),
                    color: Colors::Default.get_color(),
                  },
                },
              })
            ),
            editor_stack(editor)
          ]
          .spacing(20)
          .padding(padding!(left = 20.0, top = 5.0, bottom = 5.0, right = 5.0))
        )
        .style(|_| {
          if editor.editor_state.editor_drop_active {
            container_style!(border = border!(color = Color::WHITE, width = 2.0))
          } else {
            container_style!()
          }
        })
      ])
      .width(Length::Fill)
      .height(Length::Fill)
    } else {
      if editor.settings.is_open {
        settings(editor)
      } else if editor.extensions.is_open {
        extensions(editor)
      } else {
        widget::container(
          widget::column![
            widget::image("logo-test.png").width(250).height(250),
            widget::text!("Open a file to start editing...").size(18.0)
          ]
          .align_x(Horizontal::Center),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(Horizontal::Center)
        .align_y(Vertical::Center)
        .style(|_| {
          if editor.editor_state.editor_drop_active {
            container_style!(border = border!(color = Color::WHITE, width = 2.0))
          } else {
            container_style!()
          }
        })
      }
    })
    .on_release(Message::EditorDrop())
    .on_exit(Message::EditorEnter(false))
    .on_enter(Message::EditorEnter(true)),
  )
  .height(Length::Fill)
  .width(Length::Fill)
  .style(|_| container_style!(background = background_color(Colors::Primary.get_color())))
  .into();
}
