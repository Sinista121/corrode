use iced::{
  Length, Theme,
  alignment::Vertical,
  mouse::Interaction,
  widget::{self, button, pane_grid},
  window::Direction as WindowDirection,
};
use std::path::Path;

use crate::{
  EDITOR_FONT_SIZE,
  Editor,
  Panes,

  //view components
  app::view::{directory::directory, editor_pane::editor_pane, nav_bar::nav_bar},

  border,
  button_style,
  container_style,
  helper::{self, background_color, border_radius, line},
  message::Message,
};

pub fn view(editor: &Editor) -> iced::Element<'_, Message> {
  let layout = widget::column![
    nav_bar(editor),
    line("horizontal", 1.0),
    pane_grid(&editor.pane_state, |_, state, _| {
      // if span.0.len() == 1 && ["{", "}", "(", ")", "[", "]"].contains(&span.0.as_str()) {
      //   if let Some(focused) = editor.focused_bracket {
      //     let r = row_number as usize;
      //     let c = (text_line.len()) as usize;

      //     if (focused.0.0 == r && focused.0.1 == c) || (focused.1.0 == r && focused.1.1 == c) {
      //       highlighted = true;
      //       text_row = text_row.push(
      //         widget::container(get_w(span.0.clone(), span.1.clone())).style(|_| {
      //           container_style!(
      //             background = background_color(Colors::get_color(Colors::Highlight))
      //           )
      //         }),
      //       )
      //     }
      //   }
      // }

      // let mut path_row = widget::row![];
      // for item in editor
      //   .editor_state
      //   .open_file
      //   .replace(&editor.folder.path, "")
      //   .split("\\")
      // {
      //   if item.len() > 0 {
      //     path_row = path_row.push(widget::text!("> {}", item));
      //   }
      // }

      pane_grid::Content::new(match state {
        Panes::DirectoryPane => widget::container(directory(editor)),
        Panes::EditorPane => widget::container(editor_pane(editor)),
        Panes::TerminalPane => widget::container(widget::column![
          line("horizontal", 1.0),
          widget::container(widget::column![
            widget::container(
              widget::row![
                widget::text!("Terminal"),
                widget::space::horizontal(),
                widget::container(
                  button(helper::svg("close-white.svg", 20.0))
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
                    .padding(3)
                    .on_press(Message::Callable(|| { Message::ToggleTerminal() }))
                )
              ]
              .padding([0, 3])
              .align_y(Vertical::Center)
            )
            .padding(10)
            .style(|_| container_style!(background = background_color(Colors::Dark.get_color()))),
            line("horizontal", 1.0),
            widget::container(editor.local_term.view().map(Message::Terminal)).height(Length::Fill),
          ])
          .style(|_| {
            container_style!(background = background_color(Colors::Background.get_color()))
          })
        ]),
      })
    })
    .on_resize(10.0, |r| { Message::ResizePanes(r) }),
    {
      use crate::engines::wrapper::EditorMode;

      let fsize = EDITOR_FONT_SIZE - 3.0;
      let mut row = widget::row![widget::space::horizontal()];

      if let Some(e) = editor.editor_state.engine {
        let mut text = "-- NORMAL --";
        match e.get_state() {
          EditorMode::Insert => text = "-- INSERT --",
          EditorMode::Visual(_) => text = "-- VISUAL --",
          _ => {}
        }

        row = row.push(widget::text!("{}", text).size(fsize));
      }

      if editor.editor_state.open_file.len() > 0 {
        row = row.push(
          widget::row![
            widget::text!("rust-analyzer").size(fsize),
            widget::text!(
              "Line: {}, Col: {}",
              editor.editor_state.focused + 1,
              editor.editor_state.col + 1
            )
            .size(fsize)
          ]
          .spacing(15),
        );
      }

      if editor.folder.path.len() > 0 {
        widget::column![
          line("horizontal", 1.0),
          widget::container(
            row
              .height(Length::Fill)
              .align_y(Vertical::Center)
              .spacing(15)
              .padding([4, 10])
          )
          .height(Length::Shrink)
          .width(Length::Fill)
          .style(|_| container_style!(background = background_color(Colors::Dark.get_color())))
        ]
      } else {
        widget::column![]
      }
    }
  ]
  .width(Length::Fill)
  .height(Length::Fill);

  widget::container(
    widget::mouse_area({
      let cont = widget::container(widget::opaque(if editor.editor_state.dragging {
        widget::container(
          widget::mouse_area(widget::stack![
            layout,
            widget::container(widget::row![
              widget::space::horizontal().width(editor.editor_state.drag_pos.x + 10.0),
              widget::column![
                widget::space::vertical().height(editor.editor_state.drag_pos.y + 10.0),
                widget::container(
                  widget::text!("{}", {
                    let mut name = "";
                    if let Some(path) = editor.editor_state.drag_item.as_ref() {
                      let path_name = Path::new(path);
                      if let Some(n) = path_name.file_name().and_then(|s| s.to_str()) {
                        name = n;
                      }
                    }

                    name
                  })
                  .size(12)
                )
                .padding([5, 10])
                .style(|_| container_style!(
                  background = background_color(Colors::Dark.get_color()),
                  border = border!(
                    color = Colors::Secondary.get_color(),
                    width = 2.0,
                    radius = border_radius(20.0)
                  )
                ))
              ]
            ])
            .width(Length::Fill)
            .height(Length::Fill)
          ])
          .interaction(Interaction::Grab)
          .on_release(Message::TreeItemDrop())
          .on_move(|p| Message::SetDragPos(p)),
        )
      } else {
        widget::container(layout)
      }));
      if !editor.maximized {
        cont.padding(3)
      } else {
        cont
      }
    })
    .interaction(editor.window_interaction)
    .on_press(Message::ResizeWindow())
    .on_release(Message::ResizeRelease())
    .on_move(|point| {
      if editor.window_resizing {
        return Message::None();
      }

      if editor.maximized {
        return Message::SetDragPos(point);
      }

      let margin = 10.0;
      let x_start = point.x <= margin;
      let x_end = point.x >= (editor.window_size.width - margin);

      let y_start = point.y <= margin;
      let y_end = point.y >= (editor.window_size.height - margin);

      if x_start {
        if y_start {
          return Message::UpdateResize(
            Interaction::ResizingDiagonallyDown,
            Some(WindowDirection::NorthWest),
          );
        } else if y_end {
          return Message::UpdateResize(
            Interaction::ResizingDiagonallyUp,
            Some(WindowDirection::SouthWest),
          );
        }

        return Message::UpdateResize(
          Interaction::ResizingHorizontally,
          Some(WindowDirection::West),
        );
      }

      if x_end {
        if y_start {
          return Message::UpdateResize(
            Interaction::ResizingDiagonallyUp,
            Some(WindowDirection::NorthEast),
          );
        } else if y_end {
          return Message::UpdateResize(
            Interaction::ResizingDiagonallyDown,
            Some(WindowDirection::SouthEast),
          );
        }

        return Message::UpdateResize(
          Interaction::ResizingHorizontally,
          Some(WindowDirection::East),
        );
      }

      if y_start {
        return Message::UpdateResize(
          Interaction::ResizingVertically,
          Some(WindowDirection::North),
        );
      }

      if y_end {
        return Message::UpdateResize(
          Interaction::ResizingVertically,
          Some(WindowDirection::South),
        );
      }

      Message::SetDragPos(point)
    }),
  )
  .width(Length::Fill)
  .height(Length::Fill)
  .style(|_| container_style!(background = background_color(Colors::Background.get_color())))
  .into()
}
