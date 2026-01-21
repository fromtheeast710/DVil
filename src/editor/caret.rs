use crate::core::command::{Edit, Move};
use crop::Rope;

#[derive(Debug, Clone)]
pub struct Caret {
  pub x: usize,
  pub y: usize,
}

impl Caret {
  pub fn new() -> Self {
    // TODO: remember previous position
    // TODO: start from 1 1
    Self { x: 0, y: 0 }
  }

  pub fn update(&mut self, content: &Rope, line_count: usize, act: &Edit) -> Self {
    match act {
      Edit::Delete => {
        // TODO: handle deleting at the begin of a line
        self.x = self.x.saturating_sub(1);
      }
      Edit::Insert(c) => {
        if c == "\n" {
          self.x = 1;
          self.y = self.y.saturating_add(1);
        } else {
          self.x = self.x.saturating_add(c.len());
        }
      }
      Edit::Move(m) => match m {
        Move::Left(n) => self.x = self.x.saturating_sub(*n),
        // TODO: subtract next/prev line len by 1
        Move::Down(n) => {
          self.x = self.x.min(content.line(self.y.saturating_add(1)).to_string().len());
          self.y = (self.y.saturating_add(*n)).min(line_count - 1);
        }
        Move::Up(n) => {
          self.x = self.x.min(content.line(self.y.saturating_sub(1)).to_string().len());
          self.y = (self.y.saturating_sub(*n)).min(line_count - 1);
        }
        // TODO: line chars count is not accurate
        Move::Right(n) => {
          self.x = self
            .x
            .saturating_add(*n)
            .min(content.line(self.y).to_string().len().saturating_sub(1))
        }
      },
    }

    Self {
      x: self.x,
      y: self.y,
    }
  }
}
