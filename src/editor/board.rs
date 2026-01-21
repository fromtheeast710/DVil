use crop::{Rope, RopeBuilder};
use iced::{
  Event, Font,
  Length::Fill,
  Pixels, Point, Renderer, Size, Theme, font,
  keyboard::key::{Key, Named},
  widget::{
    canvas,
    canvas::{Frame, Program, Text},
    container,
  },
};
use iced_core::Element;

use crate::core::{
  command::{Edit, Move},
  keybind::Keybind,
};
use crate::editor::caret::Caret;
use crate::editor::char::Char;

#[derive(Debug, Clone)]
pub enum Message {
  Act(Edit),
}

#[derive(Debug, Clone)]
pub struct Board {
  content: Rope,
  caret: Caret,
  char: Char,
  lines: usize,
  // width: usize,
  // height: usize,
}

impl Board {
  pub fn new(content: &String, lines: usize, caret: Caret, char: Char) -> Self {
    // TODO: rope instead of string

    let mut rope = RopeBuilder::new();
    rope.append(content);

    Self {
      content: rope.build(),
      char,
      lines,
      caret,
    }
  }

  pub fn update(&mut self, msg: Option<Message>) {
    let caret_pos = if self.caret.y == 0 {
      self.caret.x
    } else {
      self.content.byte_of_line(self.caret.y) + self.caret.x - 1
    };

    match msg {
      Some(Message::Act(edit)) => {
        self.caret.update(&self.content, 99, &edit);

        match edit {
          Edit::Insert(s) => {
            if s == "\n" {
              self.content.insert(caret_pos, s)
            } else {
              self.content.insert(caret_pos, s);
            }
          }
          Edit::Delete => self.content.delete(caret_pos.saturating_sub(1)..caret_pos),
          Edit::Move(_) => (),
        }
      }
      None => (),
    }
  }

  pub fn view(&self) -> Element<'_, Message, Theme, Renderer> {
    container(
      canvas(Board::new(
        &self.content.to_string(),
        self.lines.clone(),
        self.caret.clone(),
        self.char.clone(),
      ))
      .width(Fill)
      .height(Fill),
    )
    .style(container::bordered_box)
    .into()
  }
}

impl Program<Message> for Board {
  type State = ();

  fn draw(
    &self,
    _state: &Self::State,
    renderer: &Renderer,
    theme: &Theme,
    bounds: iced::Rectangle,
    _cursor: iced_core::mouse::Cursor,
  ) -> Vec<iced::widget::canvas::Geometry<Renderer>> {
    let mut frame = Frame::new(renderer, bounds.size());

    // TODO: draw by word for highlighting
    for (i, l) in self.content.lines().enumerate() {
      if i == self.caret.y {
        for (j, c) in l.chars().enumerate() {
          if j == self.caret.x {
            frame.fill_rectangle(
              Point::new(
                j as f32 * self.char.width * 0.843,
                i as f32 * self.char.height,
              ),
              Size::new(self.char.width, self.char.height),
              theme.palette().text.scale_alpha(0.5),
            );
          }

          // TODO: scroll logic... again

          frame.fill_text(Text {
            content: c.to_string(),
            position: Point::new(
              // BUG: text and caret have to be manually aligned
              j as f32 * self.char.width * 0.843,
              i as f32 * self.char.height,
            ),
            color: theme.palette().text,
            font: Font {
              family: font::Family::Name("Fira Code"),
              ..Default::default()
            },
            size: Pixels::from(self.char.height),
            ..Default::default()
          });
        }
      } else {
        frame.fill_text(Text {
          content: l.to_string(),
          position: Point::new(0., i as f32 * self.char.height),
          color: theme.palette().text,
          size: Pixels::from(self.char.height),
          font: Font {
            family: font::Family::Name("Fira Code"),
            ..Default::default()
          },
          ..Default::default()
        });
      }
    }

    vec![frame.into_geometry()]
  }

  fn update(
    &self,
    _state: &mut Self::State,
    _event: &Event,
    _bounds: iced::Rectangle,
    _cursor: iced_core::mouse::Cursor,
  ) -> Option<canvas::Action<Message>> {
    None
  }
}

impl Keybind<Message> for Board {
  fn keybind(
    &mut self,
    key: iced::keyboard::Key,
    mods: iced::keyboard::Modifiers,
  ) -> Option<Message> {
    match mods {
      m if m.is_empty() => match key.as_ref() {
        Key::Character(c) => Some(Message::Act(Edit::Insert(c.to_string()))),
        Key::Named(Named::Space) => Some(Message::Act(Edit::Insert(" ".to_string()))),
        Key::Named(Named::Tab) => Some(Message::Act(Edit::Insert("  ".to_string()))),
        Key::Named(Named::Enter) => Some(Message::Act(Edit::Insert("\n".to_string()))),
        Key::Named(Named::Backspace) => Some(Message::Act(Edit::Delete)),
        Key::Named(Named::ArrowDown) => Some(Message::Act(Edit::Move(Move::Down(1)))),
        Key::Named(Named::ArrowUp) => Some(Message::Act(Edit::Move(Move::Up(1)))),
        Key::Named(Named::ArrowLeft) => Some(Message::Act(Edit::Move(Move::Left(1)))),
        Key::Named(Named::ArrowRight) => Some(Message::Act(Edit::Move(Move::Right(1)))),
        Key::Named(_) => None,
        Key::Unidentified => None,
      },
      m if m.shift() => match key.as_ref() {
        Key::Character(c) => Some(Message::Act(Edit::Insert(c.to_uppercase()))),
        _ => None,
      },
      _ => None,
    }
  }
}
