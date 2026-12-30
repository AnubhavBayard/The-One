# The One

A little stickman that lives on your desktop and wants one thing: your mouse pointer.

It runs along the bottom of the screen, crouches, leaps, grabs the pointer and hangs from it, swinging as
you move. Shake the mouse hard and it loses its grip, falls, and comes after you again.

- Clicks go straight through it to whatever is underneath.
- While it hangs still it does nothing at all until the mouse moves.
- Written in Rust. It draws itself pixel by pixel; the only dependency is `x11rb`, to talk to the screen.

## Run it

You need Linux with an X11 session (not Wayland), a desktop that supports see-through windows, such as
GNOME, and [Rust](https://rustup.rs).

```sh
git clone https://github.com/AnubhavBayard/The-One.git
cd The-One
cargo build --release
target/release/mouse-stickman &
```

Stop it with `pkill mouse-stickman`.

To start it at every login, save this as `~/.config/autostart/mouse-stickman.desktop` with your own path:

```ini
[Desktop Entry]
Type=Application
Name=Mouse stickman
Exec=/path/to/The-One/target/release/mouse-stickman
```

## Change it

Speed, jump, grip and size are the constants at the top of `src/stickman.rs`. That file holds how it moves and
looks; `src/main.rs` holds the window. `cargo test --release` checks that it catches the mouse anywhere on the
screen, holds on in normal use and lets go when shaken.
