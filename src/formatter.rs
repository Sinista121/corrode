use crate::langs::rust;
//use crate::langs::typescript;

pub async fn format_code(extension: String, path: String) -> bool {
  println!("[FORMATTER]: Started | Language: {extension} | Path: {path}");

  match extension.as_str() {
    //"ts" => typescript::format(path).await,
    "rs" => rust::format(path).await,
    _ => {}
  }

  true
}
