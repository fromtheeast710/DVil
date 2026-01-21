use serde::{Deserialize, Serialize};
use serde_json;
use std::fs::File;
use std::io::BufReader;

// TODO: use hashmap instead of struct
#[derive(Debug, Deserialize, Serialize)]
pub struct App {
  // statusline: statusline::Config,
  // editor:
  // tab:
}

impl App {
  fn new(config_file: String) -> Self {
    let file = File::open(config_file).unwrap();
    let reader = BufReader::new(file);
    let config: App = serde_json::from_reader(reader).unwrap();

    Self { ..config }
  }
}
