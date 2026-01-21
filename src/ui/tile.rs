use iced::widget::pane_grid::{self, PaneGrid};
use iced::widget::{button, center_y, column, container, responsive, row, scrollable, text};
use iced::{Center, Color, Fill, Size, Subscription};
use iced::{Renderer, Theme, keyboard};
use iced_core::Element;

pub struct Tile {
  pub panes: pane_grid::State<Pane>,
  pub panes_created: usize,
  pub focus: Option<pane_grid::Pane>,
}

#[derive(Debug, Clone, Copy)]
pub enum Message {
  Split(pane_grid::Axis, pane_grid::Pane),
  SplitFocused(pane_grid::Axis),
  FocusAdjacent(pane_grid::Direction),
  Clicked(pane_grid::Pane),
  Dragged(pane_grid::DragEvent),
  Resized(pane_grid::ResizeEvent),
  TogglePin(pane_grid::Pane),
  Maximize(pane_grid::Pane),
  Restore,
  Close(pane_grid::Pane),
  CloseFocused,
}

impl Tile {
  pub fn new() -> Self {
    let (panes, _) = pane_grid::State::new(Pane::new(0));

    Self {
      panes,
      panes_created: 1,
      focus: None,
    }
  }

  pub fn view(&self) -> Element<'_, Message, Theme, Renderer> {
    let total_panes = self.panes.len();

    let pane_grid = PaneGrid::new(&self.panes, |id, pane, is_maximized| {
      let _is_focused = self.focus == Some(id);

      pane_grid::Content::new(responsive(move |size| {
        view_content(id, total_panes, pane.is_pinned, size)
      }))
    })
    .width(Fill)
    .height(Fill)
    .spacing(10)
    .on_click(Message::Clicked)
    .on_drag(Message::Dragged)
    .on_resize(10, Message::Resized);

    container(pane_grid).padding(0).into()
  }

  pub fn update(&mut self, message: Message) {
    match message {
      Message::Split(axis, pane) => {
        let result = self.panes.split(axis, pane, Pane::new(self.panes_created));

        if let Some((pane, _)) = result {
          self.focus = Some(pane);
        }

        self.panes_created += 1;
      }
      Message::SplitFocused(axis) => {
        if let Some(pane) = self.focus {
          let result = self.panes.split(axis, pane, Pane::new(self.panes_created));

          if let Some((pane, _)) = result {
            self.focus = Some(pane);
          }

          self.panes_created += 1;
        }
      }
      Message::FocusAdjacent(direction) => {
        if let Some(pane) = self.focus
          && let Some(adjacent) = self.panes.adjacent(pane, direction)
        {
          self.focus = Some(adjacent);
        }
      }
      Message::Clicked(pane) => {
        self.focus = Some(pane);
      }
      Message::Resized(pane_grid::ResizeEvent { split, ratio }) => {
        self.panes.resize(split, ratio);
      }
      Message::Dragged(pane_grid::DragEvent::Dropped { pane, target }) => {
        self.panes.drop(pane, target);
      }
      Message::Dragged(_) => {}
      Message::TogglePin(pane) => {
        if let Some(Pane { is_pinned, .. }) = self.panes.get_mut(pane) {
          *is_pinned = !*is_pinned;
        }
      }
      Message::Maximize(pane) => self.panes.maximize(pane),
      Message::Restore => {
        self.panes.restore();
      }
      Message::Close(pane) => {
        if let Some((_, sibling)) = self.panes.close(pane) {
          self.focus = Some(sibling);
        }
      }
      Message::CloseFocused => {
        if let Some(pane) = self.focus
          && let Some(Pane { is_pinned, .. }) = self.panes.get(pane)
          && !is_pinned
          && let Some((_, sibling)) = self.panes.close(pane)
        {
          self.focus = Some(sibling);
        }
      }
    }
  }
}

#[derive(Clone, Copy)]
struct Pane {
  id: usize,
  pub is_pinned: bool,
}

impl Pane {
  pub fn new(id: usize) -> Self {
    Self {
      id,
      is_pinned: false,
    }
  }
}

fn view_content<'a>(
  pane: pane_grid::Pane,
  total_panes: usize,
  is_pinned: bool,
  size: Size,
) -> Element<'a, Message, Theme, Renderer> {
  let button = |label, message| {
    button(text(label).width(Fill).align_x(Center).size(16))
      .width(Fill)
      .padding(8)
      .on_press(message)
  };

  let controls = column![
    button(
      "Split horizontally",
      Message::Split(pane_grid::Axis::Horizontal, pane),
    ),
    button(
      "Split vertically",
      Message::Split(pane_grid::Axis::Vertical, pane),
    ),
    if total_panes > 1 && !is_pinned {
      Some(button("Close", Message::Close(pane)).style(button::danger))
    } else {
      None
    }
  ]
  .spacing(5)
  .max_width(160);

  let content = column![text!("{}x{}", size.width, size.height).size(24), controls,]
    .spacing(10)
    .align_x(Center);

  center_y(scrollable(content)).padding(5).into()
}

fn view_controls<'a>(
  pane: pane_grid::Pane,
  total_panes: usize,
  is_pinned: bool,
  is_maximized: bool,
) -> Element<'a, Message, Theme, Renderer> {
  let maximize = if total_panes > 1 {
    let (content, message) = if is_maximized {
      ("Restore", Message::Restore)
    } else {
      ("Maximize", Message::Maximize(pane))
    };

    Some(
      button(text(content).size(14))
        .style(button::secondary)
        .padding(3)
        .on_press(message),
    )
  } else {
    None
  };

  let close = button(text("Close").size(14)).style(button::danger).padding(3).on_press_maybe(
    if total_panes > 1 && !is_pinned {
      Some(Message::Close(pane))
    } else {
      None
    },
  );

  row![maximize, close].spacing(5).into()
}
