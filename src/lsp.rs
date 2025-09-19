use std::{fmt::Error, sync::Arc};

use crate::langs::rust;
// use crate::langs::typescript;
use iced::futures;
use serde_json::Value;
use tokio::{
  io::{AsyncBufReadExt, AsyncRead, AsyncReadExt, AsyncWriteExt, BufReader},
  process::{ChildStdin, ChildStdout},
  sync::{
    Mutex, broadcast,
    mpsc::{self, Receiver},
  },
};
use tokio_stream::StreamExt;
use tokio_stream::{
  Stream,
  wrappers::{BroadcastStream, ReceiverStream},
};

#[derive(Clone, Debug)]
pub struct LspServer {
  stdin: Arc<Mutex<ChildStdin>>,
  // stdout: Arc<Mutex<ChildStdout>>,
  pub tx: broadcast::Sender<Value>,
}

pub async fn read_lsp_response(reader: &mut BufReader<impl AsyncReadExt + Unpin>) -> Option<Value> {
  let mut line = String::new();
  let mut content_length = None;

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

impl LspServer {
  pub async fn start() -> Result<Self, Error> {
    println!("[LSP]: Server Initialized | Language: rust");

    let (stdin, stdout) = rust::server().await;
    let (ttx, _rx) = broadcast::channel(32);

    let mut reader = BufReader::new(stdout);

    tokio::spawn({
      let tx = ttx.clone();

      async move {
        println!("READER SPAWNED");

        loop {
          match read_lsp_response(&mut reader).await {
            Some(msg) => {
              let _ = tx.send(msg);
            }
            None => {
              // EOF or read error, you can either break or sleep and retry
              tokio::time::sleep(std::time::Duration::from_millis(10)).await;
            }
          }
        }
      }
    });

    Ok(Self {
      stdin: Arc::new(Mutex::new(stdin)),
      // stdout: Arc::new(Mutex::new()),
      tx: ttx,
    })
  }

  // pub fn read(&mut self) {
  //   println!("READER RAN!");

  //   tokio::spawn({
  //     let tx = self.tx.clone();
  //     let stdout = self.stdout.clone();
  //     async move {
  //       println!("READER SPAWNED");
  //       let mut stdout_mutex = stdout.lock().await;
  //       let mut reader = BufReader::new(&mut *stdout_mutex);

  //       loop {
  //         match read_lsp_response(&mut reader).await {
  //           Some(msg) => {
  //             println!("Got LSP msg: {:?}", msg);
  //             let _ = tx.send(msg);
  //           }
  //           None => {
  //             // EOF or read error, you can either break or sleep and retry
  //             tokio::time::sleep(std::time::Duration::from_millis(10)).await;
  //           }
  //         }
  //       }
  //     }
  //   });
  // }

  pub async fn send(&mut self, message: &Value) {
    let message_text = message.to_string();
    // println!("INIT MSG: {}", message_text);

    let lsp_message = format!(
      "Content-Length: {}\r\n\r\n{}",
      message_text.len(),
      message_text
    );

    self
      .stdin
      .lock()
      .await
      .write_all(lsp_message.as_bytes())
      .await
      .expect("Failed to write message to LSP stdin");
  }

  pub fn diagnostics_stream(&self) -> impl Stream<Item = Value> {
    BroadcastStream::new(self.tx.subscribe()).filter_map(|res| res.ok())
  }
}

// pub async fn send_lsp_message(stdin: &mut ChildStdin, message: &Value) {
//   let message_text = message.to_string();
//   let lsp_message = format!(
//     "Content-Length: {}\r\n\r\n{}",
//     message_text.len(),
//     message_text
//   );

//   stdin
//     .write_all(lsp_message.as_bytes())
//     .await
//     .expect("Failed to write message to LSP stdin");
// }

// pub async fn read_lsp_response(reader: &mut BufReader<impl AsyncReadExt + Unpin>) -> Option<Value> {
//   let mut line = String::new();
//   let mut content_length = None;

//   println!("READING SIR");

//   loop {
//     line.clear();
//     let bytes_read = reader.read_line(&mut line).await.ok()?;
//     if bytes_read == 0 {
//       return None;
//     }

//     if line == "\r\n" {
//       break;
//     }

//     if line.to_ascii_lowercase().starts_with("content-length:") {
//       let len_str = line["Content-Length:".len()..].trim();
//       content_length = Some(len_str.parse::<usize>().ok()?);
//     }
//   }

//   let len = content_length?;
//   let mut content_buf = vec![0; len];
//   reader.read_exact(&mut content_buf).await.ok()?;
//   serde_json::from_slice(&content_buf).ok()
// }

// pub async fn start_server(extension: String) -> bool {
//   println!("[LSP]: Server Initialized | Language: {extension}");

//   match extension.as_str() {
//     "ts" => typescript::server().await,
//     "rs" => rust::server().await,
//     _ => {}
//   }

//   true
// }
