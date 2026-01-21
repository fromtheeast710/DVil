use iced::keyboard::{Key, Modifiers};

// TODO: store keybind in a hashmap
pub trait Keybind<Message> {
  fn keybind(&mut self, key: Key, mods: Modifiers) -> Option<Message>;
}
