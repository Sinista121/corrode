use std::{collections::HashMap, path::PathBuf};

use iced::{
  Background, Color, Element, Length, Theme, alignment::{Horizontal, Vertical}, mouse::Interaction, widget::{self, button, scrollable::Direction}
};

use crate::{
  EDITOR_ROW_HEIGHT, EMOJI_FONT, Editor, TreeChild, border, button_style,
  colors::Colors,
  container_style,
  helper::{self, background_color, border_radius, get_language_emoji, get_language_svg, line},
  message::Message,
  padding,
};

pub fn directory(editor: &Editor) -> Element<'_, Message> {
  let mut tree_column = widget::column![];
  let tree_length = editor.folder.tree.len();

  if tree_length > 0 {
    fn tree_child<'a>(
      t: &str,
      tree: &'a HashMap<String, TreeChild>,
      path: &'a PathBuf,
      current_column: widget::Column<'a, Message>,
      is_open: bool,
      press_task: Message,
      paths: Vec<String>,
      is_hovered: bool,
      editor: &'a Editor,
    ) -> widget::Column<'a, Message> {
      if let Some(name) = path.file_name().and_then(|f| f.to_str()) {
        let ext = name.split(".").last().unwrap().to_string();
        let child_path = path.to_str().unwrap().to_string();

        let diagnostics = editor.editor_state.diagnostics.get(&child_path);
        // let creation_state = editor.editor_state.creation_state.clone();

        let emoji = get_language_emoji(ext);

        let mut child_col = widget::column![
          widget::mouse_area(widget::container(
            widget::button(
              widget::row![
                if t == "folder" {
                  widget::container(helper::svg(
                    if is_open == false {
                      "folder-white.svg"
                    } else {
                      "folder_open-white.svg"
                    },
                    20.0,
                  ))
                } else if emoji == "NONE" {
                  widget::container(helper::svg("file-white.svg", 20.0))
                } else {
                  widget::container(widget::text!("{}", emoji).font(EMOJI_FONT).size(20))
                },
                // helper::svg(
                //   if t == "folder" {
                //     if is_open == false {
                //       "folder-white.svg"
                //     } else {
                //       "folder_open-white.svg"
                //     }
                //   } else {
                //     get_language_svg(ext)
                //   },
                //   20.0
                // ),
                if let Some(diag) = diagnostics
                  && let Some(diag_count) = diagnostics.as_ref().and_then(|diag| Some(
                    diag
                      .iter()
                      .filter(|d| d.severity < 3)
                      .collect::<Vec<_>>()
                      .len()
                  ))
                  && diag_count > 0
                {
                  widget::row![
                    widget::text!("{}", name).style(|_| {
                      widget::text::Style {
                        color: Some(
                          if diag.iter().any(|d| d.severity == 2) {
                            Colors::Orange
                          } else {
                            Colors::Red
                          }
                          .get_color(),
                        ),
                      }
                    }),
                    widget::space::horizontal(),
                    widget::row![
                      widget::text!("{}", diag_count).size(16.0).style(|_| {
                        widget::text::Style {
                          color: Some(
                            if diag.iter().any(|d| d.severity == 2) {
                              Colors::Orange
                            } else {
                              Colors::Red
                            }
                            .get_color(),
                          ),
                        }
                      }),
                      helper::svg(
                        if diag.iter().any(|d| d.severity == 2) {
                          "alert-orange.svg"
                        } else {
                          "alert-red.svg"
                        },
                        18.0
                      ),
                    ]
                    .spacing(4)
                    .align_y(Vertical::Center)
                  ]
                } else {
                  widget::row![widget::text!("{}", name)]
                }
              ]
              .spacing(10)
              .align_y(Vertical::Center)
            )
            .padding(padding!(top = 5.0, bottom = 5.0, left = 10.0, right = 20.0))
            .width(Length::Fill)
            .style(move |_: &Theme, status| match status {
              widget::button::Status::Hovered => {
                button_style!(background = background_color(Colors::Scroller.get_color()))
              }
              _ => {
                if is_open == true || is_hovered {
                  button_style!(background = background_color(Colors::Scroller.get_color()))
                } else {
                  button_style!()
                }
              }
            })
          ))
          .on_enter(Message::TreeItemHover(child_path.clone(), true))
          .on_exit(Message::TreeItemHover(child_path.clone(), false))
          .interaction(if editor.editor_state.dragging {
            Interaction::Grab
          } else {
            Interaction::Pointer
          })
          .on_press(Message::TreeItemPress(child_path))
          .on_move(|_| Message::TreeItemDrag())
          .on_release(Message::TreeItemRelease(Box::new(press_task)))
        ];

        if t == "folder" && is_open == true {
          child_col = child_col.push(
            widget::container(
              widget::row![
                line("vertical", 1.5),
                widget::container(get_dir(
                  path.to_str().unwrap().to_string(),
                  paths.to_vec(),
                  tree,
                  editor
                ))
              ]
              .height(Length::Shrink),
            )
            .padding(padding!(left = 10.0, top = 2.0)),
          );
        }

        current_column.push(child_col)
      } else {
        current_column
      }
    }

    fn get_dir<'a>(
      current_path: String,
      paths: Vec<String>,
      tree: &'a HashMap<String, TreeChild>,
      editor: &'a Editor,
    ) -> widget::Column<'a, Message> {
      let mut dirs: Vec<&TreeChild> = vec![];
      let mut files: Vec<&TreeChild> = vec![];
      let mut column = widget::column![];

      let creation_state = editor.editor_state.creation_state.clone();

      for path in paths {
        if let Some(data) = tree.get(&path) {
          match data {
            TreeChild::Dir { .. } => {
              dirs.push(data);
            }
            TreeChild::File { .. } => {
              files.push(data);
            }
            _ => {}
          }
        }
      }

      fn get_name(tree_child: &TreeChild) -> &str {
        match tree_child {
          TreeChild::File { path, .. } | TreeChild::Dir { path, .. } => {
            path.file_stem().and_then(|s| s.to_str()).unwrap_or("")
          }
          _ => unreachable!(),
        }
      }

      files.sort_by(|a, b| get_name(a).cmp(get_name(b)));
      dirs.sort_by(|a, b| get_name(a).cmp(get_name(b)));

      let mut temp_type = String::new();
      let mut temp_content = String::new();

      let sorted = {
        if current_path == creation_state.clone().folder
          && let Some(data) = creation_state.clone().data
        {
          temp_type = data.format;
          temp_content = data.content;

          if temp_type == "folder" {
            [vec![&TreeChild::New], dirs, files].concat()
          } else {
            [dirs, vec![&TreeChild::New], files].concat()
          }
        } else {
          [dirs, files].concat()
        }
      };

      for item in sorted {
        match item {
          TreeChild::New => {
            column = column.push(
              widget::container(
                widget::row![
                  helper::svg(
                    if temp_type == "folder" {
                      "folder-white.svg"
                    } else {
                      "file-white.svg"
                    },
                    20.0
                  ),
                  widget::text_input("", &temp_content)
                    .id("creation-input")
                    .on_submit(Message::Create(temp_type.clone()))
                    .on_input(Message::CreationContent)
                    .style(|_, _| widget::text_input::Style {
                      background: background_color(Colors::Default.get_color()).unwrap(),
                      border: border!(color = Colors::Border.get_color(), width = 2.0),
                      placeholder: Color::from_rgba(1.0, 1.0, 1.0, 0.8),
                      icon: Color::from_rgba(0.3, 0.67, 0.3, 0.2),
                      value: Colors::get_color(Colors::White),
                      selection: Color::from_rgba(1.0, 1.0, 1.0, 0.3),
                    })
                ]
                .spacing(10)
                .align_y(Vertical::Center),
              )
              .padding(padding!(left = 10.0, right = 10.0)),
            );
          }

          TreeChild::Dir {
            path,
            is_open,
            is_hovered,
            children,
          } => {
            if let Some(fname) = path.to_str() {
              column = tree_child(
                "folder",
                tree,
                path,
                column,
                *is_open,
                Message::OpenFolder(fname.to_string()),
                children.to_vec(),
                *is_hovered,
                editor,
              );
            }
          }

          TreeChild::File {
            path,
            content,
            is_open,
            is_hovered,
            ..
          } => {
            let mut file_name = "";
            if let Some(fname) = path.to_str() {
              file_name = fname;
            }

            column = tree_child(
              "file",
              tree,
              path,
              column,
              *is_open,
              Message::OpenFile(file_name.to_string(), content.to_string()),
              vec![],
              *is_hovered,
              editor,
            );
          }
        }
      }

      column.spacing(2)
    }

    let mut tree_paths = vec![];

    for item in editor.folder.tree.iter() {
      match item.1 {
        TreeChild::Dir { path, .. } | TreeChild::File { path, .. } => {
          if let Some(path_str) = path.to_str()
            && let Some(parent_path) = path.parent().and_then(|f| f.to_str())
          {
            if parent_path == editor.folder.path.as_str() {
              tree_paths.push(path_str.to_string())
            }
          }
        }
        _ => {}
      }
    }

    tree_column = get_dir(
      editor.folder.path.clone(),
      tree_paths,
      &editor.folder.tree,
      editor,
    );
  } else {
    tree_column = tree_column.push(
      widget::container(widget::text("No Folder Open"))
        .padding(15)
        .style(|_| {
          container_style!(
            border = border!(
              color = Colors::Secondary.get_color(),
              width = 2.0,
              radius = border_radius(5.0)
            )
          )
        }),
    );
  }

  let tree_container = widget::container(widget::column![
    {
      if editor.folder.name.len() > 0 {
        widget::column![
          widget::container(
            widget::row![
              widget::container(widget::text!("{}", editor.folder.name.to_uppercase()))
                .padding([5, 0]),
              widget::space::horizontal(),
              widget::row![
                button(helper::svg("file_add-white.svg", 18.0))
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
                  .on_press(Message::Callable(|| {
                    Message::Creation(String::from("file"))
                  })),
                button(helper::svg("folder_add-white.svg", 18.0))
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
                  .on_press(Message::Callable(|| {
                    Message::Creation(String::from("folder"))
                  }))
              ]
              .align_y(Vertical::Center)
              .height(Length::Fill)
              .spacing(5)
            ]
            .align_y(Vertical::Center)
          )
          .padding([0, 10])
          .width(Length::Fill)
          .height(EDITOR_ROW_HEIGHT)
          .style(|_| {
            container_style!(background = background_color(Colors::Surface.get_color()))
          }),
          line("horizontal", 1.0)
        ]
      } else {
        widget::column![]
      }
    },
    widget::mouse_area(
      widget::container(
        widget::scrollable(
          widget::container(tree_column.spacing(2)).padding(padding!(bottom = 20.0))
        )
        .direction(Direction::Vertical(
          widget::scrollable::Scrollbar::default()
            .width(iced::Pixels(15.0))
            .scroller_width(iced::Pixels(15.0)),
        ))
        .style(|theme, status| widget::scrollable::Style {
          horizontal_rail: widget::scrollable::Rail {
            background: Some(iced::Background::Color(Colors::Default.get_color())),
            border: border!(),
            scroller: widget::scrollable::Scroller {
              border: border!(),
              background: Background::Color(Colors::Scroller.get_color())
            },
          },
          vertical_rail: widget::scrollable::Rail {
            background: Some(iced::Background::Color(Colors::Default.get_color())),
            border: border!(),
            scroller: widget::scrollable::Scroller {
              border: border!(),
              background: {
                if editor.directory_hovered {
                  Background::Color(Colors::Scroller.get_color())
                } else {
                  Background::Color(Colors::Default.get_color())
                }
              },
            },
          },
          ..widget::scrollable::default(theme, status)
        })
      )
      .width(Length::Fill)
      .height(Length::Fill)
      .align_x(Horizontal::Center)
      .align_y(if tree_length > 0 {
        Vertical::Top
      } else {
        Vertical::Center
      })
    )
    .on_enter(Message::SetDirectoryHovered(true))
    .on_exit(Message::SetDirectoryHovered(false))
    .on_press(Message::DirectoryClick()),
  ])
  .width(Length::Fill)
  .height(Length::Fill)
  .style(|_| container_style!(background = background_color(Colors::Dark.get_color())));

  return widget::container(widget::row![
    if tree_length > 0 {
      tree_container
    } else {
      tree_container
        .align_x(Horizontal::Center)
        .align_y(Vertical::Center)
    },
    line("vertical", 1.0)
  ])
  .into();
}
