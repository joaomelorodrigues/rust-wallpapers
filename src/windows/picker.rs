//! The window to choose a scene in: groups at the side, and a card for each scene, alive.
//! Its parts are buttons of the system that are drawn here, so the keyboard and Narrator know them.

use super::{hour, pick, picked, stretch, wide};
use crate::scenes::{Preview, CARD, FRAME, GROUPS, SCENES};
use std::cell::RefCell;
use std::mem::zeroed;
use std::ptr::{null, null_mut};
use windows_sys::core::{w, PCWSTR};
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Dwm::*;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Controls::{DRAWITEMSTRUCT, ODS_FOCUS, ODS_NOFOCUSRECT};
use windows_sys::Win32::UI::HiDpi::{AdjustWindowRectExForDpi, GetDpiForSystem};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

pub const CLASS: PCWSTR = w!("PixelValleyPicker");

// Numbers of the buttons.
const GROUP: usize = 100;
const SCENE: usize = 200;

// In points.
const SIDE: i32 = 180;
const EDGE: i32 = 28;
const GAP: i32 = 22;
const TOP: i32 = 72;
const ACROSS: usize = 3;
const HIGH: i32 = CARD.1 + 50;

const fn rgb(c: u32) -> COLORREF {
    (c & 0xff) << 16 | c & 0xff00 | c >> 16
}
const GROUND: COLORREF = rgb(0x22211f);
const SIDEBAR: COLORREF = rgb(0x2e2d2a);
const LIT: COLORREF = rgb(0x4a4843);
const TEXT: COLORREF = rgb(0xf2f0ec);
const QUIET: COLORREF = rgb(0xaaa69e);
const ACCENT: COLORREF = rgb(0x4c9aff);

struct Picker {
    window: HWND,
    cards: Vec<(HWND, Preview)>,
    group: usize,
    scene: &'static str,
    /// Pixels to a point. shortcut: that of the main screen, take WM_DPICHANGED if it looks small on another.
    dpr: f64,
    /// For titles, names, and the rest.
    fonts: [HFONT; 3],
}

thread_local! {
    // Only borrowed while no message can come in: what sends messages runs outside.
    static PICKER: RefCell<Option<Picker>> = const { RefCell::new(None) };
}

impl Picker {
    fn px(&self, points: i32) -> i32 {
        (points as f64 * self.dpr).round() as i32
    }

    fn text(&self, dc: HDC, text: &str, font: usize, colour: COLORREF, x: i32, y: i32) {
        let text = wide(text);
        // SAFETY: the font lives as long as the picker; the text is as long as is said, without its zero.
        unsafe {
            let old = SelectObject(dc, self.fonts[font]);
            SetBkMode(dc, TRANSPARENT as i32);
            SetTextColor(dc, colour);
            TextOutW(dc, self.px(x), self.px(y), text.as_ptr(), text.len() as i32 - 1);
            SelectObject(dc, old);
        }
    }

    /// The picture of a card, its corners round, with a frame if it is the one on the desktop.
    fn picture(&self, dc: HDC, i: usize) {
        let (w, h, round) = (self.px(CARD.0), self.px(CARD.1), self.px(16));
        let on = SCENES[i].id == self.scene;
        // SAFETY: what is made here is let go of here.
        unsafe {
            let shape = CreateRoundRectRgn(0, 0, w + 1, h + 1, round, round);
            SelectClipRgn(dc, shape);
            stretch(dc, self.cards[i].1.scene.canvas(), 0, 0, (w, h));
            if on {
                let brush = CreateSolidBrush(ACCENT);
                FrameRgn(dc, shape, brush, self.px(3), self.px(3));
                DeleteObject(brush);
            }
            SelectClipRgn(dc, null_mut());
            DeleteObject(shape);
        }
    }

    fn button(&self, item: &DRAWITEMSTRUCT) {
        let (dc, id) = (item.hDC, item.CtlID as usize);
        // Only once the keyboard is used.
        let focus = item.itemState & (ODS_FOCUS | ODS_NOFOCUSRECT) == ODS_FOCUS;
        let fill = |colour| {
            // SAFETY: what is made here is let go of here.
            unsafe {
                let brush = CreateSolidBrush(colour);
                FillRect(dc, &item.rcItem, brush);
                DeleteObject(brush);
            }
        };
        if let Some(i) = id.checked_sub(SCENE) {
            fill(GROUND);
            self.picture(dc, i);
            self.text(dc, SCENES[i].name, 1, if SCENES[i].id == self.scene { ACCENT } else { TEXT }, 0, CARD.1 + 7);
            self.text(dc, SCENES[i].line, 2, QUIET, 0, CARD.1 + 27);
        } else {
            let i = id - GROUP;
            fill(if i == self.group { LIT } else { SIDEBAR });
            self.text(dc, GROUPS[i], 2, TEXT, 14, 7);
        }
        if focus {
            // SAFETY: plain call.
            unsafe {
                SetTextColor(dc, TEXT);
                DrawFocusRect(dc, &item.rcItem);
            }
        }
    }
}

pub fn open() {
    if PICKER.with_borrow(|p| p.is_none()) {
        make();
    }
    PICKER.with_borrow_mut(|p| p.iter_mut().for_each(|p| p.scene = picked()));
    if let Some(window) = PICKER.with_borrow(|p| p.as_ref().map(|p| p.window)) {
        // SAFETY: plain calls, on the thread of the window.
        unsafe {
            ShowWindow(window, SW_SHOWNORMAL);
            SetForegroundWindow(window);
        }
    }
}

fn make() {
    let rows = SCENES.len().div_ceil(ACROSS) as i32;
    // SAFETY: plain calls on this thread; texts live until they are copied.
    unsafe {
        let dpi = GetDpiForSystem();
        let dpr = dpi as f64 / 96.;
        let px = |points: i32| (points as f64 * dpr).round() as i32;
        let program = GetModuleHandleW(null());
        let style = WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX | WS_CLIPCHILDREN;
        let width = SIDE + EDGE * 2 + CARD.0 * ACROSS as i32 + GAP * (ACROSS as i32 - 1);
        let mut size = RECT { left: 0, top: 0, right: px(width), bottom: px(TOP + rows * HIGH + (rows - 1) * GAP + EDGE / 2) };
        AdjustWindowRectExForDpi(&mut size, style, 0, 0, dpi);
        let (w, h) = (size.right - size.left, size.bottom - size.top);
        let (x, y) = ((GetSystemMetrics(SM_CXSCREEN) - w) / 2, (GetSystemMetrics(SM_CYSCREEN) - h) / 2);
        let window = CreateWindowExW(0, CLASS, w!("Pixel Valley"), style, x.max(0), y.max(0), w, h, null_mut(), null_mut(), program, null());
        if window.is_null() {
            return;
        }
        let dark = 1;
        DwmSetWindowAttribute(window, DWMWA_USE_IMMERSIVE_DARK_MODE as u32, (&dark as *const i32).cast(), 4);
        let button = |title: &str, id: usize, w: i32, h: i32| {
            let style = WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_OWNERDRAW as u32;
            CreateWindowExW(0, w!("BUTTON"), wide(title).as_ptr(), style, 0, 0, px(w), px(h), window, id as HMENU, program, null())
        };
        for (i, name) in GROUPS.iter().enumerate() {
            let group = button(name, GROUP + i, SIDE - 20, 34);
            SetWindowPos(group, null_mut(), px(10), px(24 + i as i32 * 38), 0, 0, SWP_NOSIZE | SWP_NOZORDER);
        }
        let card = |(i, kind): (usize, &crate::scenes::Kind)| {
            (button(&format!("{}, {}", kind.name, kind.line), SCENE + i, CARD.0, HIGH), Preview::new(kind, hour()))
        };
        let cards = SCENES.iter().enumerate().map(card).collect();
        let font = |points: i32, weight: FONT_WEIGHT| {
            CreateFontW(-px(points), 0, 0, 0, weight as i32, 0, 0, 0, DEFAULT_CHARSET as u32, OUT_DEFAULT_PRECIS as u32, CLIP_DEFAULT_PRECIS as u32, CLEARTYPE_QUALITY as u32, 0, w!("Segoe UI"))
        };
        let fonts = [font(24, FW_SEMIBOLD), font(14, FW_SEMIBOLD), font(13, FW_NORMAL)];
        PICKER.set(Some(Picker { window, cards, group: 0, scene: picked(), dpr, fonts }));
    }
    show_group(0);
}

/// Only the scenes of one group, from the first place on.
fn show_group(group: usize) {
    let Some((window, cards, places)) = PICKER.with_borrow_mut(|p| {
        let p = p.as_mut()?;
        p.group = group;
        let cards: Vec<HWND> = p.cards.iter().map(|c| c.0).collect();
        let place = |n: usize| {
            let (x, y) = ((n % ACROSS) as i32, (n / ACROSS) as i32);
            (p.px(SIDE + EDGE + x * (CARD.0 + GAP)), p.px(TOP + y * (HIGH + GAP)))
        };
        Some((p.window, cards, (0..SCENES.len()).map(place).collect::<Vec<_>>()))
    }) else {
        return;
    };
    let mut places = places.into_iter();
    for (card, kind) in cards.into_iter().zip(&SCENES) {
        // SAFETY: plain calls, on the thread of the windows.
        unsafe {
            if group == 0 || kind.group == GROUPS[group] {
                let (x, y) = places.next().unwrap_or_default();
                SetWindowPos(card, null_mut(), x, y, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOCOPYBITS | SWP_SHOWWINDOW);
            } else {
                ShowWindow(card, SW_HIDE);
            }
        }
    }
    // SAFETY: plain call.
    unsafe { RedrawWindow(window, null(), null_mut(), RDW_INVALIDATE | RDW_ERASE | RDW_ALLCHILDREN) };
}

/// The next frame of every card that can be seen.
pub fn draw(calm: bool) {
    PICKER.with_borrow_mut(|p| {
        let Some(p) = p else { return };
        // SAFETY: plain calls about windows of this thread; none of them sends a message.
        unsafe {
            if calm || IsWindowVisible(p.window) == 0 || IsIconic(p.window) != 0 {
                return;
            }
            let mut at: POINT = zeroed();
            GetCursorPos(&mut at);
            let under = WindowFromPoint(at);
            let hour = hour();
            for i in 0..p.cards.len() {
                let button = p.cards[i].0;
                if IsWindowVisible(button) == 0 {
                    continue;
                }
                p.cards[i].1.step(hour, FRAME, button == under);
                let dc = GetDC(button);
                p.picture(dc, i);
                ReleaseDC(button, dc);
            }
        }
    });
}

/// Tab, the arrows, Enter and Escape, when they are for this window.
pub fn is_for_keys(message: &MSG) -> bool {
    let window = PICKER.with_borrow(|p| p.as_ref().map(|p| p.window));
    // SAFETY: a message that was just taken, and a window of this thread.
    window.is_some_and(|window| unsafe { IsDialogMessageW(window, message) } != 0)
}

pub unsafe extern "system" fn on_message(window: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match message {
        WM_DRAWITEM => PICKER.with_borrow(|p| {
            if let Some(p) = p {
                // The system sends a pointer to this structure with this message.
                p.button(&*(l as *const DRAWITEMSTRUCT));
            }
        }),
        WM_COMMAND => {
            let id = w & 0xffff;
            if id == IDCANCEL as usize {
                DestroyWindow(window);
            } else if let Some(kind) = id.checked_sub(SCENE).and_then(|i| SCENES.get(i)) {
                PICKER.with_borrow_mut(|p| p.iter_mut().for_each(|p| p.scene = kind.id));
                pick(kind.id);
                RedrawWindow(window, null(), null_mut(), RDW_INVALIDATE | RDW_ALLCHILDREN);
            } else if (GROUP..GROUP + GROUPS.len()).contains(&id) {
                show_group(id - GROUP);
            }
        }
        WM_ERASEBKGND => return 1,
        WM_PAINT => {
            let mut paint: PAINTSTRUCT = zeroed();
            let dc = BeginPaint(window, &mut paint);
            PICKER.with_borrow(|p| {
                let Some(p) = p else { return };
                let mut area: RECT = zeroed();
                GetClientRect(window, &mut area);
                for (colour, left) in [(SIDEBAR, 0), (GROUND, p.px(SIDE))] {
                    let brush = CreateSolidBrush(colour);
                    FillRect(dc, &RECT { left, ..area }, brush);
                    DeleteObject(brush);
                }
                p.text(dc, GROUPS[p.group], 0, TEXT, SIDE + EDGE - 1, 22);
            });
            EndPaint(window, &paint);
        }
        WM_DESTROY => {
            if let Some(p) = PICKER.take() {
                p.fonts.iter().for_each(|font| {
                    DeleteObject(*font);
                });
            }
        }
        _ => return DefWindowProcW(window, message, w, l),
    }
    0
}
