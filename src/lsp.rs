use serde_json::Value;
use tokio::{
  io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader},
  process::ChildStdin,
};

use crate::langs::rust;
use crate::langs::typescript;

pub async fn send_lsp_message(stdin: &mut ChildStdin, message: &Value) {
  let message_text = message.to_string();
  let lsp_message = format!(
    "Content-Length: {}\r\n\r\n{}",
    message_text.len(),
    message_text
  );

  stdin
    .write_all(lsp_message.as_bytes())
    .await
    .expect("Failed to write message to LSP stdin");
}

pub async fn read_lsp_response(reader: &mut BufReader<impl AsyncReadExt + Unpin>) -> Option<Value> {
  let mut line = String::new();
  let mut content_length = None;

  println!("READING SIR");

  loop {
    line.clear();
    let bytes_read = reader.read_line(&mut line).await.ok()?;
    if bytes_read == 0 {
      return None;
    }

    if line == "\r\n" {
      break;
    }

    if line.to_ascii_lowercase().starts_with("content-length:") {
      let len_str = line["Content-Length:".len()..].trim();
      content_length = Some(len_str.parse::<usize>().ok()?);
    }
  }

  let len = content_length?;
  let mut content_buf = vec![0; len];
  reader.read_exact(&mut content_buf).await.ok()?;
  serde_json::from_slice(&content_buf).ok()
}

pub async fn start_server(extension: String) -> bool {
  println!("[LSP]: Server Initialized | Language: {extension}");

  match extension.as_str() {
    "ts" => typescript::server().await,
    "rs" => rust::server().await,
    _ => {}
  }

  true
}
