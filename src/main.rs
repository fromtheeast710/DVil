use clap::Parser;
use iced::{
  Color, Font, Renderer, Task, Theme, font,
  keyboard::Key,
  keyboard::Modifiers,
  theme::Palette,
  {Event, Result, Subscription, application, event, keyboard},
};
use iced_core::Element;
use std::str::FromStr;

use crate::editor::board::{self, Board};
use crate::{core::keybind::Keybind, editor::caret::Caret};
use crate::{
  core::{cli::Args, file::File},
  editor::char::Char,
};

pub mod core;
pub mod editor;
pub mod ui;

fn main() -> Result {
  application(App::new, App::update, App::view)
    .title(App::title)
    .theme(App::theme)
    .subscription(App::subscribe)
    .font(App::font().0)
    .default_font(App::font().1)
    .antialiasing(true)
    .resizable(true)
    .centered()
    .run()
}

#[derive(Debug, Clone)]
pub enum Message {
  Keybind(Key, Modifiers),
  Edit(board::Message),
  // Home(home::Message),
  // File(file_manager::Message),
}

#[derive(Debug, Clone)]
pub enum Page {
  Edit(Board),
  // File(FileManager),
  // Home(Homepage),
}

pub struct App {
  page: Page,
}

impl App {
  fn new() -> Self {
    let args = Args::parse();
    let file = File::new(args.file);

    let page = match file {
      Some(s) => Page::Edit(Board::new(
        &s.content,
        s.line_count,
        Caret::new(),
        Char::new(),
      )),
      None => todo!(),
    };

    Self { page }
  }

  fn update(&mut self, msg: Message) -> Task<Message> {
    match msg {
      Message::Keybind(key, mods) => match &mut self.page {
        Page::Edit(edit) => {
          let act = edit.keybind(key, mods);

          edit.update(act);
        }
      },
      Message::Edit(_) => eprintln!("TODO: ui messages"),
    }

    Task::none()
  }

  fn view(&self) -> Element<'_, Message, Theme, Renderer> {
    match &self.page {
      Page::Edit(edit) => edit.view().map(Message::Edit),
    }
  }

  fn subscribe(&self) -> Subscription<Message> {
    event::listen_with(|event, _status, _id| {
      if let Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. }) = event {
        Some(Message::Keybind(key, modifiers))
      } else {
        None
      }
    })
  }

  fn title(&self) -> String {
    match self.page {
      Page::Edit(_) => format!("DVil - {}", "some file"),
    }
  }

  fn font() -> (&'static [u8], Font) {
    // TODO: dynamic font loading
    let font_bytes = include_bytes!("../asset/font/FiraCode/FiraCode-Regular.ttf");

    let _ = font::load(font_bytes.to_vec());

    (
      font_bytes,
      Font {
        family: font::Family::Name("Fira Code"),
        weight: font::Weight::Normal,
        stretch: font::Stretch::Normal,
        style: font::Style::Normal,
      },
    )
  }

  fn theme(&self) -> Theme {
    macro_rules! hex {
      ($hex_str:expr) => {
        Color::from_str($hex_str).expect("TODO: Error")
      };
    }

    Theme::custom(
      "custom",
      Palette {
        background: hex!("#282c34"),
        text: hex!("#abb2bf"),
        primary: hex!("#61afef"),
        success: hex!("#98c379"),
        warning: hex!("#e5c07b"),
        danger: hex!("#e06c75"),
        // secondary: hex!("#c678dd"),
        // info: hex!("#56b6c2"),
        // muted: hex!("#5c6370"),
      },
    )
  }
}
