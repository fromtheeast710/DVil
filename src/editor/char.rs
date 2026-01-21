use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Char {
  pub width: f32,
  pub height: f32,
}

impl Char {
  pub fn new() -> Self {
    Self {
      width: 13.5,
      height: 18.5,
    }
  }
}
