#![no_std]

// THEME
#[repr(C)]
pub struct ThemeColors {
  pub primary: [f32; 4],
  pub secondary: [f32; 4],
  pub dark: [f32; 4],
  pub surface: [f32; 4],
  pub scroller: [f32; 4],
  pub border: [f32; 4],
  pub background: [f32; 4],
  pub highlight: [f32; 4],
  pub indent_highlight: [f32; 4],
}

// LSP
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Platform {
  LinuxX64 = 0,
  LinuxArm64 = 1,
  MacosX64 = 2,
  MacosArm64 = 3,
  WindowsX64 = 4,
  WindowsArm64 = 5,
  Unknown = 255,
}

#[repr(C)]
pub struct LspLaunchConfig {
  pub language_ptr: *const u8,
  pub language_len: usize,
}

#[repr(C)]
pub struct LspMessage {
  pub server_id: i32,
  pub msg_ptr: *const u8,
  pub msg_len: usize,
}

#[repr(C)]
pub struct LspFileEvent {
  pub server_id: i32,
  pub uri_ptr: *const u8,
  pub uri_len: usize,
  pub version: i32,
  pub text_ptr: *const u8,
  pub text_len: usize,
}

// Visual Widgets
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Color {
  pub r: f32,
  pub g: f32,
  pub b: f32,
  pub a: f32,
}

impl Color {
  pub const fn rgb(r: f32, g: f32, b: f32) -> Self {
    Self { r, g, b, a: 1.0 }
  }

  pub const fn rgba(r: f32, g: f32, b: f32, a: f32) -> Self {
    Self { r, g, b, a }
  }
}

extern "C" {
  // === Theme APIs ===
  pub fn host_register_theme(name_ptr: *const u8, name_len: usize);
  pub fn host_apply_theme(colors_ptr: *const ThemeColors);

  // === LSP APIs ===
  pub fn host_start_lsp(config: *const LspLaunchConfig);
  pub fn host_send_lsp_message(msg: *const LspMessage);
  pub fn host_lsp_file_open(event: *const LspFileEvent);
  pub fn host_lsp_file_change(event: *const LspFileEvent);
  pub fn host_lsp_file_close(server_id: i32, uri_ptr: *const u8, uri_len: usize);
  pub fn host_stop_lsp(server_id: i32);

  pub fn host_get_platform() -> Platform;

  // === VIEW APIs ===
  pub fn host_file_content(content_ptr: *const u8, content_len: usize);
}

#[no_mangle]
pub extern "C" fn on_load() {}
