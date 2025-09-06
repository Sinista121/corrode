#![no_std]

/// Full theme color set using RGBA floats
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

extern "C" {
  pub fn host_register_theme(name_ptr: *const u8, name_len: usize);
  pub fn host_apply_theme(colors_ptr: *const ThemeColors);
}

#[no_mangle]
pub extern "C" fn on_load() {}
