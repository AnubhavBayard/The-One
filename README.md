![HENRY. He wants your mouse. A white stickman hangs from a mouse pointer by both hands and swings.](docs/title.webp)

<p align="center"><img src="docs/tags.png" alt="Rust, Windows, Linux, 62 pixels, no mouth" width="80%"></p>

<h1 align="center">Henry</h1>

<p align="center"><b>Sixty-two pixels tall. No mouth. No fear. One target.</b></p>

<p align="center">
<a href="#the-file-on-henry">His file</a> ·
<a href="#where-he-came-from">His story</a> ·
<a href="#how-he-hunts">How he hunts</a> ·
<a href="#let-him-in">Let him in</a> ·
<a href="#what-he-costs-you">What he costs</a> ·
<a href="#retrain-him">Retrain him</a>
</p>

Henry lives on your desktop, on Windows or Linux, and he is coming for your mouse pointer. He runs it down, kicks off the sides of
the screen to reach it, grabs it with both hands and hangs on. Dodge him, and he hits the far wall face first.

Then he gets up.

> [!WARNING]
> Henry cannot be reasoned with. He has no mouth, and he is not listening.

![Trailer: Henry drops in, wall jumps at the pointer, misses, crashes, sees stars, gets up, catches it and is dragged across the screen](docs/trailer.webp)

<sub>26 seconds, no sound. <a href="https://github.com/AnubhavBayard/The-One/raw/main/docs/henry.mp4">Download it in full quality</a> (1.5 MB). Every move in it comes from the code that runs on your desktop.</sub>

<p align="center"><img src="docs/line-chase.webp" alt="Henry runs across the page after a mouse pointer" width="100%"></p>

## The file on Henry

| Name | Henry |
|---|---|
| **Also known as** | The One |
| **Height** | 62 pixels |
| **Weight** | 3 MB of memory on Linux, 7 MB on Windows |
| **On foot** | 650 pixels a second |
| **Off a wall** | up to 2,200 pixels a second |
| **Grip** | holds until you shake the mouse at 3,500 pixels a second |
| **Time to get over a wall to the face** | 1.8 seconds |
| **Weapons** | none. He had a grappling hook once. |
| **Weakness** | fast hands |
| **Last seen** | right behind your pointer |

![Six poses: run, kick, dive, hang, crash, see stars](docs/moves.png)

## Where he came from

![A moving comic in six panels. It drew him: the arrow draws Henry line by line. It left: the arrow flies away. He tried a hook. He tried climbing. He tried the wall. It owes him a mouth: Henry looks around, close up, with no mouth.](docs/comic.webp)

<img src="docs/wanted.png" align="right" width="38%" alt="Wanted poster: The Arrow, for leaving before the mouth was drawn. Ask for Henry.">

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

**It is yours.**

<br clear="both">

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

<p align="center"><img src="docs/line-drag.webp" alt="The pointer flies back across the page with Henry hanging from it" width="100%"></p>

## Let him in

### Windows

1. Download [henry.exe](https://github.com/AnubhavBayard/The-One/releases/latest/download/henry.exe).
2. Open it. Windows does not know him yet and may say "Windows protected your PC". Choose **More info**, then
   **Run anyway**.

To have him waiting at every login, press <kbd>Win</kbd> + <kbd>R</kbd>, type `shell:startup`, press <kbd>Enter</kbd>
and put `henry.exe` in the folder that opens.

> [!TIP]
> To get rid of him, open `henry.exe` a second time. He leaves. Open it again and he is back.

### Linux

You need an X11 session (`echo $XDG_SESSION_TYPE` says `x11`), a desktop that can show see-through windows,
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

> [!TIP]
> To get rid of him: `pkill henry`, and delete `~/.config/autostart/henry.desktop`. He will not take it personally. He has been through worse.

<p align="center"><img src="docs/line-stun.webp" alt="Henry sits on the floor with stars circling his head" width="100%"></p>

## What he costs you

- **Hanging still:** nothing you can measure. On Linux he sleeps until the mouse moves, on Windows he glances at it 40
  times a second.
- **On the hunt:** about 4% of one processor core on a Linux laptop and up to 3% on a Windows test machine, plus what
  your desktop needs to draw him.
- **Known limits:** no Wayland and no Mac. He will probably show on top of fullscreen videos and games. A second
  monitor is untested.

## Retrain him

| File | What is in it |
|---|---|
| `src/stickman.rs` | how he moves and looks. Speed, jump, grip and size are the constants at the top |
| `src/x11.rs` | the window he lives in on Linux |
| `src/windows.rs` | the window he lives in on Windows |

`cargo test --release` checks that he catches a still pointer anywhere on the screen, crashes when it dodges, holds on
in normal use and falls when shaken. He needs one
library to talk to the screen: `x11rb` on Linux, `windows-sys` on Windows.

![Henry peeks over the bottom edge, close up. His eyes follow a mouse pointer from side to side.](docs/watching.webp)

<p align="center"><sub>He can see your pointer from here.</sub></p>
