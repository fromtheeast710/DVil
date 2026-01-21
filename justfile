default:
  # cargo check
  watchexec -r -i target/ -e rs,toml,ncl -- 'just c; just r'

# start dev window
r:
  nixGLMesa cargo run --features iced/time-travel -- src/main.rs

# generate font
f:
  fantasticon \
    asset/tabler-icons/icons/ \
    -o asset/font/ \
    --font-types ttf \
    --asset-types css \
    --name Tabler

# release build
b:
  cargo build --release

# run tests
t:
  cargo test

# run debugger
d:
  nixGLMesa iced_comet &

# re-eval config file
c:
  nickel export config/init.ncl > config/init.json
