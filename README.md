![HENRY. He wants your mouse. A white stickman hangs from a mouse pointer by both hands and swings.](docs/title.webp)

# Henry

**Sixty-two pixels tall. No mouth. No fear. One target.**

Henry lives on your Linux desktop, and he is coming for your mouse pointer. He runs it down, kicks off the sides of
the screen to reach it, grabs it with both hands and hangs on. Dodge him, and he hits the far wall face first.

Then he gets up.

![Trailer: Henry drops in, wall jumps at the pointer, misses, crashes, sees stars, gets up, catches it and is dragged across the screen](docs/trailer.webp)

<sub>26 seconds, no sound. <a href="https://github.com/AnubhavBayard/The-One/raw/main/docs/henry.mp4">Download it in full quality</a> (1.5 MB). Every move you see comes from the code that runs on your desktop.</sub>

## The file on Henry

| Name | Henry |
|---|---|
| **Also known as** | The One |
| **Height** | 62 pixels |
| **Weight** | 3 MB of memory |
| **On foot** | 650 pixels a second |
| **Off a wall** | up to 2,200 pixels a second |
| **Grip** | holds until you shake the mouse at 3,500 pixels a second |
| **Time to get over a wall to the face** | 1.8 seconds |
| **Weapons** | none. He had a grappling hook once. |
| **Weakness** | fast hands |
| **Last seen** | right behind your pointer |

![Six poses: run, kick, dive, hang, crash, see stars](docs/moves.png)

## Where he came from

The first thing Henry ever saw was an arrow.

It came down out of the white and drew him. A circle. A line for a spine. Two arms, two legs. It gave him two dots to
see with, and then it left. No mouth. No name. No reason.

He was a doodle. Doodles wait. They stand in the corner of the page until somebody closes the file without saving.

Henry ran.

He followed the arrow out of the document and onto the desktop, and it fled, the way it flees from everything it
leaves half finished. He jumped for it, and it was too high. He made himself a grappling hook, and the hook was taken
from him. He climbed the edge of the screen with his bare hands, and that was taken from him too.

So he learned to kick off the wall.

Nobody has counted how often he has hit the far side of the screen. He slides down. He sees stars. He sits there until
they stop. Then he gets up, because the arrow is still out there, and it still owes him a mouth.

There are a great many pointers in this world. For Henry there is only the one.

It is yours.

## How he hunts

<table>
<tr>
<td width="50%" valign="top"><img src="docs/wall-jump.webp" alt="Henry runs to the edge of the screen, jumps at it, kicks off and catches the pointer"><br><b>He uses the walls</b><br>Pointer in the top half of the screen: he runs at the nearer edge, leaps, kicks off and flies. In the bottom half he jumps straight from the floor.</td>
<td width="50%" valign="top"><img src="docs/hang.webp" alt="Henry hangs from the pointer and swings while it moves in curves"><br><b>He holds on</b><br>Once he has the pointer he goes where it goes. Your clicks pass straight through him, so you can keep working.</td>
</tr>
<tr>
<td width="50%" valign="top"><img src="docs/crash.webp" alt="The pointer dodges, Henry flies past it into the far edge, falls down and sits with stars around his head"><br><b>You can dodge</b><br>He aims at where the pointer is when he kicks off. Move it while he is in the air and he meets the other side of the screen.</td>
<td width="50%" valign="top"><img src="docs/shake.webp" alt="The pointer shakes from side to side, Henry loses his grip, falls, and jumps back on"><br><b>You can shake him off</b><br>Shake the mouse hard and he falls. It buys you a few seconds.</td>
</tr>
</table>

## Let him in

You need Linux with an X11 session (`echo $XDG_SESSION_TYPE` says `x11`), a desktop that can show see-through windows,
such as GNOME, and [Rust](https://rustup.rs). He was raised on Ubuntu 22.04 with GNOME 42.

```sh
git clone https://github.com/AnubhavBayard/The-One.git
cd The-One
cargo build --release
target/release/henry &
```

To have him waiting at every login, run this in the same folder:

```sh
mkdir -p ~/.config/autostart
cat > ~/.config/autostart/henry.desktop <<END
[Desktop Entry]
Type=Application
Name=Henry
Exec="$PWD/target/release/henry"
END
```

To get rid of him: `pkill henry`, and delete `~/.config/autostart/henry.desktop`.

## What he costs you

- **Hanging still:** nothing. He sleeps until the mouse moves.
- **On the hunt:** about 4% of one processor core, measured on one laptop, plus what your desktop needs to draw him.
- **Known limits:** X11 only, not Wayland. He will probably show on top of fullscreen videos and games. A second
  monitor is untested.

## Retrain him

| File | What is in it |
|---|---|
| `src/stickman.rs` | how he moves and looks. Speed, jump, grip and size are the constants at the top |
| `src/main.rs` | the window he lives in |

`cargo test --release` checks that he catches a still pointer anywhere on the screen, crashes when it dodges, holds on
in normal use and falls when shaken. The only dependency is `x11rb`, to talk to the screen.
