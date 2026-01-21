# DVil

Minimalist text editor inspired by NeoVim with an emphasis on modular GUI and functional customisation in [Nickel](https://nickel-lang.org/user-manual/contracts/).

## 0.1.0 Milestone

- [ ] UI
  - [ ] Tabs, splits, status line
  - [ ] Basic welcome/tutorial pages
  - [ ] Standard color schemes (24 colors)
  - [ ] Basic CLI interface
  - [ ] Custom fonts
  - [ ] Yazi-like file browser
- [ ] UX
  - [ ] Nickel as configuration and extension language
  - [ ] Basic Vim-like movement
  - [ ] Basic Vim-like commands
    - [ ] [Ki](https://ki-editor.github.io/ki-editor/docs/introduction)
    - [ ] [Helix](https://docs.helix-editor.com/keymap.html)

## 0.1.5 Milestone

- [ ] Refined and more flexible UI
  - [ ] Image rendering in editor
  - [ ] Render ligatures and font options
  - [ ] Git status support
  - [ ] WYSIWYG mode
  - [ ] Syntax highlight via Treesitter and Nickel defined syntax
  - [ ] Startup/Performance profile via flamegraph
  - [ ] Spell checking
  - [ ] Live project text search
  - [ ] SSH
- [ ] Plugin system and plugin templates
  - [ ] Hot configuration reload
  - [ ] Configuration documentation template
  - [ ] Read config from CLI for debugging
  - [ ] Compiled with Rust or dynamic with Nickel to WASM wrapper?
- [ ] Example plugins
  - [ ] Highlight todos
  - [ ] Normal mode calculator
  - [ ] Snippets using Nickel's string interpolation
- [ ] LSP support
  - [ ] Errors, warnings, lint
  - [ ] [Embedded code support](https://github.com/jmbuhr/otter.nvim)
- [ ] Built-in `direnv` support
- [ ] Code wrapping
