use std::{
  fmt::Error,
  hash::{Hash, Hasher},
  io::{Read, Write},
  sync::{Arc, Mutex},
  thread,
  time::Duration,
};

use conpty::{Process, io::PipeReader};
use iced::{
  Subscription,
  advanced::subscription::{self, Recipe},
  futures::{SinkExt, Stream, StreamExt, stream::BoxStream},
  stream::{self, try_channel},
  task::Handle,
};

use futures_channel::mpsc::Sender as FSender;
use iced::task::{Straw, sipper};
use tokio::io::AsyncReadExt;
use tokio::sync::mpsc::{Receiver, Sender, channel};

use iced::Color;
use vte::{Params, Parser, Perform};

use ansi_parser::AnsiSequence;
use ansi_parser::{AnsiParser as Ansi, Output};

use crate::message::Message;

#[derive(Debug, Clone)]
struct StyledSegment {
  text: String,
  color: Color,
}

struct AnsiParser {
  current_color: Color,
  buffer: Vec<StyledSegment>,
  lines: Vec<Vec<StyledSegment>>,
}

impl Perform for AnsiParser {
  fn print(&mut self, c: char) {
    println!("[CHAR]: {c}");
    if let Some(last) = self.buffer.last_mut() {
      if last.color == self.current_color {
        last.text.push(c);
        return;
      }
    }

    self.buffer.push(StyledSegment {
      text: c.to_string(),
      color: self.current_color,
    });
  }

  fn execute(&mut self, byte: u8) {
    match byte {
      b'\n' | b'\r' => {
        println!("BYTE: [{}]", byte);
        let line = self.buffer.clone();
        self.lines.push(line);

        self.buffer.clear();
      }

      _ => {
        println!("BYTE: {}", byte);
      }
    }
  }

  fn csi_dispatch(
    &mut self,
    params: &vte::Params,
    _intermediates: &[u8],
    _ignore: bool,
    action: char,
  ) {
    if action == 'm' {
      for param in params.iter().flat_map(|p| p.iter()) {
        match param {
          0 => self.current_color = Color::WHITE, // reset
          31 => self.current_color = Color::from_rgb(1.0, 0.0, 0.0), // red
          32 => self.current_color = Color::from_rgb(0.0, 1.0, 0.0), // green
          34 => self.current_color = Color::from_rgb(0.0, 0.0, 1.0), // blue
          _ => {}
        }
      }
    }
  }

  fn hook(&mut self, params: &Params, intermediates: &[u8], ignore: bool, c: char) {
    println!(
      "[hook] params={:?}, intermediates={:?}, ignore={:?}, char={:?}",
      params, intermediates, ignore, c
    );
  }

  fn put(&mut self, byte: u8) {
    println!("[put] {:02x}", byte);
  }

  fn unhook(&mut self) {
    println!("[unhook]");
  }
}

#[derive(Clone)]
pub struct History {
  pub path: String,
  pub command: String,
  pub lines: Vec<String>,
}

pub struct Terminal {
  input: Option<conpty::io::PipeWriter>,
  pub process: Arc<Mutex<Option<Process>>>,
  pub path: String,
  pub history: Vec<History>,
  pub task_handle: Option<Handle>,
}

pub struct TerminalSubscription {
  // pub process: Arc<Mutex<Option<Process>>>,
  pub process: Process,
}

impl subscription::Recipe for TerminalSubscription {
  type Output = Message;

  fn hash(&self, state: &mut subscription::Hasher) {
    123.hash(state);
  }

  fn stream(
    self: Box<Self>,
    _input: subscription::EventStream,
  ) -> BoxStream<'static, Self::Output> {
    Box::pin(Terminal::streamy(self.process))
  }
}

impl Terminal {
  pub fn new() -> Self {
    let default_path = String::from("C:\\");

    Self {
      input: None,
      process: Arc::new(Mutex::new(None)),
      path: default_path.clone(),
      task_handle: None,
      history: vec![History {
        command: String::new(),
        path: default_path,
        lines: vec![],
      }],
    }
  }

  pub fn activate(&mut self, sender: Sender<String>) {
    println!("ACTIVATING CUSTOM TERMINAL!");

    let mut p = conpty::spawn("powershell -NoLogo -NoProfile").unwrap();
    println!("Process PID={:?}", p.pid());

    self.input = Some(p.input().unwrap());
    self.process = Arc::new(Mutex::new(Some(p)));

    self.write(&format!("cd {}", self.path), false);
  }

  pub fn stream2(handle: Arc<Mutex<Option<Process>>>) -> impl Straw<(), Message, Error> {
    sipper(async move |mut sender| {
      println!("THREAD SPAWNED");

      std::thread::spawn(move || {
        println!("INNER THREADEO!");

        let mut buf = vec![0; 1000];

        if let Some(mut process) = handle.lock().unwrap().take() {
          println!("YO YO HONI SINGA");
          let mut output = process.output().unwrap();

          loop {
            match output.read(&mut buf) {
              Ok(n) if n > 0 => {
                let text = String::from_utf8_lossy(&buf[..n]).to_string();
                let result = cansi::v3::categorise_text(&text);

                for item in result {
                  for line in item.text.split('\n') {
                    if !line.is_empty() && !text.contains("echo") && !text.contains(">>") {
                      // send across channel
                      // let _ = sender.send(Message::UpdateTerminalLines(line.to_string()));
                    }
                  }
                }
              }
              Ok(_) => {}
              Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(std::time::Duration::from_millis(10));
              }
              Err(e) => {
                println!("CLOSE {e}");
                break;
              }
            }
          }
        }

        println!("CLOSING INSIDE THREAD");
      });

      Ok(())
    })
  }

  pub fn streamy(mut process: Process) -> impl Straw<(), Message, Error> {
    sipper(async move |mut sender| {
      println!("THREAD SPAWNED");

      let mut output = process.output().unwrap();
      let mut buf = vec![0; 1000];

      loop {
        match output.read(&mut buf) {
          Ok(n) if n > 0 => {
            let bytes = &buf[..n];
            let text = String::from_utf8_lossy(bytes).to_string();

            let result = cansi::v3::categorise_text(&text);

            for item in result {
              println!("OUTTY: {}", item.text);
              let lines = item.text.split("\n");
              for line in lines {
                if line.len() > 0 {
                  if !text.contains("echo") && !text.contains(">>") {
                    // let _ = sender
                      // .send(Message::UpdateTerminalLines(line.to_string()))
                      // .await;
                  }
                }
              }
            }
          }
          Ok(_) => {}
          Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
            thread::sleep(Duration::from_millis(10));
          }
          Err(e) => {
            println!("CLOSE {}", e);
            break;
          }
        }
      }

      println!("CLOSEING THREAD");

      Ok(())
    })
  }

  pub fn stream(mut process: Process) -> impl Straw<(), String, Error> {
    sipper(async move |mut sender| {
      println!("THREAD SPAWNED");

      let mut parser = Parser::new();
      let mut performer = AnsiParser {
        current_color: Color::WHITE,
        buffer: vec![],
        lines: vec![],
      };

      let mut output = process.output().unwrap();
      let mut buf = vec![0; 1000];

      loop {
        match output.read(&mut buf) {
          Ok(n) if n > 0 => {
            let bytes = &buf[..n];
            let text = String::from_utf8_lossy(bytes).to_string();

            // parser.advance(&mut performer, bytes);

            // let parsed: Vec<Output> = text.ansi_parse().collect();
            // println!("PARSED: {:#?}", parsed);

            let result = cansi::v3::categorise_text(&text);
            println!("CANSI: {:#?}", result);

            for item in result {
              println!("OUTTY: {}", item.text);
              let lines = item.text.split("\n");
              for line in lines {
                if line.len() > 0 {
                  if !text.contains("echo") && !text.contains(">>") {
                    let _ = sender.send(line.to_string()).await;
                  }
                }
              }
            }

            // if let Some(last_text) = performer.lines.pop() {
            //   if last_text.len() > 0 {
            //     let t = last_text[0].text.clone();
            //     println!("OUTTY: {}", t);
            //     // println!("OUTTY2: {}", text);

            //     if !t.starts_with("PS") && !t.starts_with(">>") {
            //       let _ = sender.send(t.trim().to_string()).await;
            //     }
            //   }
            // }
          }
          Ok(_) => {}
          Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
            thread::sleep(Duration::from_millis(10));
          }
          Err(e) => {
            println!("CLOSE {}", e);
            break;
          }
        }
      }

      println!("CLOSEING THREAD");

      Ok(())
    })
  }

  pub fn write(&mut self, command: &str, code: bool) {
    println!("WROTING: {command}");

    if let Some(stdin) = self.input.as_mut() {
      if code {
        let _ = stdin.write_all(format!("{}; echo __DONE__\r\n", command).as_bytes());
      } else {
        let _ = stdin.write_all(format!("{}\r\n", command).as_bytes());
      }
    }
  }
}


//WATCHER SIPPER EXAMPLE
      // fn watcher_fn(path: String) -> impl Straw<(), notify::Event, std::fmt::Error> {
      //   sipper(async move |mut sender| {
      //     let (tx, rx) = tokio::sync::mpsc::channel(100);

      //     let mut watcher = RecommendedWatcher::new(
      //       move |res| {
      //         let _ = tx.try_send(res);
      //       },
      //       notify::Config::default(),
      //     )
      //     .expect("Watcher failed");

      //     watcher
      //       .watch(std::path::Path::new(&path), RecursiveMode::Recursive)
      //       .unwrap();

      //     let mut stream = tokio_stream::wrappers::ReceiverStream::new(rx);
      //     while let Some(res) = stream.next().await {
      //       match res {
      //         Ok(event) => {
      //           let _ = sender.send(event).await;
      //         }
      //         Err(e) => println!("watch error: {:?}", e),
      //       }
      //     }

      //     Ok(())
      //   })
      // }

      // Task::sip(
      //   watcher_fn(folder.path.clone()),
      //   Message::WatcherInfo,
      //   Message::WatcherResult,
      // )