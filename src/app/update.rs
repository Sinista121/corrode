use std::{borrow::Cow, fs, path::PathBuf, sync::mpsc};

use frozen_term::local_terminal;
use iced::{
  Event, Point, Task,
  futures::StreamExt,
  task::{Straw, sipper},
  widget::{self, pane_grid},
};

use notify::{EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use tokio_stream::wrappers::ReceiverStream;

use crate::{
  EDITOR_CONTEXT_MENU_HEIGHT, EDITOR_CONTEXT_MENU_WIDTH, EDITOR_INDENT_SIZE, Editor, Folder, Panes,
  TreeChild, colors::Colors, extenders::TextEditor, formatter, get_directory_tree, get_indent,
  get_text_column, highlighter::Highlighter, lsp, message::Message, vec_to_string,
};

pub fn update(editor: &mut Editor, message: Message) -> Task<Message> {
  match message {
    Message::Callable(f) => {
      let msg = f();
      update(editor, msg)
    }

    Message::CloseWindow() => iced::window::close(editor.window_id),

    Message::DragStart() => {
      editor.maximized = false;
      iced::window::drag(editor.window_id)
    }

    Message::ResizeWindow() => {
      if let Some(_) = &editor.editor_state.creation_state.data {
        editor.editor_state.creation_state.data = None;
      }

      if let Some(direction) = editor.window_resize_direction {
        editor.window_resizing = true;
        return iced::window::drag_resize(editor.window_id, direction);
      }

      Task::none()
    }

    Message::ResizeRelease() => {
      if editor.window_resizing {
        editor.window_resizing = false;
      }

      Task::none()
    }

    Message::UpdateResize(interaction, direction) => {
      editor.window_interaction = interaction;
      editor.window_resize_direction = direction;
      Task::none()
    }

    Message::SetWindowId(id) => {
      editor.window_id = id;
      Task::none()
    }

    Message::DirectoryClick() => {
      editor.editor_state.creation_state.folder = editor.folder.path.clone();
      Task::none()
    }

    Message::MouseClick() => {
      if let Some(_) = editor.editor_state.creation_state.data {
        editor.editor_state.creation_state.data = None;
      }

      Task::none()
    }

    Message::Event(event) => {
      match event {
        Event::Window(e) => match e {
          iced::window::Event::Resized(s) => {
            editor.window_size = s;
          }
          _ => {}
        },
        _ => {}
      }

      Task::none()
    }

    Message::MinimizeWindow() => iced::window::minimize(editor.window_id, true),

    Message::ToggleMaximize() => {
      if editor.maximized == true {
        editor.maximized = false;
        iced::window::maximize(editor.window_id, false)
      } else {
        editor.maximized = true;
        iced::window::maximize(editor.window_id, true)
      }
    }

    Message::UpdateTerminalLines(str) => {
      editor.terminal_lines.push(str);
      Task::none()
    }

    Message::Terminal(message) => {
      let action = editor.local_term.update(message);

      match action {
        local_terminal::Action::Run(task) => task.map(Message::Terminal),
        local_terminal::Action::IdChanged => Task::none(),
        local_terminal::Action::Close => iced::exit(),
        local_terminal::Action::None => Task::none(),
      }
    }

    Message::TerminalContent(action) => {
      let cloned_action = action.clone();
      match action {
        TextEditor::Action::Edit(edit) => match edit {
          TextEditor::Edit::Enter => {
            let terminal = &mut editor.terminal;
            let content = editor.terminal_content.text().clone();

            terminal.write(content.as_str(), true);

            return Task::none();
          }

          _ => {}
        },

        _ => {}
      }

      editor.terminal_content.perform(cloned_action);
      Task::none()
    }

    Message::ToggleTerminal() => {
      if editor.panes.len() == 2 {
        let (tpane, tsplit) = editor
          .pane_state
          .split(
            pane_grid::Axis::Horizontal,
            editor.panes[1],
            Panes::TerminalPane,
          )
          .unwrap();

        editor.pane_state.resize(tsplit, 0.6);
        editor.panes.push(tpane);

        Task::none()
      } else {
        let tpane = editor.panes.pop().unwrap();
        editor.pane_state.close(tpane);
        Task::none()
      }
    }

    Message::ResizePanes(pane_grid::ResizeEvent { split, ratio }) => {
      editor.pane_state.resize(split, ratio);
      Task::none()
    }

    Message::ScrollNumbers(offset) => {
      if let Some(editor_offset) = editor.editor_state.scroll_offset {
        if editor_offset.y != offset.y {
          editor.editor_state.update_scroll_offset(Some(offset));
          return widget::scrollable::scroll_to::<Message>("number-column", offset);
        }
      } else {
        editor.editor_state.update_scroll_offset(Some(offset));
        return widget::scrollable::scroll_to::<Message>("number-column", offset);
      }

      Task::none()
    }

    Message::ScrollContent(offset) => {
      if let Some(editor_offset) = editor.editor_state.scroll_offset {
        if editor_offset.y != offset.y {
          editor.editor_state.update_scroll_offset(Some(offset));
          return widget::scrollable::scroll_to::<Message>("content-scroller", offset);
        }
      } else {
        editor.editor_state.update_scroll_offset(Some(offset));
        return widget::scrollable::scroll_to::<Message>("content-scroller", offset);
      }

      Task::none()
    }

    Message::FormatDocument() => {
      let path = editor.editor_state.open_file.clone();
      Task::<Message>::perform(
        async move {
          let extension = path.split(".").last().map(|ext| ext.to_string()).unwrap();
          formatter::format_code(extension, path).await;
        },
        |_| Message::None(),
      )
    }

    Message::EditorBounds(rect) => {
      if let Some(bounds) = rect {
        println!("{:#?}", bounds);
        editor.editor_state.bounds = bounds;
      }
      Task::none()
    }

    Message::OpenFile(path, content) => {
      let mut task: Task<Message> = Task::none();
      let extension = path.split(".").last().map(|ext| ext.to_string());
      if let Some(ext) = extension {
        if let Some(TreeChild::File { is_open, .. }) =
          editor.folder.tree.get_mut(&editor.editor_state.open_file)
        {
          *is_open = false;
        }

        if let Some(TreeChild::File { is_open, .. }) = editor.folder.tree.get_mut(&path) {
          editor.editor_state.open_file = path;
          *is_open = true;
        }

        editor.content = TextEditor::Content::with_text(content.as_str());
        editor.editor_state.indent_lines.lines = editor.get_content_lines();
        editor.editor_state.indent_lines.focused_bracket = None;
        editor.highlighter_instance.set_extension(&ext);

        editor.editor_state.update_focused(-1);
        editor.text_column = get_text_column(
          &mut editor.highlighter_instance,
          &editor.editor_state,
          &editor.content,
          &vec![],
        );

        task =
          Task::<Message>::perform(async move { lsp::start_server(ext.clone()).await }, |_| {
            Message::None()
          });
      }

      Task::batch(vec![
        widget::container::visible_bounds("text-container").map(Message::EditorBounds),
        task,
        iced::advanced::widget::operate(iced::advanced::widget::operation::focusable::unfocus::<
          Message,
        >()),
      ])
    }

    Message::EditTree(tree) => {
      editor.folder.tree = tree;
      Task::none()
    }

    Message::Create(format) => {
      if let Some(data) = editor.editor_state.creation_state.data.clone() {
        editor.editor_state.creation_state.data = None;

        if format == "folder" {
          fs::create_dir(format!("{}\\{}", editor.folder.path, data.content))
            .expect("Folder creation failed!");

          let path = PathBuf::from(editor.folder.path.clone());

          return Task::perform(async move { get_directory_tree(&path).await }, |tree| {
            Message::EditTree(tree)
          });
        }
      }

      Task::none()
    }

    Message::Creation(format) => {
      let last_folder = editor.editor_state.creation_state.folder.clone();
      println!("Current dir: {}", last_folder);

      if let Some(TreeChild::Dir { is_open, .. }) = editor.folder.tree.get_mut(&last_folder) {
        if !*is_open {
          *is_open = true
        }
      }

      editor.editor_state.creation_state.data = Some(crate::CreationData {
        format: format,
        content: String::new(),
      });

      widget::text_input::focus("creation-input")
    }

    Message::CreationContent(content) => {
      if let Some(data) = editor.editor_state.creation_state.data.as_mut() {
        data.content = content;
      }

      Task::none()
    }

    Message::OpenFolder(path) => {
      if let Some(TreeChild::Dir { is_open, .. }) = editor.folder.tree.get_mut(&path) {
        *is_open = !*is_open;
        editor.editor_state.creation_state.folder = path;
      }

      Task::none()
    }

    Message::WatcherInfo(event) => {
      println!(
        "FOLDER UPDATE | Kind: {:#?} | Path: {:#?}",
        event.kind, event.paths[0]
      );

      let buf = event.paths[0].clone();
      if let Some(path) = buf.to_str() {
        match event.kind {
          EventKind::Create(_) => {
            let file_name = buf.file_name().and_then(|f| f.to_str()).unwrap();
            println!(
              "CREATING: {} - {:#?}",
              file_name,
              file_name.split(".").count()
            );

            if file_name.split(".").count() > 1 {
            } else {
              editor.folder.tree.insert(
                path.into(),
                TreeChild::Dir {
                  is_open: false,
                  path: path.into(),
                  children: vec![],
                },
              );
            }
          }

          EventKind::Remove(_) => {
            println!(
              "REMOVING: {}",
              path
            );

            editor.folder.tree.remove(path);
          }

          _ => {}
        }
      }

      Task::none()
    }

    Message::WatcherResult(_) => Task::none(),

    Message::SetFolder(folder) => {
      editor.terminal.path = folder.path.clone();
      editor.editor_state.creation_state.folder = folder.path.clone();
      editor.folder = folder.clone();

      fn watcher_stream(path: String) -> impl iced::futures::Stream<Item = notify::Event> {
        let (tx, rx) = tokio::sync::mpsc::channel::<Result<notify::Event, notify::Error>>(100);

        let mut watcher = RecommendedWatcher::new(
          move |res| {
            let _ = tx.try_send(res);
          },
          notify::Config::default(),
        )
        .expect("Watcher failed");

        watcher
          .watch(std::path::Path::new(&path), RecursiveMode::Recursive)
          .unwrap();

        iced::futures::stream::unfold((watcher, rx), |(w, mut rx)| async move {
          match rx.recv().await {
            Some(Ok(event)) => Some((event, (w, rx))),
            Some(Err(_)) => {
              println!("WATCHER ERROR!");
              None
            }
            None => None,
          }
        })
      }

      Task::stream(watcher_stream(folder.path.clone())).map(Message::WatcherInfo)
    }

    Message::GetFolderDirectory(name, path) => {
      let p2 = path.clone();
      Task::<Message>::perform(async move { get_directory_tree(&p2).await }, move |f| {
        if let Some(folder_path) = path.to_str() {
          Message::SetFolder(Folder {
            path: folder_path.to_string(),
            name: name,
            tree: f,
          })
        } else {
          Message::None()
        }
      })
    }

    Message::EditContent(action, highlight) => {
      let cloned_action = action.clone();
      let mut updated = false;

      fn split_lines_safe(s: &str) -> Vec<&str> {
        let (mut lines, mut start, mut dq, mut sq, mut esc) = (Vec::new(), 0, false, false, false);

        for (i, c) in s.char_indices() {
          if esc {
            esc = false;
            continue;
          }
          match c {
            '\\' => esc = true,
            '"' if !sq => dq = !dq,
            '\'' if !dq => sq = !sq,
            '\n' if !dq && !sq => {
              lines.push(&s[start..i]);
              start = i + 1;
            }
            _ => {}
          }
        }

        if start < s.len() {
          lines.push(&s[start..]);
        }

        lines
      }

      match action {
        TextEditor::Action::Click(_) | TextEditor::Action::Move(_) => {
          if let Some(_) = editor.editor_state.context_menu {
            editor.editor_state.update_context_menu(None);
          }

          editor.content.perform(cloned_action);
        }

        TextEditor::Action::RightClick(pos) => {
          if let Some(scroll_offset) = editor.editor_state.scroll_offset {
            fn formula(v: f32, max: f32, w: f32) -> f32 {
              v.clamp(0.0, (max - w).max(0.0))
            }

            let custom_pos = Point::new(
              formula(
                pos.x - scroll_offset.x,
                editor.editor_state.bounds.width,
                EDITOR_CONTEXT_MENU_WIDTH,
              ),
              formula(
                pos.y - scroll_offset.y,
                editor.editor_state.bounds.height,
                EDITOR_CONTEXT_MENU_HEIGHT,
              ),
            );

            editor.editor_state.update_context_menu(Some(custom_pos));
          }
        }

        TextEditor::Action::Edit(edit) => {
          match edit {
            TextEditor::Edit::Paste(_) => {
              editor.content.perform(cloned_action);
              editor.text_column = get_text_column(
                &mut editor.highlighter_instance,
                &editor.editor_state,
                &editor.content,
                &vec![],
              );
            }

            TextEditor::Edit::Indent => {
              let indent_size = EDITOR_INDENT_SIZE as usize;
              let indentation = " ".repeat(indent_size);

              for char in indentation.chars() {
                editor
                  .content
                  .perform(TextEditor::Action::Edit(TextEditor::Edit::Insert(char)));
              }
            }
            TextEditor::Edit::Enter => {
              let line_content =
                vec_to_string(&editor.text_column[editor.editor_state.focused as usize]);

              updated = true;
              let updated_focus = editor.editor_state.focused + 1;

              let next_line =
                editor
                  .content
                  .line(updated_focus as usize)
                  .unwrap_or(TextEditor::Line {
                    ending: TextEditor::LineEnding::default(),
                    text: Cow::default(),
                  });

              let mut indent_level = get_indent(&next_line.text.to_string());
              let indent_size = EDITOR_INDENT_SIZE as usize;

              if indent_level == 0 {
                let current_indent_level = get_indent(&line_content);
                indent_level = current_indent_level;
              }

              let indentation = " ".repeat(indent_size).repeat(indent_level as usize);
              editor.content.perform(cloned_action);

              for char in indentation.chars() {
                editor
                  .content
                  .perform(TextEditor::Action::Edit(TextEditor::Edit::Insert(char)));
              }

              let prev_content = &line_content[0..(editor.editor_state.col as usize)];
              let new_content =
                indentation + &line_content[(editor.editor_state.col as usize)..line_content.len()];

              editor.text_column[editor.editor_state.focused as usize] = {
                if prev_content.len() == 0 {
                  vec![(String::new(), Colors::get_color(Colors::White))]
                } else {
                  Highlighter::highlight_code(
                    &mut editor.highlighter_instance,
                    editor.editor_state.focused as usize,
                    prev_content.to_string(),
                  )
                }
              };

              editor.text_column.insert(
                updated_focus as usize,
                if new_content.len() == 0 {
                  vec![(String::new(), Colors::get_color(Colors::White))]
                } else {
                  Highlighter::highlight_code(
                    &mut editor.highlighter_instance,
                    updated_focus as usize,
                    new_content.to_string(),
                  )
                },
              );

              if new_content.len() == 0 {
                updated = false
              }
            }

            TextEditor::Edit::Backspace => {
              if let Some(selected_lines) = editor.content.selection() {
                let slines = split_lines_safe(&selected_lines);
                println!("LINES: {:#?}", slines);

                let mut find_index = 0;
                for (index, line) in editor.content.lines().enumerate() {
                  if line.text.contains(slines[0]) == true {
                    find_index = index;
                  }
                }

                println!(
                  "RANGE: {} - {} - {}",
                  find_index,
                  slines.len(),
                  slines.len() - 1 + find_index
                );

                let lines: Vec<String> =
                  editor.content.lines().map(|f| f.text.to_string()).collect();

                let start = &lines[0..find_index];
                let end = &lines[(slines.len() + find_index)..];

                let combined = [start, end].concat();
                editor.content = TextEditor::Content::with_text(&combined.join("\n"));

                println!("REPLACED [{}]", &combined.join("\n"));

                editor.content.perform(cloned_action);

                editor.text_column = get_text_column(
                  &mut editor.highlighter_instance,
                  &editor.editor_state,
                  &editor.content,
                  &editor.text_column,
                );

                editor.editor_state.update_focused(find_index as i32);
              } else {
                let current_line = editor.content.line((editor.editor_state.focused) as usize);
                if let Some(line_content) = current_line {
                  let updated_focus = editor.editor_state.focused - 1;

                  if editor.editor_state.col == 0 && editor.editor_state.focused != 0 {
                    updated = true;

                    if line_content.text.len() == 0 {
                      editor
                        .text_column
                        .remove(editor.editor_state.focused as usize);
                    } else {
                      let mut line = vec_to_string(&editor.text_column[updated_focus as usize]);

                      line.push_str(&line_content.text);

                      editor.text_column[updated_focus as usize] = Highlighter::highlight_code(
                        &mut editor.highlighter_instance,
                        updated_focus as usize,
                        line,
                      );

                      editor
                        .text_column
                        .remove(editor.editor_state.focused as usize);
                    }
                  }
                }

                editor.content.perform(cloned_action);
              }
            }

            _ => {
              editor.content.perform(cloned_action);
            }
          }

          editor.editor_state.indent_lines.lines = editor.get_content_lines();
          editor.editor_state.indent_lines.redraw();
        }

        _ => {
          editor.content.perform(cloned_action);
        }
      }

      let (line, col) = editor.content.cursor_position();

      let find_bracket = editor.highlighter_instance.brackets.iter().filter(|p| {
        if let Some(end) = p.end {
          (line >= p.start.0 && line <= end.0) && (col >= p.start.1)
        } else {
          false
        }
      });

      // println!("FINDING: {:#?}", find_bracket.clone().last());
      if let Some(bracket) = find_bracket.last() {
        if let Some(end) = bracket.end {
          let brack = Some((bracket.start, end));
          editor.focused_bracket = brack;

          if bracket.start.0 != end.0 {
            editor.editor_state.indent_lines.focused_bracket = brack;
            editor.editor_state.indent_lines.redraw();
          }
        }
      } else {
        editor.focused_bracket = None;
      }

      editor.editor_state.update_focused(line as i32);
      editor.editor_state.update_col(col as i32);

      if highlight == true && updated == false {
        editor.text_column = get_text_column(
          &mut editor.highlighter_instance,
          &editor.editor_state,
          &editor.content,
          &editor.text_column,
        );
      }

      Task::none()
    }

    Message::None() => Task::none(),
  }
}
