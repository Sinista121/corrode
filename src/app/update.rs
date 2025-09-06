use std::{borrow::Cow, fs, path::PathBuf};

use frozen_term::local_terminal::{self, InputSequence};
use iced::{
  Event, Point, Task,
  widget::{self, pane_grid},
};

use notify::{EventKind, RecommendedWatcher, RecursiveMode, Watcher};

use crate::{
  EDITOR_CONTEXT_MENU_HEIGHT, EDITOR_CONTEXT_MENU_WIDTH, EDITOR_INDENT_SIZE, Editor, Folder, Panes,
  TabFile, TreeChild,
  engines::wrapper::{EngineMessage, EngineWrapper},
  extenders::TextEditor::{self, Content},
  formatter, get_directory_tree, get_indent, lsp,
  message::Message,
};

pub fn update(editor: &mut Editor, message: Message) -> Task<Message> {
  fn open_file(editor: &mut Editor, path: String, content: String) -> Task<Message> {
    let mut task: Task<Message> = Task::none();
    let extension = path.split(".").last().map(|ext| ext.to_string());
    if let Some(ext) = extension {
      if let Some(TreeChild::File { is_open, .. }) =
        editor.folder.tree.get_mut(&editor.editor_state.open_file)
      {
        *is_open = false;
      }

      if let Some(TreeChild::File { is_open, .. }) = editor.folder.tree.get_mut(&path) {
        editor.editor_state.open_file = path.clone();
        *is_open = true;
      }

      editor.content = TextEditor::Content::with_text(content.as_str());
      editor
        .editor_state
        .indent_lines
        .reset_lines(editor.get_content_lines());

      editor.editor_state.indent_lines.redraw();

      editor.editor_state.file_open = true;
      editor.settings.is_open = false;
      editor.editor_state.open_file_extension = ext.clone();

      if let Some(prev_tab) = editor.editor_state.tabs.iter_mut().find(|t| t.is_open) {
        prev_tab.is_open = false;
      }

      if let Some(tab_file) = editor.editor_state.tabs.iter_mut().find(|t| t.path == path) {
        tab_file.is_open = true;
      } else {
        editor.editor_state.tabs.push(TabFile {
          path: path.clone(),
          is_open: true,
        });
      }

      editor.editor_state.context_menu = None;

      editor.editor_state.update_focused(-1);
      editor.editor_state.editor_bounds = iced::Size {
        width: 0.0,
        height: 0.0,
      };

      // task =
      //   Task::<Message>::perform(async move { lsp::start_server(ext.clone()).await }, |_| {
      //     Message::None()
      //   });
    }

    Task::batch(vec![
      widget::container::visible_bounds("editor-container").map(Message::EditorBounds),
      task,
      iced::advanced::widget::operate(iced::advanced::widget::operation::focusable::unfocus::<
        Message,
      >()),
    ])
  }

  match message {
    Message::Callable(f) => {
      let msg = f();
      update(editor, msg)
    }

    Message::EditorDrop() => {
      if let Some(path) = editor.editor_state.drag_item.clone() {
        if let Some(TreeChild::File { content, .. }) = editor.folder.tree.get(&path) {
          return open_file(editor, path, content.to_string());
        }
      }

      Task::none()
    }

    Message::EditorEnter(state) => {
      if editor.editor_state.dragging {
        editor.editor_state.editor_drop_active = state;
      }

      Task::none()
    }

    Message::TreeItemDrag() => {
      if let Some(_) = &editor.editor_state.drag_item {
        editor.editor_state.dragging = true;
      }

      Task::none()
    }

    Message::TreeItemDrop() => {
      println!("DROPPED AT {:#?}", editor.editor_state.drag_pos);

      editor.editor_state.dropped = true;
      editor.editor_state.drag_item = None;
      editor.editor_state.dragging = false;
      editor.editor_state.editor_drop_active = false;

      Task::none()
    }

    Message::SetDragPos(point) => {
      if editor.editor_state.dropped {
        editor.editor_state.dropped = false;
      }

      editor.editor_state.drag_pos = point;
      Task::none()
    }

    Message::TreeItemRelease(msg) => {
      editor.editor_state.drag_item = None;

      if editor.editor_state.dragging {
        editor.editor_state.dragging = false;
        Task::none()
      } else {
        Task::perform(async {}, |_| *msg)
      }
    }

    Message::TreeItemHover(path, state) => {
      if let Some(child) = editor.folder.tree.get_mut(&path) {
        match child {
          TreeChild::File { is_hovered, .. } | TreeChild::Dir { is_hovered, .. } => {
            *is_hovered = state;
          }

          _ => {}
        }
      }

      Task::none()
    }

    Message::TreeItemPress(path) => {
      editor.editor_state.drag_item = Some(path);
      Task::none()
    }

    Message::ToggleSettings() => {
      if editor.editor_state.file_open {
        editor.editor_state.file_open = false;
      } else if editor.editor_state.tabs.len() > 0 {
        editor.editor_state.file_open = true;
      }

      editor.settings.is_open = !editor.settings.is_open;

      Task::none()
    }

    Message::SetSettingsCategory(category) => {
      editor.settings.category = category;
      Task::none()
    }

    Message::CloseWindow() => iced::window::close(editor.window_id),

    Message::SetDirectoryHovered(state) => {
      editor.directory_hovered = state;
      Task::none()
    }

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
      editor.editor_state.context_menu = None;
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
          iced::window::Event::FileHovered(p) => {
            println!("FILE!: {:#?}", p);
            editor.editor_state.drag_item = p.to_str().and_then(|s| Some(s.to_string()));
          }
          iced::window::Event::FileDropped(_) => {
            return Task::perform(async {}, |_| Message::TreeItemDrop());
          }
          _ => {}
        },
        // iced::Event::Mouse(iced::mouse::Event::CursorMoved { position }) => {
        //   editor.editor_state.drag_pos = position;
        // }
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

    Message::Terminal(message) => {
      let action = editor.local_term.update(message);

      match action {
        local_terminal::Action::Run(task) => task.map(Message::Terminal),
        local_terminal::Action::IdChanged => Task::none(),
        local_terminal::Action::Close => iced::exit(),
        local_terminal::Action::None => Task::none(),
      }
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
      if editor.directory_hovered {
        editor.directory_hovered = false;
      }

      editor.pane_state.resize(split, ratio);
      Task::none()
    }

    Message::ScrollNumbers(offset) => {
      editor.editor_state.scrollable_offset = offset.y;
      Task::none()

      // if editor.editor_state.manual_scroll {
      //   editor.editor_state.manual_scroll = false;
      //   return Task::none();
      // }

      // editor.editor_state.update_scroll_offset(Some(offset));
      // editor.editor_state.manual_scroll_number = true;
      // return widget::scrollable::scroll_to::<Message>("number-column", offset);
    }

    Message::ScrollContent(offset) => {
      if editor.editor_state.manual_scroll_number {
        editor.editor_state.manual_scroll_number = false;
        return Task::none();
      }

      editor.editor_state.update_scroll_offset(Some(offset));
      editor.editor_state.manual_scroll = true;
      return widget::scrollable::scroll_to::<Message>("content-scroller", offset);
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
        editor.editor_state.bounds = bounds;
      }
      Task::none()
    }

    Message::CloseTab(path) => {
      if let Some(tab_file_index) = editor.editor_state.tabs.iter().position(|t| t.path == path) {
        editor.editor_state.tabs.remove(tab_file_index);

        if let Some(TreeChild::File { is_open, .. }) = editor.folder.tree.get_mut(&path) {
          *is_open = false;
        }

        if let Some(last_tab) = editor.editor_state.tabs.last_mut() {
          last_tab.is_open = true;
          let tab_path = last_tab.path.clone();

          if let Some(TreeChild::File { content, .. }) = editor.folder.tree.get(&last_tab.path) {
            return open_file(editor, tab_path, content.to_string());
          }
        } else {
          editor.editor_state.file_open = false;
        }
      }

      Task::none()
    }

    Message::ActivateTab(path) => {
      if let Some(prev_tab) = editor.editor_state.tabs.iter_mut().find(|t| t.is_open) {
        if prev_tab.path != path {
          prev_tab.is_open = false;

          if let Some(tab_file) = editor.editor_state.tabs.iter_mut().find(|t| t.path == path) {
            tab_file.is_open = true;

            if let Some(TreeChild::File { content, .. }) = editor.folder.tree.get(&path) {
              return open_file(editor, path, content.to_string());
            }
          }
        }
      }

      Task::none()
    }

    Message::OpenFile(path, content) => open_file(editor, path, content),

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
                  is_hovered: false,
                  path: path.into(),
                  children: vec![],
                },
              );
            }
          }

          EventKind::Remove(_) => {
            println!("REMOVING: {}", path);

            editor.folder.tree.remove(path);
          }

          _ => {}
        }
      }

      Task::none()
    }

    Message::SetFolder(folder) => {
      editor.terminal.path = folder.path.clone();
      editor.editor_state.creation_state.folder = folder.path.clone();
      editor.folder = folder.clone();
      editor.editor_state.open_file = String::new();
      editor.content = Content::new();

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

      Task::batch([
        editor
          .local_term
          .inject_input(InputSequence::Raw(
            format!("cd {}\rcls\r", folder.path.clone()).into_bytes(),
          ))
          .map(Message::Terminal),
        Task::stream(watcher_stream(folder.path.clone())).map(Message::WatcherInfo),
      ])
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

    Message::EditContent(action) => {
      let cloned_action = action.clone();
      let mut is_focus = true;

      match action {
        TextEditor::Action::UpdateEngine(msg) => {
          if let Some(engine) = editor.editor_state.engine.as_mut() {
            match engine {
              EngineWrapper::Vim(v) => match msg {
                EngineMessage::UpdateMode(mode) => {
                  v.mode = mode;
                }
              },

              _ => {}
            }
          }
        }

        TextEditor::Action::Click(_) | TextEditor::Action::Move(_) => {
          if let Some(_) = editor.editor_state.context_menu {
            editor.editor_state.update_context_menu(None);
          }

          editor.content.perform(cloned_action);
        }

        TextEditor::Action::Bounds(bounds) => {
          editor.editor_state.editor_bounds = bounds;
          is_focus = false;
        }

        TextEditor::Action::RightClick(pos) => {
          is_focus = false;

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

              if indent_level == 0 {
                let current_line = editor
                  .content
                  .line(editor.editor_state.focused as usize)
                  .unwrap_or(TextEditor::Line {
                    ending: TextEditor::LineEnding::default(),
                    text: Cow::default(),
                  });

                indent_level = get_indent(&current_line.text.to_string());
              }

              let indent_size = EDITOR_INDENT_SIZE as usize;

              let indentation = " ".repeat(indent_size).repeat(indent_level as usize);
              editor.content.perform(cloned_action);

              for char in indentation.chars() {
                editor
                  .content
                  .perform(TextEditor::Action::Edit(TextEditor::Edit::Insert(char)));
              }
            }

            TextEditor::Edit::Backspace => {
              editor.content.perform(cloned_action);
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

      // let find_bracket = editor.highlighter_instance.brackets.iter().filter(|p| {
      //   if let Some(end) = p.end {
      //     (line >= p.start.0 && line <= end.0) && (col >= p.start.1)
      //   } else {
      //     false
      //   }
      // });

      // if let Some(bracket) = find_bracket.last() {
      //   if let Some(end) = bracket.end {
      //     let brack = Some((bracket.start, end));
      //     editor.focused_bracket = brack;

      //     if bracket.start.0 != end.0 {
      //       editor.editor_state.indent_lines.focused_bracket = brack;
      //       editor.editor_state.indent_lines.redraw();
      //     }
      //   }
      // } else {
      //   editor.focused_bracket = None;
      // }

      if is_focus {
        editor.editor_state.update_focused(line as i32);
        editor.editor_state.update_col(col as i32);

        editor.editor_state.indent_lines.focused_line = Some(line as f32);
        editor.editor_state.indent_lines.redraw();
      }

      Task::none()
    }

    Message::None() => Task::none(),
  }
}
