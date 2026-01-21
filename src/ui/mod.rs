pub trait Component<Comp, Theme, Config, Error, Message> {
  fn new() -> Self;

  fn update(&self, msg: Message) -> iced::Task<Message>;

  fn view() -> iced::Element<'static, Message, Theme, iced::Renderer>;

  fn children();
}
