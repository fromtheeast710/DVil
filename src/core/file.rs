use size::Size;
use std::{fs, path::PathBuf};

#[derive(Debug)]
pub struct File {
  pub line_count: usize,
  pub content: String,
  pub size: Size,
  pub path: PathBuf,
}

impl File {
  pub fn new(file_name: String) -> Option<Self> {
    // TODO: full path
    let path = PathBuf::from(file_name);
    let metadata = fs::metadata(&path).ok()?;

    if metadata.is_dir() {
      return None;
    }

    let content = fs::read_to_string(&path).ok()?;
    let size = Size::from_bytes(metadata.len());
    let line_count = content.lines().count();

    Some(Self {
      content,
      size,
      path,
      line_count,
    })
  }
}
