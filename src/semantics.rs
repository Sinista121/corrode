use std::collections::HashMap;
use std::path::{Path, PathBuf};
use tree_sitter::{Language, Node, Parser, Query, QueryCursor, Tree};

/// Represents a semantic chunk of code with metadata
#[derive(Debug, Clone)]
pub struct CodeChunk {
  pub content: String,
  pub chunk_type: ChunkType,
  pub name: String,
  pub file_path: PathBuf,
  pub start_line: usize,
  pub end_line: usize,
  pub language: String,
  pub dependencies: Vec<String>, // imports, includes
  pub references: Vec<String>,   // symbols this chunk references
  pub docstring: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ChunkType {
  Function,
  Class,
  Struct,
  Method,
  Interface,
  Trait,
  Enum,
  Type,
  Constant,
  Import,
  Module,
}

pub struct SemanticChunker {
  parsers: HashMap<String, Parser>,
  queries: HashMap<String, Query>,
}

use streaming_iterator::StreamingIterator;

impl SemanticChunker {
  pub fn new() -> Self {
    let mut chunker = SemanticChunker {
      parsers: HashMap::new(),
      queries: HashMap::new(),
    };

    // Initialize parsers for each language
    chunker.add_language("rust", tree_sitter_rust::LANGUAGE.into());
    chunker.add_language("python", tree_sitter_python::LANGUAGE.into());
    chunker.add_language("javascript", tree_sitter_javascript::LANGUAGE.into());
    chunker.add_language(
      "typescript",
      tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into(),
    );

    chunker
  }

  fn add_language(&mut self, name: &str, language: Language) {
    let mut parser = Parser::new();
    parser
      .set_language(&language)
      .expect("Error loading language");

    // Create query for extracting semantic nodes
    let query = Self::create_query_for_language(name, &language);

    self.parsers.insert(name.to_string(), parser);
    self.queries.insert(name.to_string(), query);
  }

  fn create_query_for_language(lang: &str, language: &Language) -> Query {
    println!("LANG INFO: {}", lang);

    let query_source = match lang {
      "rust" => {
        r#"
                (function_item
                  name: (identifier) @func.name) @function
                
                (struct_item
                  name: (type_identifier) @struct.name) @struct
                
                (enum_item
                  name: (type_identifier) @enum.name) @enum
                
                (trait_item
                  name: (type_identifier) @trait.name) @trait
                
                (impl_item
                  type: (type_identifier) @impl.name) @impl
                
                (use_declaration) @import
                
                (line_comment) @comment
                (block_comment) @comment
            "#
      }
      _ => "(ERROR) @error",
    };

    Query::new(language, query_source).expect("Error creating query")
  }

  /// Parse a file and extract semantic chunks
  pub fn chunk_file(&mut self, path: &Path, content: &str) -> Vec<CodeChunk> {
    let extension = path.extension().and_then(|e| e.to_str()).unwrap_or("");

    let language = match extension {
      "rs" => "rust",
      "py" => "python",
      "js" => "javascript",
      "ts" => "typescript",
      "jsx" => "javascript",
      "tsx" => "typescript",
      _ => return Vec::new(),
    };

    let parser = match self.parsers.get_mut(language) {
      Some(p) => p,
      None => return Vec::new(),
    };

    let tree = match parser.parse(content, None) {
      Some(t) => t,
      None => return Vec::new(),
    };

    self.extract_chunks(&tree, content, path, language)
  }

  fn extract_chunks(
    &self,
    tree: &Tree,
    source: &str,
    path: &Path,
    language: &str,
  ) -> Vec<CodeChunk> {
    let query = match self.queries.get(language) {
      Some(q) => q,
      None => return Vec::new(),
    };

    let mut cursor = QueryCursor::new();
    let source_bytes = source.as_bytes();

    // matches is now a StreamingIterator
    let mut matches = cursor.matches(query, tree.root_node(), source_bytes);
    let mut chunks = Vec::new();

    // Use while let instead of for loop
    while let Some(m) = matches.next() {
      for capture in m.captures {
        let node = capture.node;
        let capture_name = &query.capture_names()[capture.index as usize];

        if let Some(chunk) =
          self.create_chunk_from_node(node, source_bytes, path, language, capture_name)
        {
          chunks.push(chunk);
        }
      }
    }

    chunks
  }

  fn create_chunk_from_node(
    &self,
    node: Node,
    source: &[u8],
    path: &Path,
    language: &str,
    capture_name: &str,
  ) -> Option<CodeChunk> {
    let content = node.utf8_text(source).ok()?.to_string();
    let start_line = node.start_position().row + 1;
    let end_line = node.end_position().row + 1;

    let chunk_type = match capture_name {
      name if name.contains("function") => ChunkType::Function,
      name if name.contains("class") => ChunkType::Class,
      name if name.contains("struct") => ChunkType::Struct,
      name if name.contains("method") => ChunkType::Method,
      name if name.contains("trait") => ChunkType::Trait,
      name if name.contains("enum") => ChunkType::Enum,
      name if name.contains("interface") => ChunkType::Interface,
      name if name.contains("import") => ChunkType::Import,
      _ => return None,
    };

    // Extract the name from child nodes
    let name = Self::extract_name(&node, source).unwrap_or_else(|| "anonymous".to_string());

    // Extract dependencies (imports, uses)
    let dependencies = self.extract_dependencies(&node, source);

    // Extract references (function calls, type uses)
    let references = self.extract_references(&node, source);

    // Extract docstring if present
    let docstring = self.extract_docstring(&node, source, language);

    Some(CodeChunk {
      content,
      chunk_type,
      name,
      file_path: path.to_path_buf(),
      start_line,
      end_line,
      language: language.to_string(),
      dependencies,
      references,
      docstring,
    })
  }

  fn extract_name(node: &Node, source: &[u8]) -> Option<String> {
    // Look for identifier child nodes
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
      let kind = child.kind();
      if kind == "identifier" || kind == "type_identifier" || kind == "property_identifier" {
        return child.utf8_text(source).ok().map(|s| s.to_string());
      }
    }
    None
  }

  fn extract_dependencies(&self, node: &Node, source: &[u8]) -> Vec<String> {
    let mut deps = Vec::new();
    self.find_dependencies_recursive(node, source, &mut deps);
    deps
  }

  fn find_dependencies_recursive<'a>(
    &self,
    node: &'a Node<'a>,
    source: &[u8],
    deps: &mut Vec<String>,
  ) {
    let kind = node.kind();
    let mut cursor = node.walk();

    if kind.contains("import") || kind.contains("use") {
      if let Ok(text) = node.utf8_text(source) {
        deps.push(text.to_string());
      }
    }

    // Manually navigate the tree using the single mutable cursor
    // if cursor.goto_first_child() {
    //   loop {
    //     self.find_dependencies_recursive(node, source, deps, cursor);
    //     if !cursor.goto_next_sibling() {
    //       break;
    //     }
    //   }
    //   cursor.goto_parent(); // Crucial: move back up for the caller
    // }

    for child in node.children(&mut cursor) {
      self.find_dependencies_recursive(&child, source, deps);
    }
  }

  fn extract_references(&self, node: &Node, source: &[u8]) -> Vec<String> {
    let mut refs = Vec::new();
    let mut cursor = node.walk();

    // Find function calls, type references, etc.
    for child in node.children(&mut cursor) {
      let kind = child.kind();
      if kind == "call_expression" || kind == "type_identifier" {
        if let Ok(text) = child.utf8_text(source) {
          refs.push(text.to_string());
        }
      }
    }

    refs
  }

  fn extract_docstring(&self, node: &Node, source: &[u8], language: &str) -> Option<String> {
    match language {
      "python" => {
        // Look for string literal as first child
        if let Some(child) = node.child(0) {
          if child.kind() == "expression_statement" {
            if let Some(string_node) = child.child(0) {
              if string_node.kind() == "string" {
                return string_node.utf8_text(source).ok().map(|s| s.to_string());
              }
            }
          }
        }
      }
      "rust" | "javascript" | "typescript" => {
        // Look for comments before the node
        if let Some(prev) = node.prev_sibling() {
          if prev.kind().contains("comment") {
            return prev.utf8_text(source).ok().map(|s| s.to_string());
          }
        }
      }
      _ => {}
    }

    None
  }
}

/// Helper to organize chunks by type and create an index
pub struct ChunkIndex {
  pub chunks: Vec<CodeChunk>,
  pub by_type: HashMap<ChunkType, Vec<usize>>,
  pub by_name: HashMap<String, Vec<usize>>,
  pub by_file: HashMap<PathBuf, Vec<usize>>,
}

impl ChunkIndex {
  pub fn new(chunks: Vec<CodeChunk>) -> Self {
    let mut by_type: HashMap<ChunkType, Vec<usize>> = HashMap::new();
    let mut by_name: HashMap<String, Vec<usize>> = HashMap::new();
    let mut by_file: HashMap<PathBuf, Vec<usize>> = HashMap::new();

    for (idx, chunk) in chunks.iter().enumerate() {
      by_type
        .entry(chunk.chunk_type.clone())
        .or_default()
        .push(idx);

      by_name.entry(chunk.name.clone()).or_default().push(idx);

      by_file
        .entry(chunk.file_path.clone())
        .or_default()
        .push(idx);
    }

    ChunkIndex {
      chunks,
      by_type,
      by_name,
      by_file,
    }
  }

  /// Find chunks that reference a specific symbol
  pub fn find_references_to(&self, symbol: &str) -> Vec<&CodeChunk> {
    self
      .chunks
      .iter()
      .filter(|c| c.references.iter().any(|r| r.contains(symbol)))
      .collect()
  }

  /// Get all chunks from a file
  pub fn chunks_in_file(&self, path: &Path) -> Vec<&CodeChunk> {
    self
      .by_file
      .get(path)
      .map(|indices| indices.iter().map(|&i| &self.chunks[i]).collect())
      .unwrap_or_default()
  }

  /// Get chunks by type
  pub fn chunks_of_type(&self, chunk_type: ChunkType) -> Vec<&CodeChunk> {
    self
      .by_type
      .get(&chunk_type)
      .map(|indices| indices.iter().map(|&i| &self.chunks[i]).collect())
      .unwrap_or_default()
  }
}

// Example usage
#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn test_rust_chunking() {
    let mut chunker = SemanticChunker::new();

    let source = r#"
            use std::collections::HashMap;
            
            /// A simple struct
            pub struct MyStruct {
                value: i32,
            }
            
            impl MyStruct {
                pub fn new(value: i32) -> Self {
                    Self { value }
                }
                
                pub fn get_value(&self) -> i32 {
                    self.value
                }
            }
        "#;

    let path = Path::new("test.rs");
    let chunks = chunker.chunk_file(path, source);

    assert!(!chunks.is_empty());
    println!("Found {} chunks", chunks.len());

    for chunk in &chunks {
      println!(
        "{:?}: {} (lines {}-{})",
        chunk.chunk_type, chunk.name, chunk.start_line, chunk.end_line
      );
    }
  }
}
