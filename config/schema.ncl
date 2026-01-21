{
  Nat = std.contract.from_predicate (fun n => std.number.is_integer n && n >= 0),

  U8 =
    std.contract.from_predicate (fun n =>
      std.is_number n
      && std.number.is_integer n
      && n >= 0
      && n <= 255
    ),

  Hex =
    std.contract.from_predicate (fun str =>
      std.is_string str
      && std.string.is_match "^#([0-9a-f]{3,4}){1,2}$" str
    ),

  RGBA8 = {
    r | U8,
    g | U8,
    b | U8,
    a | U8,
  },

  rgba8
    | U8 -> U8 -> U8 -> U8 -> RGBA8
    = fun r g b a => { include [r, g, b, a] },

  Color =
    std.contract.any_of [
      Hex,
      RGBA8
    ],

  Palette = {
    background | Color,
    text | Color,
    primary | Color,
    success | Color,
    warning | Color,
    danger | Color,
  },

  Theme = { name | String, palette | Palette },
}
