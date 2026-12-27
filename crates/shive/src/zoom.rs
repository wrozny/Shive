//! The size of the text. Everything grows with it, because the rows and cards of the interface
//! have fixed heights that would cut off a larger font. So the window is drawn at a larger scale
//! than Windows asks for.

use crate::App;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use slint::platform::WindowEvent;
use slint::{ComponentHandle, PhysicalPosition, PhysicalSize, Window};
use windows_sys::Win32::Foundation::RECT;
use windows_sys::Win32::Graphics::Gdi::{GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow};
use windows_sys::Win32::UI::HiDpi::GetDpiForWindow;

#[derive(Default)]
pub struct Zoom {
    /// `None` until the board has told what the owner chose.
    factor: Option<f32>,
}

impl Zoom {
    pub fn set(&mut self, app: &App, factor: f32) {
        let first = self.factor.replace(factor).is_none();
        apply(app, factor, first);
    }

    /// Applies the choice again after Windows has set the scale of the window.
    pub fn renew(&self, app: &App) {
        if let Some(factor) = self.factor {
            apply(app, factor, false);
        }
    }
}

/// With `resize` the window grows as much as what is in it, otherwise only if it has to.
fn apply(app: &App, factor: f32, resize: bool) {
    let window = app.window();
    let screen = Screen::of(window);
    let (least_width, least_height) = (app.get_least_width(), app.get_least_height());
    // The least size of the window has to fit on the screen.
    let room = (screen.width() / least_width).min(screen.height() / least_height) / screen.scale;
    let scale = screen.scale * factor.min(room.max(1.0));
    let before = window.scale_factor();
    if (scale - before).abs() < 0.001 {
        return;
    }

    let size = window.size();
    let growth = if resize { scale / before } else { 1.0 };
    let side = |now: u32, least: f32, room: f32| {
        let now = now as f32;
        (now * growth).min(room.max(now)).max(least * scale).ceil() as u32
    };
    let wanted = PhysicalSize::new(
        side(size.width, least_width, screen.width()),
        side(size.height, least_height, screen.height()),
    );
    let wanted = if window.is_maximized() { size } else { wanted };

    window.dispatch_event(WindowEvent::ScaleFactorChanged { scale_factor: scale });
    if wanted != size {
        window.set_size(wanted);
        screen.keep(window, wanted);
    }
    // What is in the window has to fill it with the new scale, even if its size stays.
    window.dispatch_event(WindowEvent::Resized { size: wanted.to_logical(scale) });
}

/// The part of the screen that is free for the window, in physical pixels.
struct Screen {
    left: f32,
    top: f32,
    right: f32,
    bottom: f32,
    /// The scale that Windows gives the window.
    scale: f32,
}

impl Screen {
    fn of(window: &Window) -> Screen {
        // A window without a display, as in the scenarios, is not limited by anything.
        let endless = Screen { left: 0.0, top: 0.0, right: f32::INFINITY, bottom: f32::INFINITY, scale: 1.0 };
        let handle = window.window_handle();
        let Ok(RawWindowHandle::Win32(handle)) = handle.window_handle().map(|handle| handle.as_raw()) else {
            return endless;
        };
        let window = handle.hwnd.get() as _;
        let nothing = RECT { left: 0, top: 0, right: 0, bottom: 0 };
        let mut info =
            MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, rcMonitor: nothing, rcWork: nothing, dwFlags: 0 };
        // SAFETY: the window belongs to this thread, and Windows only writes into `info`.
        let (dpi, known) = unsafe {
            (GetDpiForWindow(window), GetMonitorInfoW(MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST), &mut info))
        };
        if dpi == 0 || known == 0 {
            return endless;
        }
        let RECT { left, top, right, bottom } = info.rcWork;
        Screen {
            left: left as f32,
            top: top as f32,
            right: right as f32,
            bottom: bottom as f32,
            scale: dpi as f32 / 96.0,
        }
    }

    fn width(&self) -> f32 {
        self.right - self.left
    }

    fn height(&self) -> f32 {
        self.bottom - self.top
    }

    /// Moves the window back onto the screen if a new size has made it stick out.
    fn keep(&self, window: &Window, size: PhysicalSize) {
        let at = window.position();
        let x = (at.x as f32).min(self.right - size.width as f32).max(self.left) as i32;
        let y = (at.y as f32).min(self.bottom - size.height as f32).max(self.top) as i32;
        if (x, y) != (at.x, at.y) {
            window.set_position(PhysicalPosition::new(x, y));
        }
    }
}
