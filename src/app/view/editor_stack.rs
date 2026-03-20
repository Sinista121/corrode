use iced::{
  Background, Color, Element, Length, Theme,
  alignment::Vertical,
  mouse::Interaction,
  widget::{self, button, scrollable::Direction},
};
use rfd::FileDialog;

use crate::{
  CODE_FONT, CustomMarkdownViewer, EDITOR_CONTEXT_MENU_WIDTH, EDITOR_FONT_SIZE, Editor, IBM_FONT,
  LINE_HEIGHT, border, button_style,
  colors::Colors,
  components::{pick_list::pick_list, scrollable::scrollable, text_editor::text_editor},
  container_style,
  engines::wrapper::{EditorMode, EngineWrapper},
  extenders,
  helper::{self, background_color, border_radius},
  message::Message,
  padding,
};

pub fn editor_stack(editor: &Editor) -> Element<'_, Message> {
  let max_len = (editor
    .content
    .lines()
    .map(|line| line.text.len())
    .max()
    .unwrap_or(0)) as f32
    * (EDITOR_FONT_SIZE - 6.5);

  return widget::container(widget::stack![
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

            text_editor(
              &editor.content,
              &editor.editor_state.engine,
              is_modal,
              editor.editor_state.focused != -1,
            )
            .line_height(LINE_HEIGHT)
            .font(CODE_FONT)
            .size(EDITOR_FONT_SIZE)
            .wrapping(iced::advanced::text::Wrapping::None)
            .set_bound(maxy_len != 0.0)
            .width(if min_len > max_len { min_len } else { max_len })
            .min_height(editor.editor_state.bounds.height)
            .padding(padding!(bottom = 0.1))
            .style(
              move |_, status: extenders::TextEditor::Status| match status {
                _ => extenders::TextEditor::Style {
                  background: iced::Background::Color(Colors::get_color(Colors::Default)),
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
              },
            )
            .highlight_with::<extenders::Highlighter::CustomHighlighter>(
              extenders::Highlighter::CustomSettings {
                token: editor.editor_state.open_file_extension.clone(),
                file_path: editor.editor_state.open_file.clone(),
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
          if editor.editor_state.bounds.height < editor.editor_state.editor_bounds.height {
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
        container: container_style!(background = background_color(Colors::Primary.get_color())),
        gap: background_color(Colors::Default.get_color()),
        horizontal_rail: extenders::Scrollable::Rail {
          background: Some(iced::Background::Color(Colors::get_color(Colors::Default))),
          border: border!(),
          scroller: extenders::Scrollable::Scroller {
            border: border!(),
            color: Colors::Scroller.get_color(),
          },
        },
        vertical_rail: extenders::Scrollable::Rail {
          background: Some(iced::Background::Color(Colors::get_color(Colors::Default))),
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
                |_| Message::None()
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
                selected_background: background_color(Colors::Dark.get_color()).unwrap(),
                selected_text_color: Colors::Gray.get_color(),
              })
              .handle(extenders::PickList::Handle::None)
            )
            .style(|_| container_style!(border = border!(radius = border_radius(2.0))))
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
                          inline_code_highlight: iced::advanced::text::Highlight {
                            background: background_color(Colors::Surface.get_color()).unwrap(),
                            border: border!()
                          },
                          inline_code_padding: iced::Padding::new(3.0),
                          inline_code_color: Colors::White.get_color(),
                          link_color: Colors::Blue.get_color(),
                          font: IBM_FONT,
                          inline_code_font: CODE_FONT,
                          code_block_font: CODE_FONT,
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
                      background: Background::Color(Colors::Scroller.get_color()),
                    },
                  },
                  ..widget::scrollable::default(theme, status)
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
        .style(|_| container_style!(background = background_color(Colors::Default.get_color())))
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
                        background = background_color(Colors::Highlight.get_color())
                      )
                    }
                    _ => button_style!(),
                  }
                })
                .width(Length::Fill)
                .padding(padding!(top = 5.0, bottom = 5.0, left = 10.0, right = 10.0))
                .on_press(Message::Callable(|| { Message::FormatDocument() })),
                button(
                  widget::row![helper::svg("copy-white.svg", 20.0), widget::text!("Copy")]
                    .spacing(5)
                    .align_y(Vertical::Center)
                )
                .style(|_: &Theme, status: widget::button::Status| {
                  match status {
                    widget::button::Status::Hovered => {
                      button_style!(
                        border = border!(radius = border_radius(5.0)),
                        background = background_color(Colors::Highlight.get_color())
                      )
                    }
                    _ => button_style!(),
                  }
                })
                .width(Length::Fill)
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
                  widget::row![helper::svg("paste-white.svg", 20.0), widget::text!("Paste")]
                    .spacing(5)
                    .align_y(Vertical::Center)
                )
                .style(|_: &Theme, status: widget::button::Status| {
                  match status {
                    widget::button::Status::Hovered => {
                      button_style!(
                        border = border!(radius = border_radius(5.0)),
                        background = background_color(Colors::Highlight.get_color())
                      )
                    }
                    _ => button_style!(),
                  }
                })
                .width(Length::Fill)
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
                  widget::row![helper::svg("cut-white.svg", 20.0), widget::text!("Cut")]
                    .spacing(5)
                    .align_y(Vertical::Center)
                )
                .style(|_: &Theme, status: widget::button::Status| {
                  match status {
                    widget::button::Status::Hovered => {
                      button_style!(
                        border = border!(radius = border_radius(5.0)),
                        background = background_color(Colors::Highlight.get_color())
                      )
                    }
                    _ => button_style!(),
                  }
                })
                .width(Length::Fill)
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
        .style(|_| container_style!(background = background_color(Colors::Default.get_color())))
      } else {
        widget::container(widget::column![]).width(0).height(0)
      }
    }
  ])
  .id("editor-container")
  .width(Length::Fill)
  .height(Length::Fill)
  .into();
}
