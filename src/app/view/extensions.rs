use iced::{
  Length, Theme,
  alignment::Vertical,
  widget::{self, Container, button, image},
};

use crate::{
  EDITOR_FONT_SIZE, EDITOR_ROW_HEIGHT, Editor, border, button_style,
  colors::Colors,
  container_style,
  helper::{self, background_color, border_radius, line},
  message::Message,
};

pub fn extensions(editor: &Editor) -> Container<'_, Message> {
  let mut extensions_res = widget::column![].spacing(10);

  for ext in &editor.extensions.results {
    let icon_widget = if let Some(handle) = editor.extensions.extension_icons.get(&ext.id) {
      widget::container(
        image(handle.clone())
          .width(48)
          .height(48)
          .content_fit(iced::ContentFit::Cover)
          .border_radius(border_radius(6.0)),
      )
    } else {
      widget::container(helper::svg("puzzle-white.svg", 32.0))
    };

    extensions_res = extensions_res.push(
      widget::container(
        widget::row![
          widget::container(icon_widget)
            .width(48)
            .height(48)
            .center(48)
            .padding(2)
            .style(|_: &Theme| {
              container_style!(
                border = border!(
                  radius = border_radius(6.0),
                  width = 2.0,
                  color = Colors::Highlight.get_color()
                )
              )
            }),
          widget::column![
            widget::row![
              widget::text(&ext.name).size(EDITOR_FONT_SIZE),
              widget::text!("v{}", ext.version)
                .size(EDITOR_FONT_SIZE - 4.0)
                .color([0.5, 0.5, 0.5]),
            ]
            .align_y(Vertical::Bottom)
            .spacing(10),
            widget::text(&ext.description)
              .size(EDITOR_FONT_SIZE - 2.0)
              .color([0.7, 0.7, 0.7]),
            widget::text(&ext.author)
              .size(EDITOR_FONT_SIZE - 4.0)
              .color([0.5, 0.5, 0.5]),
          ]
          .spacing(5),
          widget::space::horizontal(),
          {
            if editor.extensions.installed.contains(&ext.id) {
              button(
                widget::row![
                  widget::text("Uninstall").size(14),
                  helper::svg("trash-white.svg", 20.0),
                ]
                .spacing(5)
                .align_y(Vertical::Center),
              )
              .on_press(Message::UninstallExtension(ext.id.clone()))
            } else if editor.extensions.installing_queue.contains(&ext.id) {
              button(widget::text("Installing").size(14))
            } else {
              button(
                widget::row![
                  widget::text("Install").size(14),
                  helper::svg("download-white.svg", 20.0),
                ]
                .spacing(5)
                .align_y(Vertical::Center),
              )
              .on_press(Message::InstallExtension(ext.id.clone()))
            }
          }
          .style(|_, status: widget::button::Status| {
            match status {
              widget::button::Status::Hovered => {
                button_style!(
                  background = background_color(Colors::Highlight.get_color()),
                  border = border!(
                    radius = border_radius(6.0),
                    width = 1.0,
                    color = Colors::Highlight.get_color()
                  )
                )
              }
              widget::button::Status::Pressed => {
                button_style!(
                  background = background_color(Colors::Highlight.get_color().scale_alpha(0.8)),
                  border = border!(
                    radius = border_radius(6.0),
                    width = 1.0,
                    color = Colors::Highlight.get_color()
                  )
                )
              }
              _ => {
                button_style!(
                  background = background_color(Colors::Primary.get_color()),
                  border = border!(
                    radius = border_radius(6.0),
                    width = 1.0,
                    color = Colors::Border.get_color()
                  )
                )
              }
            }
          })
          .padding([8, 16])
        ]
        .spacing(15),
      )
      .padding(15)
      .width(Length::Fill)
      .style(|_| {
        container_style!(
          background = background_color(Colors::Dark.get_color()),
          border = border!(
            radius = border_radius(8.0),
            width = 2.0,
            color = Colors::Border.get_color()
          )
        )
      }),
    );
  }

  return widget::container(widget::column![
    widget::container(
      widget::row![
        "Extensions",
        widget::space::horizontal(),
        widget::container(
          button(helper::svg("return-white.svg", 18.0))
            .style(|_: &Theme, status: widget::button::Status| {
              match status {
                widget::button::Status::Hovered => {
                  button_style!(
                    border = border!(radius = border_radius(3.0)),
                    background = background_color(Colors::Highlight.get_color())
                  )
                }
                _ => button_style!(),
              }
            })
            .width(Length::Shrink)
            .padding(3)
            .on_press(Message::ToggleExtensions())
        )
      ]
      .height(Length::Fill)
      .align_y(Vertical::Center)
    )
    .width(Length::Fill)
    .height(EDITOR_ROW_HEIGHT)
    .padding([0, 10])
    .style(|_| { container_style!(background = background_color(Colors::Surface.get_color())) }),
    line("horizontal", 1.0),
    widget::container(widget::row![
      widget::container(
        widget::column![
          widget::container(
            widget::text_input("Search for extensions...", "")
              .padding(10)
              .style(|_: &Theme, status: widget::text_input::Status| {
                widget::text_input::Style {
                  background: background_color(Colors::Dark.get_color()).unwrap(),
                  border: border!(
                    radius = border_radius(6.0),
                    width = 2.0,
                    color = Colors::Border.get_color()
                  ),
                  icon: iced::Color::WHITE,
                  placeholder: iced::Color::from_rgb(0.5, 0.5, 0.5),
                  value: iced::Color::WHITE,
                  selection: iced::Color::from_rgb(0.3, 0.5, 0.8),
                }
              })
          )
          .width(Length::Fill),
          widget::scrollable(extensions_res)
        ]
        .padding([5, 10])
        .spacing(10)
      )
      .padding([15, 10])
      .width(Length::Fill)
      .height(Length::Fill)
    ])
  ])
  .into();
}
