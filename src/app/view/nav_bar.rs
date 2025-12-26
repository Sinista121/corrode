use iced::{
  Color, Element, Length, Theme,
  alignment::{Horizontal, Vertical},
  border::Radius,
  widget::{self, button},
};
use rfd::FileDialog;

use crate::{
  Editor, border, button_style, container_style,
  helper::{self, background_color, border_radius},
  message::Message,
  padding,
};

fn nav_component<'a>(
  text: &'a str,
  svg: &'a str,
  on_press_handler: Message,
) -> Element<'a, Message> {
  return button(
    widget::row![helper::svg(svg, 20.0), widget::text!("{}", text)]
      .spacing(5)
      .align_y(Vertical::Center),
  )
  .style(|_: &Theme, status: widget::button::Status| match status {
    widget::button::Status::Hovered => {
      button_style!(
        background = background_color(Colors::Secondary.get_color()),
        border = border!(radius = border_radius(5.0))
      )
    }
    _ => button_style!(
      background = background_color(Colors::Border.get_color()),
      border = border!(radius = border_radius(5.0))
    ),
  })
  .width(Length::Shrink)
  .padding(padding!(top = 5.0, bottom = 5.0, left = 10.0, right = 10.0))
  .on_press(on_press_handler)
  .into();
}

pub fn nav_bar(editor: &Editor) -> Element<'_, Message> {
  return widget::mouse_area(
    widget::container(widget::row![
      widget::row![
        widget::container(widget::image("logo.png").width(30).height(30))
          .padding(padding!(right = 5.0)),
        nav_component(
          "Open Folder",
          "folder-white.svg",
          Message::Callable(|| {
            let folder = FileDialog::new().set_directory("/").pick_folder();

            if let Some(folder_path) = folder
              && let Some(fname) = (folder_path.file_name().and_then(|f| f.to_str()))
            {
              println!("Opened folder: {:?} - Name: {fname}", folder_path);
              Message::GetFolderDirectory(String::from(fname), folder_path)
            } else {
              Message::None()
            }
          })
        ),
        nav_component("Search", "magnify-white.svg", Message::ToggleSearch()),
        nav_component("Terminal", "terminal-white.svg", Message::ToggleTerminal()),
        nav_component("Settings", "cog-white.svg", Message::ToggleSettings()),
        nav_component(
          "Extensions",
          "puzzle-white.svg",
          Message::ToggleExtensions()
        ),
      ]
      .align_y(Vertical::Center)
      .spacing(10)
      .padding(10),
      widget::space::horizontal(),
      widget::row![
        button(
          widget::container(helper::svg("minus-white.svg", 16.0))
            .height(40)
            .width(40)
            .align_y(Vertical::Center)
            .align_x(Horizontal::Center)
        )
        .style(|_: &Theme, status: widget::button::Status| {
          match status {
            widget::button::Status::Hovered => {
              button_style!(background = background_color(Colors::Scroller.get_color()))
            }
            _ => button_style!(),
          }
        })
        .on_press(Message::MinimizeWindow()),
        button(
          widget::container(helper::svg(
            {
              if editor.maximized {
                "minimize-white.svg"
              } else {
                "maximize-white.svg"
              }
            },
            16.0
          ))
          .height(40)
          .width(40)
          .align_y(Vertical::Center)
          .align_x(Horizontal::Center)
        )
        .style(|_: &Theme, status: widget::button::Status| {
          match status {
            widget::button::Status::Hovered => {
              button_style!(background = background_color(Colors::Scroller.get_color()))
            }
            _ => button_style!(),
          }
        })
        .on_press(Message::ToggleMaximize()),
        button(
          widget::container(helper::svg("close-white.svg", 18.0))
            .height(40)
            .width(40)
            .align_y(Vertical::Center)
            .align_x(Horizontal::Center)
        )
        .style(|_: &Theme, status: widget::button::Status| {
          match status {
            widget::button::Status::Hovered => {
              if editor.maximized {
                button_style!(background = background_color(Color::from_rgb(0.8, 0.0, 0.0)))
              } else {
                button_style!(
                  background = background_color(Color::from_rgb(0.8, 0.0, 0.0)),
                  border = border!(radius = Radius::top_right(Radius::default(), 6.0))
                )
              }
            }
            _ => button_style!(),
          }
        })
        .on_press(Message::CloseWindow()),
      ]
    ])
    .width(Length::Fill)
    .height(Length::Shrink)
    .style(|_| {
      container_style!(
        background = background_color(Colors::Dark.get_color()),
        border = border!(radius = border_radius(5.0))
      )
    }),
  )
  .on_press(Message::DragStart())
  .into();
}
