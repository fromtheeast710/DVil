use iced::wgpu::naga::FastHashMap;

#[derive(Debug, Clone)]
pub enum Edit {
  Insert(String),
  Delete,
  Move(Move),
}

#[derive(Debug, Clone)]
pub enum Move {
  Up(usize),
  Down(usize),
  Left(usize),
  Right(usize),
}

pub enum Act {}

pub struct Command {
  _cmd: FastHashMap<Vec<String>, Act>,
}
