use iced::{
  Color, Length, Theme,
  alignment::{Horizontal, Vertical},
  border::Radius,
  mouse::Interaction,
  widget::{self, button, pane_grid, scrollable::Direction},
  window::Direction as WindowDirection,
};
use rfd::FileDialog;
use std::path::PathBuf;
use std::{collections::HashMap, path::Path};

use crate::{
  CODE_FONT, CreationState, CustomMarkdownViewer, DiagnosticData, EDITOR_CONTEXT_MENU_WIDTH,
  EDITOR_FONT_SIZE, EDITOR_ROW_HEIGHT, Editor, LINE_HEIGHT, Panes, SettingsCategory, TreeChild,
  border, button_style,
  colors::Colors,
  components::{pick_list::pick_list, scrollable::scrollable, text_editor::text_editor},
  container_style,
  engines::wrapper::{EditorMode, EngineWrapper},
  extenders::{self},
  helper::{self, background_color, border_radius, get_language_svg, line},
  message::Message,
  padding,
};

pub fn view(editor: &Editor) -> iced::Element<'_, Message> {
  let layout = widget::column![
    widget::mouse_area(
      widget::container(widget::row![
        widget::row![
          widget::container(widget::image("logo.png").width(30).height(30))
            .padding(padding!(right = 5.0)),
          button(
            widget::row![
              helper::svg("folder-white.svg", 20.0),
              widget::text!("Open Folder")
            ]
            .spacing(5)
            .align_y(Vertical::Center)
          )
          .style(|_: &Theme, status: widget::button::Status| {
            match status {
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
            }
          })
          .width(Length::Shrink)
          .padding(padding!(top = 5.0, bottom = 5.0, left = 10.0, right = 10.0))
          .on_press(Message::Callable(|| {
            let folder = FileDialog::new().set_directory("/").pick_folder();

            if let Some(folder_path) = folder
              && let Some(fname) = (folder_path.file_name().and_then(|f| f.to_str()))
            {
              println!("Opened folder: {:?} - Name: {fname}", folder_path);
              Message::GetFolderDirectory(String::from(fname), folder_path)
            } else {
              Message::None()
            }
          })),
          button(
            widget::row![
              helper::svg("magnify-white.svg", 20.0),
              widget::text!("Search")
            ]
            .spacing(5)
            .align_y(Vertical::Center)
          )
          .style(|_: &Theme, status: widget::button::Status| {
            match status {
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
            }
          })
          .width(Length::Shrink)
          .padding(iced::Padding {
            top: 5.0,
            left: 10.0,
            right: 10.0,
            bottom: 5.0
          }),
          button(
            widget::row![
              helper::svg("terminal-white.svg", 20.0),
              widget::text!("Terminal")
            ]
            .spacing(5)
            .align_y(Vertical::Center)
          )
          .style(|_: &Theme, status: widget::button::Status| {
            match status {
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
            }
          })
          .width(Length::Shrink)
          .padding(iced::Padding {
            top: 5.0,
            left: 10.0,
            right: 10.0,
            bottom: 5.0
          })
          .on_press(Message::ToggleTerminal()),
          button(
            widget::row![
              helper::svg("cog-white.svg", 20.0),
              widget::text!("Settings")
            ]
            .spacing(5)
            .align_y(Vertical::Center)
          )
          .style(|_: &Theme, status: widget::button::Status| {
            match status {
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
            }
          })
          .width(Length::Shrink)
          .padding(iced::Padding {
            top: 5.0,
            left: 10.0,
            right: 10.0,
            bottom: 5.0
          })
          .on_press(Message::ToggleSettings()),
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
      .style(|_| container_style!(
        background = background_color(Colors::Dark.get_color()),
        border = border!(radius = border_radius(5.0))
      ))
    )
    .on_press(Message::DragStart()),
    line("horizontal", 1.0),
    pane_grid(&editor.pane_state, |_, state, _| {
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
          creation_state: CreationState,
          is_hovered: bool,
          editor: &'a Editor,
        ) -> widget::Column<'a, Message> {
          if let Some(name) = path.file_name().and_then(|f| f.to_str()) {
            let ext = name.split(".").last().unwrap().to_string();
            let child_path = path.to_str().unwrap().to_string();

            let diagnostics = editor.editor_state.diagnostics.get(&child_path);

            let mut child_col = widget::column![
              widget::mouse_area(widget::container(
                widget::button(
                  widget::row![
                    helper::svg(
                      if t == "folder" {
                        if is_open == false {
                          "folder-white.svg"
                        } else {
                          "folder_open-white.svg"
                        }
                      } else {
                        get_language_svg(ext)
                      },
                      20.0
                    ),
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
                    line("vertical", 2.0),
                    widget::container(get_dir(
                      path.to_str().unwrap().to_string(),
                      creation_state.clone(),
                      paths.to_vec(),
                      tree,
                      editor
                    ))
                  ]
                  .height(Length::Shrink),
                )
                .padding(padding!(left = 10.0, top = 3.0)),
              );
            }

            current_column.push(child_col)
          } else {
            current_column
          }
        }

        fn get_dir<'a>(
          current_path: String,
          creation_state: CreationState,
          paths: Vec<String>,
          tree: &'a HashMap<String, TreeChild>,
          editor: &'a Editor,
        ) -> widget::Column<'a, Message> {
          let mut dirs: Vec<&TreeChild> = vec![];
          let mut files: Vec<&TreeChild> = vec![];
          let mut column = widget::column![];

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
                    creation_state.clone(),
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
                  creation_state.clone(),
                  *is_hovered,
                  editor,
                );
              }
            }
          }

          column.spacing(3)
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
          editor.editor_state.creation_state.clone(),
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
              widget::container(tree_column.spacing(3)).padding(padding!(bottom = 20.0))
            )
            .direction(Direction::Vertical(
              widget::scrollable::Scrollbar::default()
                .width(iced::Pixels(15.0))
                .scroller_width(iced::Pixels(15.0)),
            ))
            .style(|_, _| widget::scrollable::Style {
              container: container_style!(),
              gap: None,
              horizontal_rail: widget::scrollable::Rail {
                background: Some(iced::Background::Color(Colors::Default.get_color())),
                border: border!(),
                scroller: widget::scrollable::Scroller {
                  border: border!(),
                  color: Colors::Scroller.get_color(),
                },
              },
              vertical_rail: widget::scrollable::Rail {
                background: Some(iced::Background::Color(Colors::Default.get_color())),
                border: border!(),
                scroller: widget::scrollable::Scroller {
                  border: border!(),
                  color: {
                    if editor.directory_hovered {
                      Colors::Scroller.get_color()
                    } else {
                      Colors::Default.get_color()
                    }
                  },
                },
              },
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

      let max_len = (editor
        .content
        .lines()
        .map(|line| line.text.len())
        .max()
        .unwrap_or(0)) as f32
        * (EDITOR_FONT_SIZE - 6.5);

      pane_grid::Content::new(match state {
        Panes::DirectoryPane => widget::container(widget::row![
          if tree_length > 0 {
            tree_container
          } else {
            tree_container
              .align_x(Horizontal::Center)
              .align_y(Vertical::Center)
          },
          line("vertical", 1.0)
        ]),
        Panes::EditorPane => {
          widget::container(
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
                  .style(|_| container_style!(
                    background = background_color(Colors::Primary.get_color())
                  ))
                ])
                .width(Length::Fill)
                .height(EDITOR_ROW_HEIGHT)
                .style(|_| container_style!(
                  background = background_color(Colors::Background.get_color())
                )),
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
                          background: Some(iced::Background::Color(Colors::get_color(
                            Colors::Default
                          ))),
                          border: border!(),
                          scroller: extenders::Scrollable::Scroller {
                            border: border!(),
                            color: Colors::Default.get_color(),
                          },
                        },
                        vertical_rail: extenders::Scrollable::Rail {
                          background: Some(iced::Background::Color(Colors::get_color(
                            Colors::Default
                          ))),
                          border: border!(),
                          scroller: extenders::Scrollable::Scroller {
                            border: border!(),
                            color: Colors::Default.get_color(),
                          },
                        },
                      })
                    ),
                    widget::container(widget::stack![
                      scrollable(
                        editor.editor_state.scrollable_offset,
                        widget::column![
                          widget::container(widget::stack![
                            {
                              let min_len = editor.editor_state.bounds.width;
                              let maxy_len = editor.editor_state.editor_bounds.width;

                              let mut is_modal = false;
                              let mut is_normal_mode = false;
                              if let Some(e) = editor.editor_state.engine {
                                is_modal = true;
                                if let EngineWrapper::Vim(v) = e {
                                  if v.mode != EditorMode::Insert {
                                    is_normal_mode = true;
                                  }
                                }
                              }

                              text_editor(&editor.content, &editor.editor_state.engine, is_modal)
                                .line_height(LINE_HEIGHT)
                                .font(CODE_FONT)
                                .size(EDITOR_FONT_SIZE)
                                .wrapping(iced::advanced::text::Wrapping::None)
                                .set_bound(maxy_len != 0.0)
                                .width(if min_len > max_len { min_len } else { max_len })
                                .min_height(editor.editor_state.bounds.height)
                                .padding(padding!(bottom = 0.1))
                                .style(move |_, status: extenders::TextEditor::Status| match status
                                {
                                  _ => extenders::TextEditor::Style {
                                    background: iced::Background::Color(Colors::get_color(
                                      Colors::Default,
                                    )),
                                    border: border!(),
                                    placeholder: Color::from_rgba(1.0, 1.0, 1.0, 0.8),
                                    value: Colors::White.get_color(),
                                    selection: Color::from_rgba(1.0, 1.0, 1.0, 0.1),
                                    cursor: if is_normal_mode {
                                      Color::from_rgba(0.95, 0.95, 0.95, 0.85)
                                    } else {
                                      Color::from_rgba(0.8, 0.8, 0.8, 1.0)
                                    },
                                    cursor_width: if is_normal_mode { 10.0 } else { 2.0 },
                                  },
                                })
                                .highlight_with::<extenders::Highlighter::CustomHighlighter>(
                                  extenders::Highlighter::CustomSettings {
                                    token: editor.editor_state.open_file_extension.clone(),
                                    file: editor.editor_state.open_file.clone(),
                                    col: editor.editor_state.col as usize,
                                    line: editor.editor_state.focused as usize,
                                    is_modal: is_modal,
                                  },
                                  |h, _| iced_core::text::highlighter::Format {
                                    font: Some(CODE_FONT),
                                    color: Some(h.color()),
                                  },
                                )
                                .on_action(move |action| {
                                  let cloned_action = action.clone();
                                  Message::EditContent(cloned_action)
                                })
                            },
                            widget::canvas(&editor.editor_state.canvas)
                              .width(Length::Fill)
                              .height(Length::Fill),
                          ])
                          .padding(
                            if editor.editor_state.bounds.height
                              < editor.editor_state.editor_bounds.height
                            {
                              padding!(bottom = 35.0)
                            } else {
                              padding!()
                            }
                          )
                          .id("text-container")
                          .width(Length::Shrink)
                          .height(Length::Shrink),
                        ]
                      )
                      .id("content-scroller")
                      .width(editor.editor_state.bounds.width)
                      .height(Length::Fill)
                      .direction(extenders::Scrollable::Direction::Both {
                        vertical: extenders::Scrollable::Scrollbar::default()
                          .width(iced::Pixels(20.0))
                          .scroller_width(iced::Pixels(20.0)),
                        horizontal: extenders::Scrollable::Scrollbar::default()
                          .width(iced::Pixels(20.0))
                          .scroller_width(iced::Pixels(20.0)),
                      })
                      .on_scroll(|f| { Message::ScrollNumbers(f.absolute_offset()) })
                      .style(|_, _| {
                        extenders::Scrollable::Style {
                          container: container_style!(
                            background = background_color(Colors::Primary.get_color())
                          ),
                          gap: background_color(Colors::Default.get_color()),
                          horizontal_rail: extenders::Scrollable::Rail {
                            background: Some(iced::Background::Color(Colors::get_color(
                              Colors::Default,
                            ))),
                            border: border!(),
                            scroller: extenders::Scrollable::Scroller {
                              border: border!(),
                              color: Colors::Scroller.get_color(),
                            },
                          },
                          vertical_rail: extenders::Scrollable::Rail {
                            background: Some(iced::Background::Color(Colors::get_color(
                              Colors::Default,
                            ))),
                            border: border!(),
                            scroller: extenders::Scrollable::Scroller {
                              border: border!(),
                              color: Colors::Scroller.get_color(),
                            },
                          },
                        }
                      }),
                      {
                        let completion_pos = editor.editor_state.completion_point;

                        if let Some(completion_data) = &editor.editor_state.completion_data
                          && completion_data.len() > 0
                        {
                          let completion_vec = completion_data.clone();
                          widget::container(widget::row![
                            widget::space::horizontal().width(completion_pos.x),
                            widget::column![
                              widget::space::vertical().height(completion_pos.y),
                              widget::container(
                                pick_list(
                                  completion_vec,
                                  editor.editor_state.completion_selection.clone(),
                                  |f| Message::None()
                                )
                                .padding(5)
                                .style(|_, _| {
                                  extenders::PickList::Style {
                                    text_color: Color::WHITE,
                                    background: background_color(Colors::Dark.get_color()).unwrap(),
                                    border: border!(
                                      radius = border_radius(2.0),
                                      color = Colors::Border.get_color(),
                                      width = 2.0
                                    ),
                                    handle_color: Colors::Dark.get_color(),
                                    placeholder_color: Colors::Gray.get_color(),
                                  }
                                })
                                .menu_style(|_| extenders::Menu::Style {
                                  text_color: Color::WHITE,
                                  background: background_color(Colors::Dark.get_color()).unwrap(),
                                  border: border!(
                                    radius = border_radius(2.0),
                                    color = Colors::Border.get_color(),
                                    width = 2.0
                                  ),
                                  selected_background: background_color(Colors::Dark.get_color())
                                    .unwrap(),
                                  selected_text_color: Colors::Gray.get_color(),
                                })
                                .handle(extenders::PickList::Handle::None)
                              )
                              .style(|_| container_style!(
                                border = border!(radius = border_radius(2.0))
                              ))
                              .padding(5)
                              .width(400.0)
                              .height(300)
                            ]
                          ])
                        } else {
                          widget::container(widget::column![]).width(0).height(0)
                        }
                      },
                      {
                        let hover_pos = editor.editor_state.hover_markdown_point;
                        let size_x = 700;
                        let size_y = 300;

                        if let Some(hover_data) = &editor.editor_state.hover_data
                          && editor.editor_state.hover_markdown_hovered
                        {
                          widget::container(widget::row![
                            widget::space::horizontal().width(hover_pos.x),
                            widget::column![
                              widget::space::vertical().height(hover_pos.y),
                              widget::mouse_area(
                                widget::container(
                                  widget::scrollable(
                                    widget::container(
                                      widget::markdown::view_with(
                                        &hover_data.markdown_data,
                                        widget::markdown::Settings::with_text_size(
                                          iced::Pixels(EDITOR_FONT_SIZE),
                                          widget::markdown::Style {
                                            inline_code_highlight:
                                              iced::advanced::text::Highlight {
                                                background: background_color(
                                                  Colors::Surface.get_color()
                                                )
                                                .unwrap(),
                                                border: border!()
                                              },
                                            inline_code_padding: iced::Padding::new(3.0),
                                            inline_code_color: Colors::White.get_color(),
                                            link_color: Colors::Blue.get_color(),
                                          }
                                        ),
                                        &CustomMarkdownViewer {
                                          highlighter: &editor.editor_state.markdown_highlighter
                                        }
                                      )
                                      .map(|msg| msg)
                                    )
                                    .id("hover-markdown-container")
                                    .padding(padding!(bottom = 5.0, top = 2.0))
                                  )
                                  .direction(Direction::Both {
                                    vertical: widget::scrollable::Scrollbar::default()
                                      .width(iced::Pixels(10.0))
                                      .scroller_width(iced::Pixels(10.0)),
                                    horizontal: widget::scrollable::Scrollbar::default()
                                      .width(iced::Pixels(10.0))
                                      .scroller_width(iced::Pixels(10.0)),
                                  })
                                  .style(|_, _| {
                                    widget::scrollable::Style {
                                      container: container_style!(),
                                      gap: None,
                                      horizontal_rail: widget::scrollable::Rail {
                                        background: Some(iced::Background::Color(
                                          Colors::Default.get_color(),
                                        )),
                                        border: border!(),
                                        scroller: widget::scrollable::Scroller {
                                          border: border!(),
                                          color: Colors::Scroller.get_color(),
                                        },
                                      },
                                      vertical_rail: widget::scrollable::Rail {
                                        background: Some(iced::Background::Color(
                                          Colors::Default.get_color(),
                                        )),
                                        border: border!(),
                                        scroller: widget::scrollable::Scroller {
                                          border: border!(),
                                          color: Colors::Scroller.get_color(),
                                        },
                                      },
                                    }
                                  })
                                  .width(Length::Shrink)
                                  .height(Length::Shrink)
                                )
                                .id("hover-container")
                                .max_width(size_x)
                                .max_height(size_y)
                                .padding(10)
                                .style(|_| {
                                  container_style!(
                                    background = background_color(Colors::Surface.get_color()),
                                    shadow = iced::Shadow {
                                      color: Color::from_rgba(0.0, 0.0, 0.0, 0.5),
                                      offset: iced::Vector::new(0.0, 3.0),
                                      blur_radius: 10.0,
                                    },
                                    border = border!(
                                      color = Colors::Secondary.get_color(),
                                      width = 2.0,
                                      radius = border_radius(10.0)
                                    )
                                  )
                                })
                              )
                              .on_enter(Message::HoverTooltipEnter(true))
                              .on_exit(Message::HoverTooltipEnter(false))
                              .interaction(Interaction::Idle)
                            ]
                          ])
                          .style(|_| {
                            container_style!(
                              background = background_color(Colors::Default.get_color())
                            )
                          })
                        } else {
                          widget::container(widget::column![]).width(0).height(0)
                        }
                      },
                      {
                        if let Some(context_pos) = editor.editor_state.context_menu {
                          widget::container(widget::row![
                            widget::space::horizontal().width(context_pos.x),
                            widget::column![
                              widget::space::vertical().height(context_pos.y),
                              widget::container(
                                widget::column![
                                  button(
                                    widget::row![
                                      helper::svg("format-white.svg", 20.0),
                                      widget::text!("Format Document")
                                    ]
                                    .spacing(5)
                                    .align_y(Vertical::Center)
                                  )
                                  .style(|_: &Theme, status: widget::button::Status| {
                                    match status {
                                      widget::button::Status::Hovered => {
                                        button_style!(
                                          border = border!(radius = border_radius(5.0)),
                                          background =
                                            background_color(Colors::Highlight.get_color())
                                        )
                                      }
                                      _ => button_style!(),
                                    }
                                  })
                                  .width(Length::Fill)
                                  .padding(padding!(
                                    top = 5.0,
                                    bottom = 5.0,
                                    left = 10.0,
                                    right = 10.0
                                  ))
                                  .on_press(Message::Callable(|| { Message::FormatDocument() })),
                                  button(
                                    widget::row![
                                      helper::svg("copy-white.svg", 20.0),
                                      widget::text!("Copy")
                                    ]
                                    .spacing(5)
                                    .align_y(Vertical::Center)
                                  )
                                  .style(|_: &Theme, status: widget::button::Status| {
                                    match status {
                                      widget::button::Status::Hovered => {
                                        button_style!(
                                          border = border!(radius = border_radius(5.0)),
                                          background =
                                            background_color(Colors::Highlight.get_color())
                                        )
                                      }
                                      _ => button_style!(),
                                    }
                                  })
                                  .width(Length::Fill)
                                  .padding(padding!(
                                    top = 5.0,
                                    bottom = 5.0,
                                    left = 10.0,
                                    right = 10.0
                                  ))
                                  .on_press(Message::Callable(|| {
                                    let folder = FileDialog::new().set_directory("/").pick_folder();

                                    if let Some(folder_path) = folder
                                      && let Some(fname) =
                                        (folder_path.file_name().and_then(|f| f.to_str()))
                                    {
                                      println!("Opened folder: {:?} - Name: {fname}", folder_path);
                                      Message::GetFolderDirectory(String::from(fname), folder_path)
                                    } else {
                                      Message::None()
                                    }
                                  })),
                                  button(
                                    widget::row![
                                      helper::svg("paste-white.svg", 20.0),
                                      widget::text!("Paste")
                                    ]
                                    .spacing(5)
                                    .align_y(Vertical::Center)
                                  )
                                  .style(|_: &Theme, status: widget::button::Status| {
                                    match status {
                                      widget::button::Status::Hovered => {
                                        button_style!(
                                          border = border!(radius = border_radius(5.0)),
                                          background =
                                            background_color(Colors::Highlight.get_color())
                                        )
                                      }
                                      _ => button_style!(),
                                    }
                                  })
                                  .width(Length::Fill)
                                  .padding(padding!(
                                    top = 5.0,
                                    bottom = 5.0,
                                    left = 10.0,
                                    right = 10.0
                                  ))
                                  .on_press(Message::Callable(|| {
                                    let folder = FileDialog::new().set_directory("/").pick_folder();

                                    if let Some(folder_path) = folder
                                      && let Some(fname) =
                                        (folder_path.file_name().and_then(|f| f.to_str()))
                                    {
                                      println!("Opened folder: {:?} - Name: {fname}", folder_path);
                                      Message::GetFolderDirectory(String::from(fname), folder_path)
                                    } else {
                                      Message::None()
                                    }
                                  })),
                                  button(
                                    widget::row![
                                      helper::svg("cut-white.svg", 20.0),
                                      widget::text!("Cut")
                                    ]
                                    .spacing(5)
                                    .align_y(Vertical::Center)
                                  )
                                  .style(|_: &Theme, status: widget::button::Status| {
                                    match status {
                                      widget::button::Status::Hovered => {
                                        button_style!(
                                          border = border!(radius = border_radius(5.0)),
                                          background =
                                            background_color(Colors::Highlight.get_color())
                                        )
                                      }
                                      _ => button_style!(),
                                    }
                                  })
                                  .width(Length::Fill)
                                  .padding(padding!(
                                    top = 5.0,
                                    bottom = 5.0,
                                    left = 10.0,
                                    right = 10.0
                                  ))
                                  .on_press(Message::Callable(|| {
                                    let folder = FileDialog::new().set_directory("/").pick_folder();

                                    if let Some(folder_path) = folder
                                      && let Some(fname) =
                                        (folder_path.file_name().and_then(|f| f.to_str()))
                                    {
                                      println!("Opened folder: {:?} - Name: {fname}", folder_path);
                                      Message::GetFolderDirectory(String::from(fname), folder_path)
                                    } else {
                                      Message::None()
                                    }
                                  }))
                                ]
                                .spacing(3)
                              )
                              .width(EDITOR_CONTEXT_MENU_WIDTH)
                              .padding(5)
                              .style(|_| {
                                container_style!(
                                  background = background_color(Colors::Surface.get_color()),
                                  shadow = iced::Shadow {
                                    color: Color::from_rgba(0.0, 0.0, 0.0, 0.5),
                                    offset: iced::Vector::new(0.0, 3.0),
                                    blur_radius: 10.0,
                                  },
                                  border = border!(
                                    color = Colors::Secondary.get_color(),
                                    width = 2.0,
                                    radius = border_radius(10.0)
                                  )
                                )
                              })
                            ]
                          ])
                          .style(|_| {
                            container_style!(
                              background = background_color(Colors::Default.get_color())
                            )
                          })
                        } else {
                          widget::container(widget::column![]).width(0).height(0)
                        }
                      }
                    ])
                    .id("editor-container")
                    .width(Length::Fill)
                    .height(Length::Fill)
                  ]
                  .spacing(20)
                  .padding(padding!(
                    left = 20.0,
                    top = 5.0,
                    bottom = 5.0,
                    right = 5.0
                  ))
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
                widget::container(widget::column![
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
                  .style(|_| {
                    container_style!(background = background_color(Colors::Surface.get_color()))
                  }),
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
                                    background =
                                      background_color(Color::from_rgba(1.0, 1.0, 1.0, 0.04))
                                  )
                                }
                                _ => {
                                  if item.1 == editor.settings.category {
                                    button_style!(
                                      background =
                                        background_color(Color::from_rgba(1.0, 1.0, 1.0, 0.04))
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
        }
        .height(Length::Fill)
        .width(Length::Fill)
        .style(|_| container_style!(background = background_color(Colors::Primary.get_color()))),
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
