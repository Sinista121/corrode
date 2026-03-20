use serde_json::json;
use std::process::Stdio;
use tokio::{
  io::BufReader,
  process::{ChildStdin, ChildStdout, Command},
};

// use crate::lsp::{read_lsp_response, send_lsp_message};

const SERVER_PATH: &str = "C:\\Users\\saaji\\Desktop\\corrode\\extension_examples\\rust-lsp\\platforms\\windows-x64\\rust-analyzer.exe";
const FORMATTER_PATH: &str = "C:\\Users\\saaji\\Downloads\\rustfmt.exe";

pub async fn server() -> (ChildStdin, ChildStdout) {
  let mut command = Command::new(SERVER_PATH);
  let mut child = command
    .stdin(Stdio::piped())
    .stdout(Stdio::piped())
    .spawn()
    .expect("CHILD ERROR!");

  println!("[LSP]: RUST server successfully started");

  let stdin = child.stdin.take().expect("Failed to open stdin");
  let stdout = child.stdout.take().expect("Failed to open stdout");

  (stdin, stdout)
}

// pub async fn server() -> (ChildStdout, ChildStdout) {
//   let mut command = Command::new(SERVER_PATH);
//   let result = command.stdin(Stdio::piped()).stdout(Stdio::piped()).spawn();

//   match result {
//     Ok(mut child) => {
//       println!("[LSP]: RUST server successfully started");

//       let mut stdin = child.stdin.take().expect("Failed to open stdin");
//       let stdout = child.stdout.take().expect("Failed to open stdout");
//       let mut reader = BufReader::new(stdout);

//       // 1. Initialize request
//       let initialize = json!({
//           "jsonrpc": "2.0",
//           "id": 1,
//           "method": "initialize",
//           "params": {
//             "initializationOptions": {
//               "linkedProjects": [
//                 "C:\\Users\\saaji\\Desktop\\rust-iced\\Cargo.toml"
//               ]
//             },
//             "capabilities": {
//               "textDocument": {
//                   "diagnostic": {
//                     "dynamicRegistration": true
//                   }
//                 }
//              }
//           }
//       });

//       send_lsp_message(&mut stdin, &initialize).await;

//       if let Some(response) = read_lsp_response(&mut reader).await {
//         // println!("[LSP Initialize Response]: {:?}", response.get("result"));
//       }

//       // 2. Send initialized notification
//       let initialized = json!({
//           "jsonrpc": "2.0",
//           "method": "initialized",
//           "params": {}
//       });

//       send_lsp_message(&mut stdin, &initialized).await;

//       // 3. Send didOpen with broken TS code
//       let did_open = json!({
//           "jsonrpc": "2.0",
//           "method": "textDocument/didOpen",
//           "params": {
//               "textDocument": {
//                   "uri": "file:///C:/Users/saaji/Desktop/project/index.ts",
//                   "languageId": "typescript",
//                   "version": 1,
//                   "text": "const x: string = 42;"
//               }
//           }
//       });

//       send_lsp_message(&mut stdin, &did_open).await;

//       // 4. Wait for publishDiagnostics
//       loop {
//         println!("LISTENING");

//         if let Some(msg) = read_lsp_response(&mut reader).await {
//           println!("Incoming Message: {:#?}", msg);

//           if msg.get("method") == Some(&json!("textDocument/publishDiagnostics")) {
//             if let Some(params) = msg.get("params") {
//               println!("\nDiagnostics received:");
//               if let Some(diagnostics) = params.get("diagnostics") {
//                 for diag in diagnostics.as_array().unwrap_or(&vec![]) {
//                   let message = diag.get("message").and_then(|m| m.as_str()).unwrap_or("");
//                   let severity = diag.get("severity").and_then(|s| s.as_u64()).unwrap_or(0);

//                   let range_json = json!({});
//                   let range = diag.get("range").unwrap_or(&range_json);

//                   println!("- Severity: {}, Message: {}", severity, message);
//                   println!("- Range: {:?}", range);
//                 }
//               }
//             }
//             break;
//           }
//         } else {
//           println!("No more messages (EOF)");
//           break;
//         }
//       }
//     }
//     Err(e) => {
//       eprintln!("[LSP]: Failed to start server: {}", e);
//     }
//   }
// }

pub async fn format(path: String) {
  let mut command = Command::new(FORMATTER_PATH);

  let result = command
    .arg(path)
    .stdin(Stdio::piped())
    .stdout(Stdio::piped())
    .spawn();

  println!("{:#?}", result);
}
