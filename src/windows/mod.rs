//! A window behind the desktop's icons on every screen, and an icon by the clock.
//!
//! Windows has no door for this. It is done as every live wallpaper does it: the desktop is asked
//! for the layer it fades wallpapers on, and the windows go inside that.

mod picker;

use crate::art::Canvas;
use crate::scenes::{self, Player, FRAME};
use std::cell::RefCell;
use std::mem::{size_of, zeroed};
use std::ptr::{null, null_mut};
use windows_sys::core::{w, BOOL, PCWSTR};
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Dwm::*;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Registry::*;
use windows_sys::Win32::System::SystemInformation::GetLocalTime;
use windows_sys::Win32::System::Threading::CreateMutexW;
use windows_sys::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows_sys::Win32::UI::Shell::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

const TRAY: u32 = WM_APP + 1;
const COVER: u32 = WM_APP + 2;
const OPEN: u32 = WM_APP + 3;
/// Numbers of the menu's lines.
const CHOOSE: usize = 1;
const PAUSE: usize = 2;
const LOGIN: usize = 3;
const QUIT: usize = 4;

const SETTINGS: PCWSTR = w!("Software\\Rust Wallpapers");
const RUN: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");

struct Screen {
    window: HWND,
    monitor: HMONITOR,
    player: Player,
    /// How big the scene is drawn, in pixels of the screen.
    size: (i32, i32),
    covered: bool,
}

#[derive(Default)]
struct State {
    screens: Vec<Screen>,
    paused: bool,
    frames: usize,
}

thread_local! {
    // Only borrowed while no message can come in: what sends messages to this program runs outside.
    static STATE: RefCell<State> = RefCell::default();
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

fn read(key: PCWSTR, name: PCWSTR) -> Option<String> {
    let mut text = [0u16; 1024];
    let mut size = size_of::<[u16; 1024]>() as u32;
    // SAFETY: `size` is that of the buffer.
    let result = unsafe { RegGetValueW(HKEY_CURRENT_USER, key, name, RRF_RT_REG_SZ, null_mut(), text.as_mut_ptr().cast(), &mut size) };
    (result == ERROR_SUCCESS).then(|| String::from_utf16_lossy(text.split(|c| *c == 0).next().unwrap_or(&[])))
}
fn write(key: PCWSTR, name: PCWSTR, text: &str) {
    let text = wide(text);
    // SAFETY: the size is that of the text, with the zero it ends in.
    unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, key, name, REG_SZ, text.as_ptr().cast(), (text.len() * 2) as u32) };
}

/// The time of day here, in hours.
fn hour() -> f64 {
    // SAFETY: a plain structure for the system to fill.
    let now = unsafe {
        let mut now = zeroed();
        GetLocalTime(&mut now);
        now
    };
    now.wHour as f64 + now.wMinute as f64 / 60. + now.wSecond as f64 / 3600.
}

/// Where the windows go: inside which one, and under which one there, if any.
fn desktop() -> Option<(HWND, HWND)> {
    unsafe extern "system" fn icons(window: HWND, found: LPARAM) -> BOOL {
        let icons = FindWindowExW(window, null_mut(), w!("SHELLDLL_DefView"), null());
        if !icons.is_null() {
            *(found as *mut (HWND, HWND)) = (window, icons);
            return 0;
        }
        1
    }
    // SAFETY: plain calls; `icons` is only used while EnumWindows runs, with a pointer to `found`.
    unsafe {
        let shell = FindWindowW(w!("Progman"), null());
        if shell.is_null() {
            return None;
        }
        // What the desktop's own settings send before a wallpaper fades into another.
        SendMessageTimeoutW(shell, 0x052C, 0xD, 1, SMTO_NORMAL, 1000, null_mut());
        let mut found: (HWND, HWND) = (null_mut(), null_mut());
        EnumWindows(Some(icons), &mut found as *mut _ as LPARAM);
        let (holder, icons) = found;
        if holder == shell || holder.is_null() {
            // Since Windows 11 24H2 it is all in one window: the icons, then us, then the wallpaper.
            return Some((shell, icons));
        }
        // Before, the layer is the next window after the one with the icons.
        let layer = FindWindowExW(null_mut(), holder, w!("WorkerW"), null());
        Some((if layer.is_null() { shell } else { layer }, null_mut()))
    }
}

/// Every screen: which it is, where, and how many pixels it has to a point.
fn monitors() -> Vec<(HMONITOR, RECT, f64)> {
    unsafe extern "system" fn each(monitor: HMONITOR, _: HDC, area: *mut RECT, list: LPARAM) -> BOOL {
        let (mut x, mut y) = (96, 96);
        GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut x, &mut y);
        (*(list as *mut Vec<(HMONITOR, RECT, f64)>)).push((monitor, *area, x as f64 / 96.));
        1
    }
    let mut list = vec![];
    // SAFETY: `each` runs only during this call, with a pointer to `list`.
    unsafe { EnumDisplayMonitors(null_mut(), null(), Some(each), &mut list as *mut _ as LPARAM) };
    list
}

/// One scene on each screen, in place of those that were there.
fn cover() {
    let old = STATE.with_borrow_mut(|state| std::mem::take(&mut state.screens));
    let kind = scenes::named(read(SETTINGS, w!("scene")).as_deref());
    let mut screens = vec![];
    if let Some((parent, icons)) = desktop() {
        for (monitor, area, dpr) in monitors() {
            let (width, height) = (area.right - area.left, area.bottom - area.top);
            let (scene, scale) = scenes::open(kind, width as f64 / dpr, height as f64 / dpr, dpr);
            let pixel = (scale * dpr).round() as i32;
            let size = (scene.canvas().width * pixel, scene.canvas().height * pixel);
            // SAFETY: plain calls with handles that were just given; the class is made in `run`.
            unsafe {
                let mut at = POINT { x: area.left, y: area.top };
                ScreenToClient(parent, &mut at);
                let window = CreateWindowExW(
                    WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE, w!("RustWallpapersScene"), w!("Rust Wallpapers"), WS_CHILD,
                    at.x, at.y, width, height, parent, null_mut(), GetModuleHandleW(null()), null(),
                );
                if window.is_null() {
                    continue;
                }
                // Layered, it has a picture of its own: the newer desktop shows nothing of a window without.
                SetLayeredWindowAttributes(window, 0, 255, LWA_ALPHA);
                let after = if icons.is_null() { HWND_TOP } else { icons };
                SetWindowPos(window, after, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW);
                screens.push(Screen { window, monitor, player: Player::new(scene), size, covered: false });
            }
        }
    }
    STATE.with_borrow_mut(|state| state.screens = screens);
    draw();
    for screen in old {
        // SAFETY: a window of this thread, or one that is gone, which is no harm.
        unsafe { DestroyWindow(screen.window) };
    }
}

/// The windows that a person could see through no part of, as rectangles of the screen.
fn windows_in_front() -> Vec<RECT> {
    unsafe extern "system" fn each(window: HWND, list: LPARAM) -> BOOL {
        // Those that let clicks through are overlays, and the desktop is no window in front of itself.
        let through = GetWindowLongPtrW(window, GWL_EXSTYLE) as u32 & (WS_EX_TRANSPARENT | WS_EX_TOOLWINDOW) != 0;
        if IsWindowVisible(window) == 0 || IsIconic(window) != 0 || through {
            return 1;
        }
        let mut name = [0u16; 16];
        let long = GetClassNameW(window, name.as_mut_ptr(), 16) as usize;
        if ["Progman", "WorkerW"].contains(&String::from_utf16_lossy(&name[..long]).as_str()) {
            return 1;
        }
        let mut cloaked = 0u32;
        DwmGetWindowAttribute(window, DWMWA_CLOAKED as u32, (&mut cloaked as *mut u32).cast(), 4);
        let mut area: RECT = zeroed();
        let known = DwmGetWindowAttribute(window, DWMWA_EXTENDED_FRAME_BOUNDS as u32, (&mut area as *mut RECT).cast(), size_of::<RECT>() as u32);
        if cloaked == 0 && known >= 0 {
            (*(list as *mut Vec<RECT>)).push(area);
        }
        1
    }
    let mut list = vec![];
    // SAFETY: `each` runs only during this call, with a pointer to `list`.
    unsafe { EnumWindows(Some(each), &mut list as *mut _ as LPARAM) };
    list
}

fn is_covered(monitor: HMONITOR, front: &[RECT]) -> bool {
    // SAFETY: a plain structure for the system to fill, with its size in it.
    let work = unsafe {
        let mut info: MONITORINFO = zeroed();
        info.cbSize = size_of::<MONITORINFO>() as u32;
        GetMonitorInfoW(monitor, &mut info);
        info.rcWork
    };
    front.iter().any(|r| r.left <= work.left && r.top <= work.top && r.right >= work.right && r.bottom >= work.bottom)
}

/// Draws a frame on each screen. False when the desktop took a window away.
fn draw() -> bool {
    STATE.with_borrow_mut(|state| {
        let mut moves: BOOL = 1;
        // SAFETY: a BOOL is what this one fills.
        unsafe { SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, (&mut moves as *mut BOOL).cast(), 0) };
        let calm = state.paused || moves == 0;
        picker::draw(calm);
        // Once a second is enough to see that a window covers the screen.
        let front = state.frames.is_multiple_of(15).then(windows_in_front);
        state.frames += 1;
        for screen in &mut state.screens {
            if let Some(front) = &front {
                screen.covered = is_covered(screen.monitor, front);
            }
            // SAFETY: a plain question about a handle.
            if unsafe { IsWindow(screen.window) } == 0 {
                return false;
            }
            if screen.player.step(!screen.covered, calm, hour) {
                paint(screen);
            }
        }
        true
    })
}

#[repr(C)]
struct Format {
    head: BITMAPINFOHEADER,
    masks: [u32; 3],
}

/// Draws a canvas in whole pixels, as wide and as high as this.
fn stretch(dc: HDC, canvas: &Canvas, x: i32, y: i32, size: (i32, i32)) {
    // SAFETY: the format says how many pixels there are and of what kind.
    unsafe {
        let mut head: BITMAPINFOHEADER = zeroed();
        head.biSize = size_of::<BITMAPINFOHEADER>() as u32;
        head.biWidth = canvas.width;
        // Below 0: the first row is the top one.
        head.biHeight = -canvas.height;
        head.biPlanes = 1;
        head.biBitCount = 32;
        head.biCompression = BI_BITFIELDS;
        let format = Format { head, masks: [0xff, 0xff00, 0xff0000] };
        SetStretchBltMode(dc, COLORONCOLOR);
        StretchDIBits(
            dc, x, y, size.0, size.1, 0, 0, canvas.width, canvas.height,
            canvas.pixels.as_ptr().cast(), (&format as *const Format).cast(), DIB_RGB_COLORS, SRCCOPY,
        );
    }
}

fn paint(screen: &Screen) {
    // SAFETY: the window is this thread's.
    unsafe {
        let dc = GetDC(screen.window);
        stretch(dc, screen.player.scene.canvas(), 0, 0, screen.size);
        ReleaseDC(screen.window, dc);
    }
}

/// The scene that was picked last.
fn picked() -> &'static str {
    scenes::named(read(SETTINGS, w!("scene")).as_deref()).id
}
fn pick(scene: &str) {
    write(SETTINGS, w!("scene"), scene);
    cover();
}

fn tray(window: HWND, message: NOTIFY_ICON_MESSAGE) {
    // SAFETY: a plain structure with its size in it; the icon is number 1 of this program.
    unsafe {
        let mut icon: NOTIFYICONDATAW = zeroed();
        icon.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
        icon.hWnd = window;
        icon.uID = 1;
        icon.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
        icon.uCallbackMessage = TRAY;
        let (w, h) = (GetSystemMetrics(SM_CXSMICON), GetSystemMetrics(SM_CYSMICON));
        icon.hIcon = LoadImageW(GetModuleHandleW(null()), 1 as PCWSTR, IMAGE_ICON, w, h, LR_SHARED) as HICON;
        for (to, from) in icon.szTip.iter_mut().zip(wide("Rust Wallpapers")) {
            *to = from;
        }
        Shell_NotifyIconW(message, &icon);
    }
}

fn menu(window: HWND) {
    let starts = read(RUN, w!("Rust Wallpapers")).is_some();
    let paused = STATE.with_borrow(|state| state.paused);
    // SAFETY: plain calls; the menu is this function's, and texts live until they are copied.
    let picked = unsafe {
        let menu = CreatePopupMenu();
        let add = |id: usize, title: &str, on: bool| {
            AppendMenuW(menu, if on { MF_STRING | MF_CHECKED } else { MF_STRING }, id, wide(title).as_ptr());
        };
        add(CHOOSE, "Choose a Scene…", false);
        AppendMenuW(menu, MF_SEPARATOR, 0, null());
        add(PAUSE, "Pause", paused);
        add(LOGIN, "Start at Login", starts);
        AppendMenuW(menu, MF_SEPARATOR, 0, null());
        add(QUIT, "Quit Rust Wallpapers", false);
        let mut at: POINT = zeroed();
        GetCursorPos(&mut at);
        // Without this the menu stays when a click goes elsewhere.
        SetForegroundWindow(window);
        let picked = TrackPopupMenu(menu, TPM_RETURNCMD | TPM_RIGHTBUTTON, at.x, at.y, 0, window, null());
        DestroyMenu(menu);
        picked as usize
    };
    match picked {
        CHOOSE => picker::open(),
        PAUSE => STATE.with_borrow_mut(|state| state.paused = !paused),
        // SAFETY: plain call.
        LOGIN if starts => unsafe {
            RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN, w!("Rust Wallpapers"));
        },
        LOGIN => {
            if let Ok(program) = std::env::current_exe() {
                write(RUN, w!("Rust Wallpapers"), &format!("\"{}\"", program.display()));
            }
        }
        // SAFETY: plain call, on the thread of the window.
        QUIT => unsafe {
            DestroyWindow(window);
        },
        _ => {}
    }
}

unsafe extern "system" fn on_message(window: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match message {
        WM_TIMER => {
            if !draw() {
                PostMessageW(window, COVER, 0, 0);
            }
        }
        COVER => cover(),
        // Later, not now: these can come in the middle of something.
        WM_DISPLAYCHANGE => {
            PostMessageW(window, COVER, 0, 0);
        }
        TRAY if l as u32 == WM_RBUTTONUP => menu(window),
        TRAY if l as u32 == WM_LBUTTONUP => picker::open(),
        OPEN => picker::open(),
        WM_DESTROY => {
            tray(window, NIM_DELETE);
            for screen in STATE.with_borrow_mut(|state| std::mem::take(&mut state.screens)) {
                DestroyWindow(screen.window);
            }
            // The desktop paints its own wallpaper again.
            SystemParametersInfoW(SPI_SETDESKWALLPAPER, 0, null_mut(), 0);
            PostQuitMessage(0);
        }
        // The desktop started again, without us in it.
        _ if message == RegisterWindowMessageW(w!("TaskbarCreated")) => {
            tray(window, NIM_ADD);
            PostMessageW(window, COVER, 0, 0);
        }
        _ => return DefWindowProcW(window, message, w, l),
    }
    0
}

pub fn run() {
    // SAFETY: plain calls, all on this thread, which is the one that has the windows.
    unsafe {
        CreateMutexW(null(), 0, w!("RustWallpapersIsRunning"));
        if GetLastError() == ERROR_ALREADY_EXISTS {
            // Opened again while it runs: someone looks for a window.
            AllowSetForegroundWindow(ASFW_ANY);
            PostMessageW(FindWindowW(w!("RustWallpapers"), null()), OPEN, 0, 0);
            return;
        }
        let program = GetModuleHandleW(null());
        for (name, handler) in [(w!("RustWallpapers"), on_message as unsafe extern "system" fn(_, _, _, _) -> _), (w!("RustWallpapersScene"), DefWindowProcW), (picker::CLASS, picker::on_message), (picker::LIST, picker::on_list_message)] {
            let mut class: WNDCLASSW = zeroed();
            class.lpfnWndProc = Some(handler);
            class.hInstance = program;
            class.hCursor = LoadCursorW(null_mut(), IDC_ARROW);
            class.hIcon = LoadIconW(program, 1 as PCWSTR);
            class.lpszClassName = name;
            RegisterClassW(&class);
        }
        // Never shown, but a real window: only those hear that a screen came or went.
        let window = CreateWindowExW(WS_EX_TOOLWINDOW, w!("RustWallpapers"), w!("Rust Wallpapers"), WS_POPUP, 0, 0, 0, 0, null_mut(), null_mut(), program, null());
        tray(window, NIM_ADD);
        cover();
        // The first time, there is a scene to choose.
        if read(SETTINGS, w!("scene")).is_none() {
            picker::open();
        }
        SetTimer(window, 1, (FRAME * 1000.) as u32, None);
        let mut message: MSG = zeroed();
        while GetMessageW(&mut message, null_mut(), 0, 0) > 0 {
            if !picker::is_for_keys(&message) {
                TranslateMessage(&message);
                DispatchMessageW(&message);
            }
        }
    }
}
