use iced::{
  Color, Length, Theme,
  alignment::Vertical,
  widget::{self, Container, button},
};

use crate::{
  EDITOR_ROW_HEIGHT, Editor, SettingsCategory, border, button_style, container_style,
  helper::{self, background_color, border_radius, line},
  message::Message,
};

pub fn settings(editor: &Editor) -> Container<'_, Message> {
  return widget::container(widget::column![
    widget::container(
      widget::row![
        "Settings",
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
            .on_press(Message::ToggleSettings())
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
      {
        let mut col = widget::column![].width(300).height(Length::Fill);
        let items = vec![
          ("General", SettingsCategory::General),
          ("Editor", SettingsCategory::Editor),
          ("Appearance", SettingsCategory::Appearance),
        ];

        for item in items {
          col = col.push(widget::column![
            button(item.0)
              .width(Length::Fill)
              .padding([5, 10])
              .on_press(Message::SetSettingsCategory(item.1.clone()))
              .style(
                move |_: &Theme, status: widget::button::Status| match status {
                  widget::button::Status::Hovered => {
                    button_style!(
                      background = background_color(Color::from_rgba(1.0, 1.0, 1.0, 0.04))
                    )
                  }
                  _ => {
                    if item.1 == editor.settings.category {
                      button_style!(
                        background = background_color(Color::from_rgba(1.0, 1.0, 1.0, 0.04))
                      )
                    } else {
                      button_style!()
                    }
                  }
                },
              ),
            line("horizontal", 1.0),
          ]);
        }

        col
      },
      line("vertical", 1.0),
      widget::container(match editor.settings.category {
        SettingsCategory::General => widget::column![
          widget::text!("General Settings").size(20.0),
          widget::column![widget::container(
            widget::row![
              widget::text!("Confirmation on delete").size(16.0),
              button(helper::svg("checkbox-white.svg", 18.0)).padding(3) // .on_press(Message::SetSettingsCategory(item.1))
            ]
            .spacing(10)
            .align_y(Vertical::Center)
          )]
        ]
        .spacing(20),

        _ => widget::column![],
      })
      .padding([8, 20])
      .width(Length::Fill)
      .height(Length::Fill)
    ])
  ])
  .into();
}
