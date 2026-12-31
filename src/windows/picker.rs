//! The window to choose a scene in: groups at the side, and a card for each scene, alive.
//! Its parts are buttons of the system that are drawn here, so the keyboard and Narrator know them.

use super::{hour, pick, picked, stretch, wide};
use crate::scenes::{clock, Preview, CARD, FRAME, GROUPS, SCENES};
use std::cell::RefCell;
use std::mem::{size_of, zeroed};
use std::ptr::{null, null_mut};
use windows_sys::core::{w, PCWSTR};
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Dwm::*;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Controls::*;
use windows_sys::Win32::UI::HiDpi::{AdjustWindowRectExForDpi, GetDpiForSystem};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetKeyState, SetFocus, VK_CONTROL, VK_LBUTTON};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

pub const CLASS: PCWSTR = w!("RustWallpapersPicker");
/// The part of it that has the cards, and goes up and down.
pub const LIST: PCWSTR = w!("RustWallpapersCards");

// Numbers of the buttons.
const GROUP: usize = 100;
const SCENE: usize = 200;
const HOUR: usize = 300;
const SEARCH: usize = 301;
/// Steps of the slider to an hour.
const STEPS: f64 = 4.;
/// Not in windows-sys.
const TBM_GETPOS: u32 = WM_USER;

// In points.
const SIDE: i32 = 180;
const EDGE: i32 = 28;
const GAP: i32 = 22;
const TOP: i32 = 72;
/// Where the groups begin, under the search, and the place of that.
const FIRST: i32 = 66;
const FIELD: RECT = RECT { left: 10, top: 20, right: SIDE - 10, bottom: 52 };
const ACROSS: usize = 3;
const HIGH: i32 = CARD.1 + 50;
/// Points of cards that are seen at once: a part of the third row says that there is more.
const SEEN: i32 = 2 * (HIGH + GAP) + 64;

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
    list: HWND,
    cards: Vec<(HWND, Preview)>,
    group: usize,
    search: HWND,
    /// Nothing was found.
    none: bool,
    scene: &'static str,
    /// The hour on the cards, for whoever wants to see a scene at another: now, each time it opens.
    hour: f64,
    slider: HWND,
    /// Still pictures are drawn once for each hour.
    fresh: bool,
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

    /// Where the hour is written.
    fn time(&self) -> RECT {
        let right = SIDE + EDGE + CARD.0 * ACROSS as i32 + GAP * (ACROSS as i32 - 1) - 190;
        RECT { left: self.px(right - 44), top: self.px(24), right: self.px(right), bottom: self.px(52) }
    }

    /// The slider: a thin line, and a round thumb. Says whether the system is to draw the rest.
    fn slide(&self, part: &NMCUSTOMDRAW) -> u32 {
        if part.dwDrawStage == CDDS_PREPAINT {
            return CDRF_NOTIFYITEMDRAW;
        }
        if part.dwDrawStage != CDDS_ITEMPREPAINT {
            return CDRF_DODEFAULT;
        }
        let RECT { left, top, right, bottom } = part.rc;
        let middle = (top + bottom) / 2;
        // SAFETY: what is made here is let go of here.
        unsafe {
            let colour = if part.dwItemSpec == TBCD_THUMB as usize { TEXT } else { LIT };
            let (brush, pen) = (CreateSolidBrush(colour), GetStockObject(NULL_PEN));
            let old = (SelectObject(part.hdc, brush), SelectObject(part.hdc, pen));
            if part.dwItemSpec == TBCD_THUMB as usize {
                let (across, half) = ((left + right) / 2, self.px(7));
                Ellipse(part.hdc, across - half, middle - half, across + half + 1, middle + half + 1);
            } else if part.dwItemSpec == TBCD_CHANNEL as usize {
                let half = self.px(2);
                RoundRect(part.hdc, left, middle - half, right + 1, middle + half + 1, half * 2, half * 2);
            }
            SelectObject(part.hdc, old.0);
            SelectObject(part.hdc, old.1);
            DeleteObject(brush);
        }
        CDRF_SKIPDEFAULT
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
            show_hour(hour());
            if !text().is_empty() {
                show_group(0);
            }
            if let Some((slider, hour)) = PICKER.with_borrow(|p| p.as_ref().map(|p| (p.slider, p.hour))) {
                SendMessageW(slider, TBM_SETPOS, 1, (hour * STEPS) as LPARAM);
            }
            ShowWindow(window, SW_SHOWNORMAL);
            SetForegroundWindow(window);
        }
    }
}

/// Puts every card at this hour.
fn show_hour(hour: f64) {
    let Some((window, time)) = PICKER.with_borrow_mut(|p| {
        let p = p.as_mut()?;
        (p.hour, p.fresh) = (hour, true);
        Some((p.window, p.time()))
    }) else {
        return;
    };
    // SAFETY: plain call.
    unsafe { InvalidateRect(window, &time, 0) };
}

fn make() {
    let seen = SEEN.min(list_height(SCENES.len()));
    // SAFETY: plain calls on this thread; texts live until they are copied.
    unsafe {
        let dpi = GetDpiForSystem();
        let dpr = dpi as f64 / 96.;
        let px = |points: i32| (points as f64 * dpr).round() as i32;
        let program = GetModuleHandleW(null());
        let style = WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX | WS_CLIPCHILDREN;
        let width = SIDE + EDGE * 2 + CARD.0 * ACROSS as i32 + GAP * (ACROSS as i32 - 1);
        let mut size = RECT { left: 0, top: 0, right: px(width), bottom: px(TOP + seen) };
        AdjustWindowRectExForDpi(&mut size, style, 0, 0, dpi);
        let (w, h) = (size.right - size.left, size.bottom - size.top);
        let (x, y) = ((GetSystemMetrics(SM_CXSCREEN) - w) / 2, (GetSystemMetrics(SM_CYSCREEN) - h) / 2);
        let window = CreateWindowExW(0, CLASS, w!("Rust Wallpapers"), style, x.max(0), y.max(0), w, h, null_mut(), null_mut(), program, null());
        if window.is_null() {
            return;
        }
        let dark = 1;
        DwmSetWindowAttribute(window, DWMWA_USE_IMMERSIVE_DARK_MODE as u32, (&dark as *const i32).cast(), 4);
        let list = CreateWindowExW(
            WS_EX_CONTROLPARENT, LIST, null(), WS_CHILD | WS_VISIBLE | WS_VSCROLL | WS_CLIPCHILDREN,
            px(SIDE), px(TOP), px(width - SIDE), px(seen), window, null_mut(), program, null(),
        );
        let button = |parent: HWND, title: &str, id: usize, w: i32, h: i32| {
            // With BS_NOTIFY it says when the keyboard comes to it.
            let style = WS_CHILD | WS_VISIBLE | WS_TABSTOP | (BS_OWNERDRAW | BS_NOTIFY) as u32;
            CreateWindowExW(0, w!("BUTTON"), wide(title).as_ptr(), style, 0, 0, px(w), px(h), parent, id as HMENU, program, null())
        };
        // First, so the keyboard comes to it first. Its ground is drawn by the window.
        let search = CreateWindowExW(
            0, WC_EDITW, null(), WS_CHILD | WS_VISIBLE | WS_TABSTOP | ES_AUTOHSCROLL as u32,
            px(FIELD.left + 10), px(FIELD.top + 7), px(FIELD.right - FIELD.left - 20), px(18), window, SEARCH as HMENU, program, null(),
        );
        for (i, name) in GROUPS.iter().enumerate() {
            let group = button(window, name, GROUP + i, SIDE - 20, 34);
            SetWindowPos(group, null_mut(), px(10), px(FIRST + i as i32 * 38), 0, 0, SWP_NOSIZE | SWP_NOZORDER);
        }
        // The kind of the system, for the keyboard and Narrator; `slide` draws it.
        let kinds = INITCOMMONCONTROLSEX { dwSize: size_of::<INITCOMMONCONTROLSEX>() as u32, dwICC: ICC_BAR_CLASSES };
        InitCommonControlsEx(&kinds);
        let slider = CreateWindowExW(
            0, TRACKBAR_CLASSW, w!("Hour of the day"), WS_CHILD | WS_VISIBLE | WS_TABSTOP | TBS_NOTICKS,
            px(width - EDGE - 184), px(24), px(184), px(28), window, HOUR as HMENU, program, null(),
        );
        SendMessageW(slider, TBM_SETRANGE, 0, ((24. * STEPS) as LPARAM) << 16);
        SendMessageW(slider, TBM_SETPAGESIZE, 0, STEPS as LPARAM);
        let card = |(i, kind): (usize, &crate::scenes::Kind)| {
            (button(list, &format!("{}, {}", kind.name, kind.line), SCENE + i, CARD.0, HIGH), Preview::new(kind, hour()))
        };
        let cards = SCENES.iter().enumerate().map(card).collect();
        let font = |points: i32, weight: FONT_WEIGHT| {
            CreateFontW(-px(points), 0, 0, 0, weight as i32, 0, 0, 0, DEFAULT_CHARSET as u32, OUT_DEFAULT_PRECIS as u32, CLIP_DEFAULT_PRECIS as u32, CLEARTYPE_QUALITY as u32, 0, w!("Segoe UI"))
        };
        let fonts = [font(24, FW_SEMIBOLD), font(14, FW_SEMIBOLD), font(13, FW_NORMAL)];
        SendMessageW(search, WM_SETFONT, fonts[2] as WPARAM, 0);
        SendMessageW(search, EM_SETCUEBANNER, 1, w!("Search") as LPARAM);
        PICKER.set(Some(Picker { window, list, cards, group: 0, search, none: false, scene: picked(), hour: hour(), slider, fresh: true, dpr, fonts }));
    }
    show_group(0);
}

/// Only the scenes of one group.
fn show_group(group: usize) {
    if let Some(search) = PICKER.with_borrow(|p| p.as_ref().map(|p| p.search)) {
        // SAFETY: plain call. It answers with EN_CHANGE, and that shows all of them for a moment.
        unsafe { SetWindowTextW(search, w!("")) };
    }
    show(group, "");
}

/// What there is to look for.
fn text() -> String {
    let Some(search) = PICKER.with_borrow(|p| p.as_ref().map(|p| p.search)) else { return String::new() };
    let mut text = [0; 100];
    // SAFETY: no more is written than there is room for.
    let long = unsafe { GetWindowTextW(search, text.as_mut_ptr(), text.len() as i32) };
    String::from_utf16_lossy(&text[..long.max(0) as usize])
}

/// The scenes that are looked for, from the first place on.
fn show(group: usize, text: &str) {
    let count = SCENES.iter().filter(|kind| kind.is_in(group, text)).count();
    let Some((window, list, cards, places)) = PICKER.with_borrow_mut(|p| {
        let p = p.as_mut()?;
        (p.group, p.none, p.fresh) = (group, count == 0, true);
        let cards: Vec<HWND> = p.cards.iter().map(|c| c.0).collect();
        let place = |n: usize| {
            let (x, y) = ((n % ACROSS) as i32, (n / ACROSS) as i32);
            (p.px(EDGE + x * (CARD.0 + GAP)), p.px(y * (HIGH + GAP)))
        };
        Some((p.window, p.list, cards, (0..count).map(place).collect::<Vec<_>>()))
    }) else {
        return;
    };
    scroll_to(list, 0);
    let mut places = places.into_iter();
    for (card, kind) in cards.into_iter().zip(&SCENES) {
        // SAFETY: plain calls, on the thread of the windows.
        unsafe {
            if kind.is_in(group, text) {
                let (x, y) = places.next().unwrap_or_default();
                SetWindowPos(card, null_mut(), x, y, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOCOPYBITS | SWP_SHOWWINDOW);
            } else {
                ShowWindow(card, SW_HIDE);
            }
        }
    }
    set_range(list, count);
    // SAFETY: plain call.
    unsafe { RedrawWindow(window, null(), null_mut(), RDW_INVALIDATE | RDW_ERASE | RDW_ALLCHILDREN) };
}

/// How high the rows of so many cards are.
const fn list_height(cards: usize) -> i32 {
    cards.div_ceil(ACROSS) as i32 * (HIGH + GAP) - GAP / 2
}

fn dpr() -> f64 {
    PICKER.with_borrow(|p| p.as_ref().map_or(1., |p| p.dpr))
}

fn scroll_info(list: HWND, mask: SCROLLINFO_MASK) -> SCROLLINFO {
    // SAFETY: a plain structure with its size in it, for the system to fill.
    unsafe {
        let mut info: SCROLLINFO = zeroed();
        info.cbSize = size_of::<SCROLLINFO>() as u32;
        info.fMask = mask;
        GetScrollInfo(list, SB_VERT, &mut info);
        info
    }
}

/// So much there is to scroll through; the bar goes away when there is nothing.
fn set_range(list: HWND, cards: usize) {
    let dpr = dpr();
    // SAFETY: plain calls about a window of this thread.
    unsafe {
        let mut area: RECT = zeroed();
        GetClientRect(list, &mut area);
        let mut info: SCROLLINFO = zeroed();
        info.cbSize = size_of::<SCROLLINFO>() as u32;
        info.fMask = SIF_RANGE | SIF_PAGE;
        info.nMax = (list_height(cards) as f64 * dpr) as i32;
        info.nPage = area.bottom as u32;
        SetScrollInfo(list, SB_VERT, &info, 1);
    }
}

fn scroll_to(list: HWND, place: i32) {
    let old = scroll_info(list, SIF_POS).nPos;
    // SAFETY: plain calls about a window of this thread. The system keeps the place within the range.
    unsafe {
        let mut info: SCROLLINFO = zeroed();
        info.cbSize = size_of::<SCROLLINFO>() as u32;
        info.fMask = SIF_POS;
        info.nPos = place;
        SetScrollInfo(list, SB_VERT, &info, 1);
        let new = scroll_info(list, SIF_POS).nPos;
        if new != old {
            ScrollWindowEx(list, 0, old - new, null(), null(), null_mut(), null_mut(), SW_SCROLLCHILDREN | SW_INVALIDATE | SW_ERASE);
            UpdateWindow(list);
        }
    }
}

pub unsafe extern "system" fn on_list_message(list: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    // Not `dpr` for every message: some come in the middle of something.
    let row = || (40. * dpr()) as i32;
    match message {
        WM_VSCROLL => {
            let (info, row) = (scroll_info(list, SIF_ALL), row());
            match (w & 0xffff) as i32 {
                SB_LINEUP => scroll_to(list, info.nPos - row),
                SB_LINEDOWN => scroll_to(list, info.nPos + row),
                SB_PAGEUP => scroll_to(list, info.nPos - info.nPage as i32),
                SB_PAGEDOWN => scroll_to(list, info.nPos + info.nPage as i32),
                SB_THUMBTRACK | SB_THUMBPOSITION => scroll_to(list, info.nTrackPos),
                _ => {}
            }
        }
        WM_MOUSEWHEEL => {
            let turned = (w >> 16) as u16 as i16 as i32;
            scroll_to(list, scroll_info(list, SIF_POS).nPos - turned * row() * 2 / 120);
        }
        WM_COMMAND => {
            // The keyboard came to a card: it is to be seen, all of it. Not under a click, which would miss.
            if (w >> 16) as u32 == BN_SETFOCUS && GetKeyState(VK_LBUTTON as i32) >= 0 {
                let (mut card, mut area): (RECT, RECT) = (zeroed(), zeroed());
                GetWindowRect(l as HWND, &mut card);
                GetWindowRect(list, &mut area);
                let place = scroll_info(list, SIF_POS).nPos;
                if card.top < area.top {
                    scroll_to(list, place + card.top - area.top);
                } else if card.bottom > area.bottom {
                    scroll_to(list, place + card.bottom - area.bottom);
                }
            }
            return SendMessageW(GetParent(list), message, w, l);
        }
        WM_DRAWITEM => return SendMessageW(GetParent(list), message, w, l),
        WM_ERASEBKGND => {
            let mut area: RECT = zeroed();
            GetClientRect(list, &mut area);
            let brush = CreateSolidBrush(GROUND);
            FillRect(w as HDC, &area, brush);
            DeleteObject(brush);
            return 1;
        }
        _ => return DefWindowProcW(list, message, w, l),
    }
    0
}

/// The next frame of every card that can be seen.
pub fn draw(calm: bool) {
    // SAFETY: plain calls. This one asks the windows under the pointer, so before anything is borrowed.
    let under = unsafe {
        let mut at: POINT = zeroed();
        GetCursorPos(&mut at);
        WindowFromPoint(at)
    };
    PICKER.with_borrow_mut(|p| {
        let Some(p) = p else { return };
        // SAFETY: plain calls about windows of this thread; none of them sends a message.
        unsafe {
            if (calm && !p.fresh) || IsWindowVisible(p.window) == 0 || IsIconic(p.window) != 0 {
                return;
            }
            let fresh = std::mem::take(&mut p.fresh);
            for i in 0..p.cards.len() {
                let button = p.cards[i].0;
                if !fresh && IsWindowVisible(button) == 0 {
                    continue;
                }
                let dc = GetDC(button);
                let mut seen: RECT = zeroed();
                // Not those that are scrolled away, but for a new hour.
                if GetClipBox(dc, &mut seen) != NULLREGION || fresh {
                    p.cards[i].1.step(p.hour, if calm { 0. } else { FRAME }, !calm && button == under);
                    p.picture(dc, i);
                }
                ReleaseDC(button, dc);
            }
        }
    });
}

/// Tab, the arrows, Enter and Escape, when they are for this window, and Ctrl+F.
pub fn is_for_keys(message: &MSG) -> bool {
    let window = PICKER.with_borrow(|p| p.as_ref().map(|p| p.window));
    let search = PICKER.with_borrow(|p| p.as_ref().map(|p| p.search));
    if let (Some(window), Some(search)) = (window, search) {
        // SAFETY: plain calls about windows of this thread.
        unsafe {
            let here = message.hwnd == window || IsChild(window, message.hwnd) != 0;
            if here && message.message == WM_KEYDOWN && message.wParam == b'F' as usize && GetKeyState(VK_CONTROL as i32) < 0 {
                SetFocus(search);
                return true;
            }
        }
    }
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
            if id == SEARCH && (w >> 16) as u32 == EN_CHANGE {
                show(0, &text());
            }
            if (w >> 16) as u32 != BN_CLICKED {
                return 0;
            }
            if id == IDCANCEL as usize {
                // Escape first takes back what was looked for.
                if text().is_empty() {
                    DestroyWindow(window);
                } else {
                    show_group(0);
                }
            } else if let Some(kind) = id.checked_sub(SCENE).and_then(|i| SCENES.get(i)) {
                PICKER.with_borrow_mut(|p| p.iter_mut().for_each(|p| p.scene = kind.id));
                pick(kind.id);
                RedrawWindow(window, null(), null_mut(), RDW_INVALIDATE | RDW_ALLCHILDREN);
            } else if (GROUP..GROUP + GROUPS.len()).contains(&id) {
                show_group(id - GROUP);
            }
        }
        WM_HSCROLL if l != 0 => show_hour(SendMessageW(l as HWND, TBM_GETPOS, 0, 0) as f64 / STEPS),
        WM_NOTIFY => {
            // The system sends a pointer to this structure, or to one that starts with it, with this message.
            let from = &*(l as *const NMHDR);
            if from.idFrom == HOUR && from.code == NM_CUSTOMDRAW {
                return PICKER.with_borrow(|p| p.as_ref().map_or(CDRF_DODEFAULT, |p| p.slide(&*(l as *const NMCUSTOMDRAW)))) as LRESULT;
            }
        }
        WM_CTLCOLOREDIT => {
            SetTextColor(w as HDC, TEXT);
            SetBkColor(w as HDC, LIT);
            SetDCBrushColor(w as HDC, LIT);
            return GetStockObject(DC_BRUSH) as LRESULT;
        }
        // What is behind the slider.
        WM_CTLCOLORSTATIC => {
            SetDCBrushColor(w as HDC, GROUND);
            return GetStockObject(DC_BRUSH) as LRESULT;
        }
        // The wheel turns where the keyboard is, and that can be at the side.
        WM_MOUSEWHEEL => {
            if let Some(list) = PICKER.with_borrow(|p| p.as_ref().map(|p| p.list)) {
                SendMessageW(list, message, w, l);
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
                let (brush, pen) = (CreateSolidBrush(LIT), GetStockObject(NULL_PEN));
                let old = (SelectObject(dc, brush), SelectObject(dc, pen));
                RoundRect(dc, p.px(FIELD.left), p.px(FIELD.top), p.px(FIELD.right) + 1, p.px(FIELD.bottom) + 1, p.px(10), p.px(10));
                SelectObject(dc, old.0);
                SelectObject(dc, old.1);
                DeleteObject(brush);
                p.text(dc, if p.none { "No scene found" } else { GROUPS[p.group] }, 0, TEXT, SIDE + EDGE - 1, 22);
                let (mut place, time) = (p.time(), wide(&clock(p.hour)));
                let old = SelectObject(dc, p.fonts[2]);
                SetTextColor(dc, QUIET);
                DrawTextW(dc, time.as_ptr(), -1, &mut place, DT_RIGHT | DT_VCENTER | DT_SINGLELINE);
                SelectObject(dc, old);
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
