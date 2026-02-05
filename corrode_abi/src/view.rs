#[repr(C)]
#[derive(Clone, Copy)]
pub struct Style {
  pub background: Color,
  pub border_color: Color,
  pub border_width: f32,
  pub border_radius: f32,
  pub padding: f32,
}

impl Style {
  pub const fn new() -> Self {
    Self {
      background: Color {
        r: 0.0,
        g: 0.0,
        b: 0.0,
        a: 0.0,
      },
      border_color: Color {
        r: 0.0,
        g: 0.0,
        b: 0.0,
        a: 0.0,
      },
      border_width: 0.0,
      border_radius: 0.0,
      padding: 0.0,
    }
  }

  pub fn background(mut self, color: Color) -> Self {
    self.background = color;
    self
  }

  pub fn border(mut self, color: Color, width: f32) -> Self {
    self.border_color = color;
    self.border_width = width;
    self
  }

  pub fn border_radius(mut self, radius: f32) -> Self {
    self.border_radius = radius;
    self
  }

  pub fn padding(mut self, padding: f32) -> Self {
    self.padding = padding;
    self
  }
}

#[repr(C)]
pub struct Widget {
  pub widget_type: i32, // 0=Container, 1=Text, 2=Button, 3=Image
  pub children_ptr: *const Widget,
  pub children_count: usize,
  pub layout_type: i32, // 0=Column, 1=Row
  pub spacing: f32,
  pub data_ptr: *const u8,
  pub data_len: usize,
  pub font_size: f32,
  pub text_color: Color,
  pub callback_id: i32,
  pub style: Style,
}

// ===== Builder API =====

pub struct Container {
  layout_type: i32,
  children: Vec<Widget>,
  spacing: f32,
  style: Style,
}

impl Container {
  pub fn column() -> Self {
    Self {
      layout_type: 0,
      children: Vec::new(),
      spacing: 0.0,
      style: Style::new(),
    }
  }

  pub fn row() -> Self {
    Self {
      layout_type: 1,
      children: Vec::new(),
      spacing: 0.0,
      style: Style::new(),
    }
  }

  pub fn spacing(mut self, spacing: f32) -> Self {
    self.spacing = spacing;
    self
  }

  pub fn style(mut self, style: Style) -> Self {
    self.style = style;
    self
  }

  pub fn push(mut self, widget: Widget) -> Self {
    self.children.push(widget);
    self
  }

  pub fn build(self) -> Widget {
    let children = self.children.into_boxed_slice();
    let ptr = children.as_ptr();
    let len = children.len();
    core::mem::forget(children);

    Widget {
      widget_type: 0,
      children_ptr: ptr,
      children_count: len,
      layout_type: self.layout_type,
      spacing: self.spacing,
      data_ptr: core::ptr::null(),
      data_len: 0,
      font_size: 0.0,
      text_color: Color::rgb(1.0, 1.0, 1.0),
      callback_id: -1,
      style: self.style,
    }
  }
}

pub struct Text {
  content: &'static str,
  size: f32,
  color: Color,
}

impl Text {
  pub fn new(content: &'static str) -> Self {
    Self {
      content,
      size: 14.0,
      color: Color::rgb(1.0, 1.0, 1.0),
    }
  }

  pub fn size(mut self, size: f32) -> Self {
    self.size = size;
    self
  }

  pub fn color(mut self, color: Color) -> Self {
    self.color = color;
    self
  }

  pub fn build(self) -> Widget {
    Widget {
      widget_type: 1,
      children_ptr: core::ptr::null(),
      children_count: 0,
      layout_type: 0,
      spacing: 0.0,
      data_ptr: self.content.as_ptr(),
      data_len: self.content.len(),
      font_size: self.size,
      text_color: self.color,
      callback_id: -1,
      style: Style::new(),
    }
  }
}

pub struct Button {
  label: &'static str,
  callback_id: i32,
  style: Style,
}

impl Button {
  pub fn new(label: &'static str) -> Self {
    Self {
      label,
      callback_id: -1,
      style: Style::new(),
    }
  }

  pub fn on_click(mut self, id: i32) -> Self {
    self.callback_id = id;
    self
  }

  pub fn style(mut self, style: Style) -> Self {
    self.style = style;
    self
  }

  pub fn build(self) -> Widget {
    Widget {
      widget_type: 2,
      children_ptr: core::ptr::null(),
      children_count: 0,
      layout_type: 0,
      spacing: 0.0,
      data_ptr: self.label.as_ptr(),
      data_len: self.label.len(),
      font_size: 14.0,
      text_color: Color::rgb(1.0, 1.0, 1.0),
      callback_id: self.callback_id,
      style: self.style,
    }
  }
}