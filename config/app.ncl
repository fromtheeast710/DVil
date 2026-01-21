let { rgb8, Nat, Color, Palette, Theme, .. } = import "schema.ncl" in
{
  App = {
    tab | Tab = {},
    editor | Editor = {},
    statusline | Statusline = [
      ["Foo", "Bar"],
      ["Baz"],
      ["Bez"]
    ],
    style | Style,
  },

  Font = {},

  Style
    | Theme
    | default
    | doc m%"set editor theme
         default: one-dark"%
    = {
      name = "OneDark",
      palette = {
        background = "#2b2d31",
        text = "#abb2bf",
        primary = "#5865f2",
        success = "#12664f",
        warning = "#ffc14e",
        danger = "#c3423f",
      }
    },

  Editor | default = {

    font_size | Number = 13,

    # scrolloff

    num_pad
      | doc "set the right number padding"
      = {
        left | Number = 0.0,
        right | Number = 0.0,
      },

    # char_dim
    #   | doc "set monospace font character"
    #   = {
    #     width | Number | default = 0.0,
    #     height | Number | default = 0.0,
    #   },

    color_column
      | doc "set the color column"
      = {
        enable | Bool = false,
        color | Color = Style.palette.primary,
        pos | Nat = 80,
      },
  },

  Fuzzy = {},

  Statusline | Array (Array String),

  Tab = {},
}
