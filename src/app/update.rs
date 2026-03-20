use std::{
  borrow::Cow,
  fs,
  path::{Path, PathBuf},
  sync::Arc,
  time::Instant,
};

use frozen_term::local_terminal::{self, InputSequence};
use iced::{
  Event, Point, Task,
  widget::{self, pane_grid},
};

use iced_core::text::editor::Motion;
use notify::{EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use serde_json::json;
use tokio::sync::{Mutex, broadcast};
use tokio_stream::{Stream, wrappers::BroadcastStream};

use crate::{
  CompletionChoice, CompletionKind, DiagnosticData, EDITOR_CONTEXT_MENU_HEIGHT,
  EDITOR_CONTEXT_MENU_WIDTH, EDITOR_FONT_SIZE, EDITOR_INDENT_SIZE, Editor, ExtensionData, Folder,
  HoverData, LINE_HEIGHT_PX, Panes, TabFile, TreeChild,
  engines::wrapper::{EditorMode, EngineMessage, EngineWrapper},
  extenders::TextEditor::{self, Content},
  formatter, get_directory_tree, get_indent,
  helper::get_path,
  lsp,
  message::Message,
  semantics::SemanticChunker,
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

      let diagnostics = editor.editor_state.diagnostics.get(&path);
      if let Some(diags) = diagnostics {
        editor.editor_state.canvas.diagnostics = Some(diags.to_vec());
      }

      let chunks = SemanticChunker::new().chunk_file(Path::new(&path), &content);
      println!("CHUNKS: {:#?}", chunks);

      let mut file_content = String::new();

      if let Some(TreeChild::File { is_open, .. }) = editor.folder.tree.get_mut(&path) {
        editor.editor_state.open_file = path.clone();
        editor.editor_state.last_open = path.clone();
        *is_open = true;
      }

      editor.content = TextEditor::Content::with_text(content.as_str());
      editor
        .editor_state
        .canvas
        .reset_lines(editor.get_content_lines());

      editor.editor_state.hover_data = None;
      editor.editor_state.canvas.hover_data = None;

      editor.editor_state.canvas.redraw();

      editor.editor_state.file_open = true;
      editor.settings.is_open = false;
      editor.extensions.is_open = false;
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

      if let Some(lsp) = &editor.lsp_server {
        let lsp_clone = lsp.clone();
        task = Task::perform(
          async move {
            let mut lsp_server = lsp_clone.lock().await;
            let data = json!({
                "jsonrpc": "2.0",
                "method": "textDocument/didOpen",
                "params": {
                    "textDocument": {
                        "uri": format!("file:///{}", path.clone().replace("\\", "/")),
                        "languageId": "rust",
                        "version": 1,
                        "text": content
                    }
                }
            });

            lsp_server.send(&data).await;
          },
          |_| Message::None(),
        );
      }
    }

    Task::batch(vec![
      widget::selector::find(widget::selector::id("editor-container"))
        .and_then(|f| Task::perform(async move { f.visible_bounds() }, |r| r))
        .map(Message::EditorBounds),
      task,
    ])
  }

  match message {
    Message::Callable(f) => {
      let msg = f();
      update(editor, msg)
    }

    Message::HoverTooltipEnter(state) => {
      editor.editor_state.hover_markdown_hovered = state;
      Task::none()
    }

    Message::MarkdownUrl(url) => {
      println!("MARKDOWN URL: {:#?}", url);
      Task::none()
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

    Message::ToggleSearch() => {
      println!("UNFOCUS");
      iced::advanced::widget::operate(iced::advanced::widget::operation::focusable::unfocus::<
        Message,
      >())
      // return Task::batch([iced::advanced::widget::operate(
      //   iced::advanced::widget::operation::focusable::unfocus::<Message>(),
      // )]);
    }

    Message::ToggleSettings() => {
      if editor.editor_state.file_open {
        editor.editor_state.file_open = false;
      } else if editor.editor_state.tabs.len() > 0 {
        editor.editor_state.file_open = true;
      }

      editor.settings.is_open = !editor.settings.is_open;
      if editor.settings.is_open {
        editor.extensions.is_open = false;
      }

      Task::none()
    }

    Message::ExtensionList(res) => {
      // Load all icons
      let icon_tasks: Vec<Task<Message>> = res
        .iter()
        .filter_map(|ext| {
          let icon_url = &ext.icon_url;
          let id = ext.id.clone();
          let url = icon_url.clone();

          Some(Task::perform(
            async move {
              match reqwest::get(&url).await {
                Ok(response) => match response.bytes().await {
                  Ok(bytes) => Ok(widget::image::Handle::from_bytes(bytes)),
                  Err(e) => Err(e.to_string()),
                },
                Err(e) => Err(e.to_string()),
              }
            },
            move |result| Message::ExtensionIconLoaded(id, result),
          ))
        })
        .collect();

      editor.extensions.results = res;

      Task::batch(icon_tasks)
    }

    Message::ExtensionIconLoaded(id, result) => {
      if let Ok(handle) = result {
        editor.extensions.extension_icons.insert(id, handle);
      }

      Task::none()
    }

    Message::UninstallExtension(id) => {
      let extensions_dir = get_path(String::from("extensions"));
      let file_path = extensions_dir.join(format!("{}.wasm", id));

      editor.extensions.installed.remove(&id);

      Task::perform(
        async move {
          return tokio::fs::remove_file(file_path).await;
        },
        |_| Message::None(),
      )
    }

    Message::InstallExtension(id) => {
      let Some(ext) = editor
        .extensions
        .results
        .iter()
        .find(|e| e.id == id)
        .cloned()
      else {
        return Task::none();
      };

      editor.extensions.installing_queue.insert(id.clone());

      Task::perform(
        async move {
          let response = reqwest::get(&ext.download_url)
            .await
            .map_err(|e| e.to_string())?;

          let wasm_bytes = response.bytes().await.map_err(|e| e.to_string())?;

          let extensions_dir = if let Ok(manifest_dir) = std::env::var("CARGO_MANIFEST_DIR") {
            std::path::PathBuf::from(manifest_dir).join("extensions")
          } else {
            std::env::current_exe()
              .expect("Failed to get exe path")
              .parent()
              .expect("Failed to get parent dir")
              .join("extensions")
          };

          tokio::fs::create_dir_all(&extensions_dir)
            .await
            .map_err(|e| e.to_string())?;

          let file_path = extensions_dir.join(format!("{}.wasm", ext.id));
          tokio::fs::write(&file_path, wasm_bytes)
            .await
            .map_err(|e| e.to_string())?;

          Ok(())
        },
        move |result| Message::ExtensionInstalled(id, result),
      )
    }

    Message::ExtensionInstalled(id, result) => {
      editor.extensions.installing_queue.remove(&id);

      match result {
        Ok(()) => {
          editor.extensions.installed.insert(id.clone());
          println!("✅ Extension {} installed successfully!", id);

          // TODO: Load the WASM plugin here
          // self.load_extension(&id)?;
        }
        Err(e) => {
          eprintln!("❌ Failed to install extension {}: {}", id, e);
        }
      }

      Task::none()
    }

    Message::InstalledExtensionList(list) => {
      println!("INSTALLED EXTENSIONS: {:#?}", list);
      editor.extensions.installed = list;

      Task::none()
    }

    Message::ToggleExtensions() => {
      if editor.editor_state.file_open {
        editor.editor_state.file_open = false;
      } else if editor.editor_state.tabs.len() > 0 {
        editor.editor_state.file_open = true;
      }

      if editor.extensions.is_open {
        editor.extensions.is_open = false;
        Task::none()
      } else {
        editor.extensions.is_open = true;
        editor.settings.is_open = false;

        Task::perform(
          async {
            let url = "https://raw.githubusercontent.com/Sinista121/corrode-extensions/main/extension_registry.json";
            let response = reqwest::get(url).await?;
            let extensions: Vec<ExtensionData> = response.json().await?;

            println!("{:#?}", extensions);

            Ok(extensions)
          },
          |res: Result<Vec<ExtensionData>, reqwest::Error>| {
            Message::ExtensionList(res.expect("Extension List Failed"))
          },
        )
      }
    }

    Message::SetSettingsCategory(category) => {
      editor.settings.category = category;
      Task::none()
    }

    Message::CloseWindow() => {
      println!("Editor id {}", editor.window_id);
      iced::window::close(editor.window_id)
    }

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
      editor.editor_state.scroll_offset = Some(offset);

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
      return widget::operation::scroll_to::<Message>("content-scroller", offset);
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
      let mut task = Task::none();

      if let Some(tab_file_index) = editor.editor_state.tabs.iter().position(|t| t.path == path) {
        editor.editor_state.tabs.remove(tab_file_index);

        if let Some(EngineWrapper::Vim(v)) = editor.editor_state.engine.as_mut() {
          v.mode = EditorMode::Normal;
        }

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

        if let Some(lsp) = &editor.lsp_server {
          let lsp_clone = lsp.clone();
          task = Task::perform(
            async move {
              let mut lsp_server = lsp_clone.lock().await;
              let data = json!({
                "jsonrpc": "2.0",
                "method": "textDocument/didClose",
                "params": {
                  "textDocument": {
                    "uri": format!("file:///{}", path.replace("\\", "/"))
                  }
                }
              });

              lsp_server.send(&data).await;
            },
            |_| Message::None(),
          );
        }
      }

      task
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

        let mut split_content: Vec<&str> = data.content.split("/").collect();
        let current_path = split_content.pop().unwrap();
        let mut folder_path = editor.folder.path.clone();

        fn create_folder(parent_path: &str, path: &str) -> String {
          let p = format!("{}\\{}", parent_path, path);
          fs::create_dir(&p).expect("Folder creation failed!");
          p
        }

        for folder in split_content {
          folder_path = create_folder(&folder_path, &folder);
        }

        println!(
          "HUH: {} | {} | {} | {}",
          format, folder_path, data.content, current_path
        );

        if format == "folder" {
          create_folder(&folder_path, &current_path);
        } else {
          fs::write(format!("{}\\{}", folder_path, current_path), "")
            .expect("File creation failed!");
        }

        let path = PathBuf::from(editor.folder.path.clone());

        return Task::perform(async move { get_directory_tree(&path).await }, |tree| {
          Message::EditTree(tree)
        });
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

      widget::operation::focus("creation-input")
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
        editor.editor_state.last_open = path.clone();
        editor.editor_state.creation_state.folder = path;
      }

      Task::none()
    }

    Message::WatcherInfo(event) => {
      // println!(
      //   "FOLDER UPDATE | Kind: {:#?} | Path: {:#?}",
      //   event.kind, event.paths[0]
      // );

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

    Message::LspMessage(v) => {
      if let Some(id) = v.get("id").and_then(|id| id.as_u64()) {
        if id == 42 {
          if let Some(result) = v.get("result") {
            if result.is_null() {
              editor.editor_state.hover_markdown_hovered = false;
              editor.editor_state.hover_data = None;
              editor.editor_state.canvas.set_hover_data(None);
            } else {
              if let Some(contents_obj) = result.get("contents")
                && let Some(kind) = contents_obj.get("kind").and_then(|v| v.as_str())
                && let Some(value) = contents_obj.get("value").and_then(|v| v.as_str())
                && let Some(range) = result.get("range")
              {
                if let Some(start) = range
                  .get("start")
                  .and_then(|s| s.get("character"))
                  .and_then(|c| c.as_u64())
                  && let Some(end) = range
                    .get("end")
                    .and_then(|e| e.get("character"))
                    .and_then(|c| c.as_u64())
                  && let Some(line) = range
                    .get("end")
                    .and_then(|e| e.get("line"))
                    .and_then(|c| c.as_u64())
                {
                  let line = line as u32;
                  let range = (start as u32, end as u32);

                  let mut markdown_data = vec![];

                  if kind == "markdown" {
                    markdown_data = widget::markdown::parse(value).collect();
                  } else {
                    let parts: Vec<_> = value.splitn(2, "\n\n\n").collect();
                    let formatted_value =
                      format!("```\n{}\n```\n\n{}", parts[0], parts.get(1).unwrap_or(&""));

                    markdown_data =
                      widget::markdown::parse(&format!("{}", formatted_value)).collect();
                  }

                  editor.editor_state.hover_markdown_hovered = true;
                  editor.editor_state.hover_data = Some(HoverData {
                    value: value.to_string(),
                    point: editor.editor_state.mouse_pos,
                    range,
                    line,
                    markdown_data,
                  });

                  editor
                    .editor_state
                    .canvas
                    .set_hover_data(Some((line, range)));

                  editor.editor_state.canvas.redraw();
                }
              }
            }
          }
        } else if id == 43 {
          if let Some(result) = v.get("result") {
            if let Some(items_data) = result.get("items") {
              if items_data.is_null() {
                editor.editor_state.completion_data = None;
              } else {
                let mut choices: Vec<CompletionChoice> = Vec::new();
                if let Some(items) = items_data.as_array() {
                  println!("ITEMS LABELS STARTO");
                  for item in items {
                    let kind = item
                      .get("kind")
                      .and_then(|k| k.as_u64())
                      .map(|k| match k {
                        3 | 4 => CompletionKind::Function,
                        9 => CompletionKind::Module,
                        22 => CompletionKind::Struct,
                        5 | 6 | 10 | 12 | 21 => CompletionKind::Variable,
                        _ => CompletionKind::Variable,
                      })
                      .unwrap_or(CompletionKind::Variable);

                    if let Some(label) = item.get("label").and_then(|l| l.as_str()) {
                      println!("{}", label);
                      if label.starts_with(&editor.editor_state.completion_text) {
                        choices.push(CompletionChoice {
                          label: label.to_string(),
                          kind,
                        });
                      }
                    }
                  }
                }

                editor.editor_state.completion_data = Some(choices);
              }
            }
          }
        } else if id == 49 {
          if let Some(result) = v.get("result") {
            let diags = result
              .get("items")
              .and_then(|d| d.as_array())
              .cloned()
              .unwrap_or_default();

            let path_str = editor.editor_state.open_file.clone();
            println!("NEW DIAGNOSTICS FOR URI: {}", path_str);

            let mut points = vec![];
            for diag in &diags {
              if let Some(range) = diag.get("range")
                && let Some(message) = diag.get("message").and_then(|m| m.as_str())
                && let Some(severity) = diag.get("severity").and_then(|s| s.as_u64())
              {
                if let Some(line) = range
                  .get("start")
                  .and_then(|e| e.get("line"))
                  .and_then(|l| l.as_f64())
                  && let Some(start) = range
                    .get("start")
                    .and_then(|e| e.get("character"))
                    .and_then(|c| c.as_f64())
                  && let Some(end) = range
                    .get("end")
                    .and_then(|e| e.get("character"))
                    .and_then(|c| c.as_f64())
                {
                  points.push(DiagnosticData {
                    message: message.to_string(),
                    severity: severity as u32,
                    line: line as f32 + 1.0,
                    range: (start as f32, end as f32),
                  });
                }
              }
            }

            editor.editor_state.canvas.diagnostics = Some(points.clone());
            editor.editor_state.canvas.redraw();

            editor
              .editor_state
              .diagnostics
              .insert(path_str.clone(), points);
          } else {
            if let Some(lsp) = &editor.lsp_server {
              let lsp_serv = lsp.clone();
              let path = editor.editor_state.open_file.clone();
              return Task::perform(
                async move {
                  let mut lsp_server = lsp_serv.lock().await;

                  let diagnostics_data = json!({
                    "jsonrpc": "2.0",
                    "id": 49,
                    "method": "textDocument/diagnostic",
                    "params": {
                      "textDocument": {
                        "uri": format!("file:///{}", path.replace("\\", "/"))
                      }
                    }
                  });

                  lsp_server.send(&diagnostics_data).await;
                },
                |_| Message::None(),
              );
            }
          }
        }
      } else if let Some(params) = v.get("params") {
        if let Some(uri) = params.get("uri").and_then(|u| u.as_str()) {
          fn uri_to_path(uri: &str) -> Option<PathBuf> {
            use url::Url;

            let url = Url::parse(uri).ok()?;
            url.to_file_path().ok()
          }

          let diags = params
            .get("diagnostics")
            .and_then(|d| d.as_array())
            .cloned()
            .unwrap_or_default();

          let path = uri_to_path(uri);
          if let Some(p) = path {
            if let Some(rest) = p.to_str().unwrap().to_string().strip_prefix("c:\\") {
              let path_str = format!("C:\\{rest}");
              println!("STREAM DIAGNOSTIC FOR URI: {}", path_str);

              let mut points = vec![];
              for diag in &diags {
                if let Some(range) = diag.get("range")
                  && let Some(message) = diag.get("message").and_then(|m| m.as_str())
                  && let Some(severity) = diag.get("severity").and_then(|s| s.as_u64())
                {
                  if let Some(line) = range
                    .get("start")
                    .and_then(|e| e.get("line"))
                    .and_then(|l| l.as_f64())
                    && let Some(start) = range
                      .get("start")
                      .and_then(|e| e.get("character"))
                      .and_then(|c| c.as_f64())
                    && let Some(end) = range
                      .get("end")
                      .and_then(|e| e.get("character"))
                      .and_then(|c| c.as_f64())
                  {
                    points.push(DiagnosticData {
                      message: message.to_string(),
                      severity: severity as u32,
                      line: line as f32 + 1.0,
                      range: (start as f32, end as f32),
                    });
                  }
                }
              }

              if editor.editor_state.open_file == path_str {
                editor.editor_state.canvas.diagnostics = Some(points.clone());
                editor.editor_state.canvas.redraw();
              }

              editor
                .editor_state
                .diagnostics
                .insert(path_str.clone(), points);
            }
          }
        }
      } else {
        println!("VALUE: {:#?}", v);
      }

      widget::selector::find("hover-container")
        .and_then(|f| Task::perform(async move { f.visible_bounds() }, |r| r))
        .map(Message::HoverMarkdownBounds)
    }

    Message::HoverMarkdownBounds(bounds) => {
      if let Some(b) = bounds
        && let Some(hover_data) = &editor.editor_state.hover_data
        && let Some(scroll_offset) = editor.editor_state.scroll_offset
      {
        let line_height = LINE_HEIGHT_PX;
        editor.editor_state.hover_markdown_bounds = b;

        fn clamp_to_view(v: f32, max: f32, w: f32) -> f32 {
          v.clamp(0.0, (max - w).max(0.0))
        }

        let pos = hover_data.point;
        let editor_bounds = editor.editor_state.bounds;

        let x = clamp_to_view(pos.x - scroll_offset.x, editor_bounds.width, b.width);

        let mut anchor_y = pos.y - scroll_offset.y;
        anchor_y = anchor_y.clamp(0.0, editor_bounds.height);

        let space_below = editor_bounds.height - anchor_y;
        let space_above = anchor_y;

        let show_below = space_below >= b.height || space_below >= space_above;
        let hover_line_idx = (anchor_y / line_height).floor().max(0.0);
        let padding = 0.0;

        let below_top = (hover_line_idx + 1.0) * line_height + padding;
        let above_top = hover_line_idx * line_height - padding - b.height;

        let fits_below = below_top >= 0.0 && (below_top + b.height) <= editor_bounds.height;
        let fits_above = above_top >= 0.0 && (above_top + b.height) <= editor_bounds.height;

        let chosen_top = if show_below {
          if fits_below {
            below_top
          } else if fits_above {
            above_top
          } else {
            clamp_to_view(below_top, editor_bounds.height, b.height)
          }
        } else {
          if fits_above {
            above_top
          } else if fits_below {
            below_top
          } else {
            clamp_to_view(above_top, editor_bounds.height, b.height)
          }
        };

        editor.editor_state.hover_markdown_point = Point::new(x, chosen_top);
      }

      Task::none()
    }

    Message::SetLspServer(server) => {
      use tokio_stream::StreamExt;

      fn diagnostics_stream(
        tx: broadcast::Sender<serde_json::Value>,
      ) -> impl Stream<Item = serde_json::Value> {
        BroadcastStream::new(tx.subscribe()).filter_map(|res| res.ok())
      }

      let tx = server.tx.clone();
      editor.lsp_server = Some(Arc::new(Mutex::new(server)));

      Task::stream(diagnostics_stream(tx)).map(Message::LspMessage)
    }

    Message::SetFolder(folder) => {
      editor.editor_state.creation_state.folder = folder.path.clone();
      editor.folder = folder.clone();
      editor.editor_state.open_file = String::new();
      editor.content = Content::new();

      editor.editor_state.tabs = Vec::new();
      editor.editor_state.file_open = false;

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
        Task::perform(
          async move {
            let mut server = lsp::LspServer::start().await.expect("LSP ERR");
            let initialize = json!({
              "jsonrpc": "2.0",
              "id": 1,
              "method": "initialize",
              "params": {
                "rootUri": format!("file://{}", folder.path.clone().replace("\\", "/")),
                "initializationOptions": {
                  "cargo": {
                    "allFeatures": false,
                    "loadOutDirsFromCheck": false,
                    "runBuildScripts": false
                  },
                  "procMacro": { "enable": false },
                  "checkOnSave": true,
                  "diagnostics": {
                    "experimental": {
                      "enable": true
                    }
                  },
                  "completion": {
                    "addCallArgumentSnippets": true,
                    "fullFunctionSignatures": true,
                    "autoimport": { "enable": true }
                  },
                  "linkedProjects": [
                    format!("{}\\Cargo.toml", folder.path.clone())
                  ]
                },
                "capabilities": {
                  "textDocumentSync": 1,
                  "completionProvider": {
                    "resolveProvider": true,
                    "triggerCharacters": [".", ":"]
                  },
                  "textDocument": {
                    "diagnostic": { "dynamicRegistration": true },
                    "publishDiagnostics": {
                      "relatedInformation": true
                    },
                    "hover": {
                      "contentFormat": ["markdown", "plaintext"]
                    },
                    "completion": {
                      "dynamicRegistration": true,
                      "contextSupport": true,
                      "completionItem": {
                        "snippetSupport": true,
                        "commitCharactersSupport": true,
                        "documentationFormat": ["markdown", "plaintext"],
                        "deprecatedSupport": true,
                        "preselectSupport": true,
                        "tagSupport": { "valueSet": [1] },
                        "insertReplaceSupport": true,
                        "resolveSupport": { "properties": ["documentation", "detail", "additionalTextEdits"] },
                        "insertTextModeSupport": { "valueSet": [1, 2] }
                      },
                      "insertTextMode": 2
                    }
                  }
                }
              }
            });

            let initialized = json!({
                "jsonrpc": "2.0",
                "method": "initialized",
                "params": {}
            });

            server.send(&initialize).await;
            server.send(&initialized).await;

            server
          },
          |server| Message::SetLspServer(server),
        ),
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

    Message::LspHover(timestamp, point) => {
      let mut task = Task::none();

      // if timestamp == editor.editor_state.last_mouse_move {
      let line_index = (point.y / LINE_HEIGHT_PX).floor() as u32;
      let col_index = (point.x / (EDITOR_FONT_SIZE * 0.6)).round() as u32;

      if let Some(hover_data) = &editor.editor_state.hover_data {
        if (hover_data.line == line_index)
          && (hover_data.range.0 <= col_index && col_index <= hover_data.range.1)
        {
          return task;
        }
      }

      let line_content = editor.content.line(line_index as usize);

      if (col_index as usize) <= line_content.and_then(|c| Some(c.text.len())).unwrap_or(0) {
        let data = json!({
          "jsonrpc": "2.0",
          "method": "textDocument/hover",
          "id": 42,
          "params": {
            "position": {
              "line": line_index,
              "character": col_index
            },
            "textDocument": {
              "uri": format!("file:///{}", editor.editor_state.open_file.clone().replace("\\", "/")),
            }
          }
        });

        if let Some(server) = &editor.lsp_server {
          let lsp_server = server.clone();

          task = Task::perform(
            async move {
              let mut server = lsp_server.lock().await;
              server.send(&data).await;
            },
            |_| Message::None(),
          );
        }
      }
      // } else {
      editor.editor_state.hover_markdown_hovered = false;
      editor.editor_state.hover_data = None;
      editor.editor_state.canvas.set_hover_data(None);
      editor.editor_state.canvas.redraw();
      // }

      task
    }

    Message::EditContent(action) => {
      let cloned_action = action.clone();
      let mut is_focus = true;

      let mut tasks = vec![];

      match action {
        TextEditor::Action::UpdateEngine(msg) => {
          if let Some(engine) = editor.editor_state.engine.as_mut() {
            match engine {
              EngineWrapper::Vim(v) => match msg {
                EngineMessage::UpdateMode(mode) => {
                  v.mode = mode;
                }
              },
            }
          }
        }

        TextEditor::Action::Mouse(point) => {
          editor.editor_state.mouse_pos = point;
          editor.editor_state.last_mouse_move = Instant::now();

          let timestamp = editor.editor_state.last_mouse_move;

          return Task::perform(
            async move {
              // tokio::time::sleep(std::time::Duration::from_millis(30)).await;
              timestamp
            },
            move |ts| Message::LspHover(ts, point),
          );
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
          let mut completion = false;
          let mut trigger: Option<String> = None;

          match edit {
            TextEditor::Edit::Insert(c) => {
              editor.content.perform(cloned_action);
              completion = true;

              fn matching_bracket(c: char) -> Option<char> {
                match c {
                  '{' => Some('}'),
                  '(' => Some(')'),
                  '[' => Some(']'),
                  '"' => Some('"'),
                  '\'' => Some('\''),
                  '`' => Some('`'),
                  _ => None,
                }
              }

              if let Some(close) = matching_bracket(c) {
                editor
                  .content
                  .perform(TextEditor::Action::Edit(TextEditor::Edit::Insert(close)));

                editor
                  .content
                  .perform(TextEditor::Action::Move(Motion::Left));
              } else {
                if c == ':' || c == '.' {
                  editor.editor_state.completion_text = String::new();
                  trigger = Some(c.to_string());
                } else {
                  editor.editor_state.completion_text += &c.to_string();
                }
              }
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
              completion = true;
              editor.editor_state.completion_text.pop();
            }

            _ => {
              editor.content.perform(cloned_action);
            }
          }

          editor.editor_state.canvas.lines = editor.get_content_lines();
          editor.editor_state.canvas.redraw();

          if let Some(lsp) = &editor.lsp_server {
            let path = editor.editor_state.open_file.clone();
            let file_content = editor.content.text();

            if let Some(TreeChild::File {
              content,
              version,
              unsaved,
              ..
            }) = editor.folder.tree.get_mut(&path)
            {
              let new_version = *version + 1;
              *version = new_version;
              *unsaved = true;
              *content = file_content.clone();

              let lsp_clone = lsp.clone();
              let (line, col) = editor.content.cursor_position();

              fn to_utf16_col(line_text: &str, col_chars: usize) -> u32 {
                line_text
                  .chars()
                  .take(col_chars)
                  .map(|c| c.len_utf16() as u32)
                  .sum()
              }

              let line_content = editor.content.line(line);
              let character_col = to_utf16_col(&line_content.unwrap().text, col);
              let completion_text = editor.editor_state.completion_text.clone();

              println!("VERSION: {new_version} | CONTENT: {file_content}");

              tasks.push(Task::perform(
                async move {
                  let mut lsp_server = lsp_clone.lock().await;
                  let data = json!({
                    "jsonrpc": "2.0",
                    "method": "textDocument/didChange",
                    "params": {
                      "textDocument": {
                        "uri": format!("file:///{}", path.replace("\\", "/")),
                        "version": new_version
                      },
                      "contentChanges": [
                        { "text": file_content }
                      ]
                    }
                  });

                  lsp_server.send(&data).await;

                  let diagnostics_data = json!({
                    "jsonrpc": "2.0",
                    "id": 49,
                    "method": "textDocument/diagnostic",
                    "params": {
                      "textDocument": {
                        "uri": format!("file:///{}", path.replace("\\", "/"))
                      }
                    }
                  });

                  lsp_server.send(&diagnostics_data).await;

                  if completion_text.len() > 0 || trigger.is_some() {
                    tokio::time::sleep(tokio::time::Duration::from_millis(50)).await;
                    println!("CHAR: {} COL: {}", completion_text, character_col);
                    println!("TRIGGER: {:#?}", trigger);

                    let context = if let Some(t) = trigger {
                      json!({
                        "triggerKind": 2,
                        "triggerCharacter": t
                      })
                    } else {
                      json!({
                        "triggerKind": 1
                      })
                    };

                    let data = json!({
                      "jsonrpc": "2.0",
                      "id": 43,
                      "method": "textDocument/completion",
                      "params": {
                        "textDocument": {
                          "uri": format!("file:///{}", path.replace("\\", "/")),
                        },
                        "position": {
                          "line": line,
                          "character": character_col
                        },
                        "context": context
                      }
                    });

                    lsp_server.send(&data).await;
                  }
                },
                |_| Message::None(),
              ));
            }

            if completion {
              let (line, col) = editor.content.cursor_position();

              if let Some(scroll_offset) = editor.editor_state.scroll_offset {
                let cursor_x = col as f32 * 10.0;
                let cursor_y = line as f32 * LINE_HEIGHT_PX;

                let custom_pos = Point::new(cursor_x - scroll_offset.x, cursor_y - scroll_offset.y);

                editor.editor_state.completion_point = custom_pos;
              }
            }
          }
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
      //       editor.editor_state.canvas.focused_bracket = brack;
      //       editor.editor_state.canvas.redraw();
      //     }
      //   }
      // } else {
      //   editor.focused_bracket = None;
      // }

      if is_focus {
        editor.editor_state.update_focused(line as i32);
        editor.editor_state.update_col(col as i32);

        editor.editor_state.canvas.focused_line = Some(line as f32);
        editor.editor_state.canvas.redraw();
      }

      Task::batch(tasks)
    }

    Message::None() => Task::none(),
  }
}
