//! His window on Windows.
//!
//! The program does not say that it can handle scaled screens, so Windows enlarges him together with everything else.

use crate::stickman::{Stickman, SIZE, STEP, V};
use std::{
    error::Error,
    io,
    mem::{size_of, zeroed},
    ptr::{null, null_mut},
    slice, thread,
    time::{Duration, Instant},
};
use windows_sys::{
    w,
    Win32::{
        Foundation::{POINT, SIZE as Extent},
        Graphics::Gdi::*,
        System::LibraryLoader::GetModuleHandleW,
        UI::WindowsAndMessaging::*,
    },
};

/// How often he looks at the mouse while he hangs still. Asking Windows to report every movement
/// instead would look like spying to a virus scanner.
const LOOK: Duration = Duration::from_millis(25);

// shortcut: one floor for all monitors together; with monitors of different heights, find each floor with MonitorFromPoint
fn screen() -> (POINT, V) {
    let get = |what| unsafe { GetSystemMetrics(what) };
    let corner = POINT { x: get(SM_XVIRTUALSCREEN), y: get(SM_YVIRTUALSCREEN) };
    (corner, V::new(get(SM_CXVIRTUALSCREEN) as f32, get(SM_CYVIRTUALSCREEN) as f32))
}

/// None while Windows hides the mouse from programs, such as on the lock screen.
fn pointer(corner: POINT) -> Option<V> {
    let mut p = POINT { x: 0, y: 0 };
    (unsafe { GetCursorPos(&mut p) } != 0).then(|| V::new((p.x - corner.x) as f32, (p.y - corner.y) as f32))
}

pub fn run() -> Result<(), Box<dyn Error>> {
    let name = w!("henry");
    let side = SIZE as i32;
    let failed = || Box::new(io::Error::last_os_error());
    unsafe {
        // Started a second time: the first one leaves.
        let first = FindWindowW(name, null());
        if !first.is_null() {
            PostMessageW(first, WM_CLOSE, 0, 0);
            return Ok(());
        }

        let program = GetModuleHandleW(null());
        let class = WNDCLASSW { lpfnWndProc: Some(DefWindowProcW), hInstance: program, lpszClassName: name, ..zeroed() };
        RegisterClassW(&class);
        // See-through, never clicked, never in front of what you type in, not in the taskbar.
        let style = WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_TOPMOST;
        let win = CreateWindowExW(style, name, name, WS_POPUP, 0, 0, side, side, null_mut(), null_mut(), program, null());
        if win.is_null() {
            return Err(failed());
        }

        let canvas = CreateCompatibleDC(null_mut());
        let mut info: BITMAPINFO = zeroed();
        info.bmiHeader = BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: side,
            biHeight: -side, // the first row is the top one
            biPlanes: 1,
            biBitCount: 32,
            ..zeroed()
        };
        let mut memory = null_mut();
        let bitmap = CreateDIBSection(canvas, &info, DIB_RGB_COLORS, &mut memory, null_mut(), 0);
        if bitmap.is_null() {
            return Err(failed());
        }
        SelectObject(canvas, bitmap);
        let pixels = slice::from_raw_parts_mut(memory.cast::<u8>(), SIZE * SIZE * 4);
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: 255,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };

        let mut man = Stickman::new(screen().1);
        let mut next = Instant::now();
        loop {
            let mut message = zeroed();
            while PeekMessageW(&mut message, null_mut(), 0, 0, PM_REMOVE) != 0 {
                DispatchMessageW(&message);
            }
            if IsWindow(win) == 0 {
                return Ok(());
            }
            let (corner, size) = screen();
            let mouse = pointer(corner).unwrap_or(man.mouse());
            if man.at_rest() && mouse == man.mouse() {
                thread::sleep(LOOK);
                next = Instant::now();
                continue;
            }

            man.screen = size;
            man.step(mouse);
            let (x, y) = man.draw(pixels);
            let place = POINT { x: x + corner.x, y: y + corner.y };
            let (extent, from) = (Extent { cx: side, cy: side }, POINT { x: 0, y: 0 });
            UpdateLayeredWindow(win, null_mut(), &place, &extent, canvas, &from, 0, &blend, ULW_ALPHA);
            let flags = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW;
            SetWindowPos(win, HWND_TOPMOST, 0, 0, 0, 0, flags);

            next += STEP;
            let now = Instant::now();
            if next > now {
                thread::sleep(next - now);
            } else {
                next = now;
            }
        }
    }
}
