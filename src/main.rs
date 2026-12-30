//! A stickman that chases the mouse pointer, grabs it and hangs from it. X11 only.
//!
//! It lives in a small see-through window that moves with it. Its rope has another one, as large as the
//! screen and there only while the rope is out. Clicks go through both to what is below.
//! While it hangs still, nothing runs until the mouse moves.
//!
//! Build:  cargo build --release
//! Start:  target/release/mouse-stickman &
//! Stop:   pkill mouse-stickman
//! Change: size, speed and grip are the constants at the top of stickman.rs
//! Test:   cargo test --release

mod stickman;

use std::{collections::BTreeMap, error::Error, thread, time::Instant};
use stickman::{Stickman, SIZE, STEP, TILE, V};
use x11rb::{
    connection::Connection,
    protocol::{
        shape::{self, ConnectionExt as _},
        xinput::{self, ConnectionExt as _},
        xproto::*,
        Event,
    },
    rust_connection::RustConnection,
    wrapper::ConnectionExt as _,
};

fn pointer(conn: &RustConnection, root: Window) -> Result<V, Box<dyn Error>> {
    let p = conn.query_pointer(root)?.reply()?;
    Ok(V::new(p.root_x as f32, p.root_y as f32))
}

// shortcut: one floor for the whole desktop; with monitors of different heights, use RandR to find each floor
fn screen_size(conn: &RustConnection, root: Window) -> Result<V, Box<dyn Error>> {
    let g = conn.get_geometry(root)?.reply()?;
    Ok(V::new(g.width as f32, g.height as f32))
}

fn wake_on_motion(conn: &RustConnection, root: Window, on: bool) -> Result<(), Box<dyn Error>> {
    let mask = if on { xinput::XIEventMask::RAW_MOTION } else { 0u32.into() };
    let events = xinput::EventMask { deviceid: xinput::Device::ALL_MASTER.into(), mask: vec![mask] };
    conn.xinput_xi_select_events(root, &[events])?;
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let (conn, screen) = x11rb::connect(None)?;
    let screen = &conn.setup().roots[screen];
    let root = screen.root;
    let visual = screen
        .allowed_depths
        .iter()
        .filter(|d| d.depth == 32)
        .flat_map(|d| &d.visuals)
        .find(|v| v.class == VisualClass::TRUE_COLOR)
        .ok_or("this screen has no see-through windows")?
        .visual_id;
    conn.xinput_xi_query_version(2, 2)?.reply()?;

    let colormap = conn.generate_id()?;
    conn.create_colormap(ColormapAlloc::NONE, colormap, root, visual)?;
    let see_through = |width: u16, height: u16| -> Result<Window, Box<dyn Error>> {
        let win = conn.generate_id()?;
        let options = CreateWindowAux::new()
            .background_pixel(0)
            .border_pixel(0)
            .colormap(colormap)
            .override_redirect(1);
        conn.create_window(32, win, root, 0, 0, width, height, 0, WindowClass::INPUT_OUTPUT, visual, &options)?
            .check()?;
        let class = b"mouse-stickman\0mouse-stickman\0";
        conn.change_property8(PropMode::REPLACE, win, AtomEnum::WM_CLASS, AtomEnum::STRING, class)?;
        conn.shape_rectangles(shape::SO::SET, shape::SK::INPUT, ClipOrdering::UNSORTED, win, 0, 0, &[])?;
        Ok(win)
    };
    let mut man = Stickman::new(screen_size(&conn, root)?);
    let side = SIZE as u16;
    let win = see_through(side, side)?;
    // One row short: GNOME takes a window of exactly the screen's size for a fullscreen app and hides its panel.
    let rope_win = see_through(man.screen.x as u16, man.screen.y as u16 - 1)?;
    let gc = conn.generate_id()?;
    conn.create_gc(gc, win, &CreateGCAux::new())?;
    conn.change_window_attributes(root, &ChangeWindowAttributesAux::new().event_mask(EventMask::STRUCTURE_NOTIFY))?;
    conn.map_window(win)?.check()?;

    let mut rope = BTreeMap::new();
    let mut pixels = vec![0; SIZE * SIZE * 4];
    let mut next = Instant::now();
    loop {
        while let Some(event) = conn.poll_for_event()? {
            if let Event::ConfigureNotify(e) = event {
                if e.window == root {
                    man.screen = screen_size(&conn, root)?;
                    let size = ConfigureWindowAux::new().width(man.screen.x as u32).height(man.screen.y as u32 - 1);
                    conn.configure_window(rope_win, &size)?;
                }
            }
        }
        man.step(pointer(&conn, root)?);
        let before = std::mem::replace(&mut rope, man.draw_rope());
        if before.is_empty() && !rope.is_empty() {
            conn.map_window(rope_win)?;
        }
        if rope.is_empty() && !before.is_empty() {
            conn.unmap_window(rope_win)?;
        }
        let tile = TILE as u16;
        for (&(column, row), square) in &rope {
            let (x, y) = (column as i16 * tile as i16, row as i16 * tile as i16);
            conn.put_image(ImageFormat::Z_PIXMAP, rope_win, gc, tile, tile, x, y, 0, 32, square)?;
        }
        for (column, row) in before.into_keys().filter(|place| !rope.contains_key(place)) {
            conn.clear_area(false, rope_win, column as i16 * tile as i16, row as i16 * tile as i16, tile, tile)?;
        }
        let (x, y) = man.draw(&mut pixels);
        conn.configure_window(win, &ConfigureWindowAux::new().x(x).y(y).stack_mode(StackMode::ABOVE))?;
        conn.put_image(ImageFormat::Z_PIXMAP, win, gc, side, side, 0, 0, 0, 32, &pixels)?;
        conn.flush()?;

        if man.at_rest() {
            wake_on_motion(&conn, root, true)?;
            // The mouse may have moved just before the line above took effect.
            if pointer(&conn, root)? == man.mouse() {
                conn.wait_for_event()?;
            }
            wake_on_motion(&conn, root, false)?;
            next = Instant::now();
        }
        next += STEP;
        let now = Instant::now();
        if next > now {
            thread::sleep(next - now);
        } else {
            next = now;
        }
    }
}
