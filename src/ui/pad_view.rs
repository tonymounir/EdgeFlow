//! A drawing of the touchpad with its eight sections, and under it a table of the gestures with three to
//! five fingers. Click a section or a gesture to select it.
//! Fingers currently on the real touchpad are shown as dots, so you can see where the zones are.

use std::cell::Cell;

use windows::core::w;
use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Controls::WM_MOUSELEAVE;
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::Input::KeyboardAndMouse::{TrackMouseEvent, TME_LEAVE, TRACKMOUSEEVENT};
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::app;
use crate::geometry::{self, Pt, Rect};
use crate::labels;
use crate::settings::{ClickAction, Section, Settings, SlideAction};

pub const CLASS: windows::core::PCWSTR = w!("EdgeFlowPadView");
/// Sent to the parent when something was clicked; `selected` and `selected_half` say what.
pub const WM_PAD_CLICKED: u32 = WM_APP + 10;

const ACCENT: (u8, u8, u8) = (7, 115, 104);
/// Outline of a section the chosen app has its own settings for (EdgeFlow's orange).
const OWN: (u8, u8, u8) = (230, 120, 0);

const TIMER_REPAINT: usize = 1;

thread_local! {
    static SELECTED: Cell<Section> = const { Cell::new(Section::Right) };
    /// The second half of the selected edge is chosen (only matters when it is split).
    static SELECTED_HALF: Cell<bool> = const { Cell::new(false) };
    static HOVER: Cell<Option<Spot>> = const { Cell::new(None) };
    static PAD: Cell<isize> = const { Cell::new(0) };
    static REPAINT_PENDING: Cell<bool> = const { Cell::new(false) };
    static TRACKING: Cell<bool> = const { Cell::new(false) };
}

pub fn selected() -> Section {
    SELECTED.with(|s| s.get())
}

/// Whether the second half of the selected edge is chosen (bottom of left/right, right of top/bottom).
pub fn selected_half() -> bool {
    SELECTED_HALF.with(|h| h.get())
}

pub fn select_half(second: bool) {
    SELECTED_HALF.with(|h| h.set(second));
}

/// A clickable place: a section or gesture, and for a split edge which half.
#[derive(Clone, Copy, PartialEq)]
struct Spot {
    section: Section,
    second: bool,
}

/// The gesture table: a line of column titles, then a row for three, four and five fingers.
const TABLE_TITLES: f32 = 26.0;
const TABLE_ROW: f32 = 26.0;
const TABLE_NAMES: f32 = 114.0;
const TABLE_HEIGHT: f32 = TABLE_TITLES + 4.0 * TABLE_ROW + 6.0;

/// Where a cell of the table is. Row 0 has the titles, column 0 the numbers of fingers.
fn table_cell(client: &RECT, scale: f32, row: i32, column: i32) -> RECT {
    let side = 12.0 * scale;
    let top = client.bottom as f32 - TABLE_HEIGHT * scale;
    let names = TABLE_NAMES * scale;
    let w = (client.right as f32 - 2.0 * side - names) / 3.0;
    let x = |c: i32| if c == 0 { side } else { side + names + w * (c - 1) as f32 };
    let y = |r: i32| {
        if r == 0 {
            top
        } else {
            top + (TABLE_TITLES + TABLE_ROW * (r - 1) as f32) * scale
        }
    };
    RECT {
        left: x(column) as i32,
        top: y(row) as i32,
        right: x(column + 1) as i32,
        bottom: y(row + 1) as i32,
    }
}

pub fn register() {
    unsafe {
        let instance = GetModuleHandleW(None).unwrap_or_default();
        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(wnd_proc),
            hInstance: instance.into(),
            lpszClassName: CLASS,
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            ..Default::default()
        };
        RegisterClassExW(&wc);
    }
}

fn rgb(r: u8, g: u8, b: u8) -> COLORREF {
    COLORREF(r as u32 | (g as u32) << 8 | (b as u32) << 16)
}

/// The touchpad outline: a 1.6:1 rounded rectangle centered in the control.

pub fn select(s: Section) {
    SELECTED.with(|a| a.set(s));
    select_half(false);
}
pub fn search_name(s: Section, st: &Settings) -> String {
    let desc = if s.is_gesture() {
        gesture_summary(s, st)
    } else {
        summary(s, st, false)
    };
    format!(
        "{} {} {} {}",
        s.name(),
        desc,
        labels::slide_long(st.section(s).slide),
        s.key()
    )
}
// The editor expands slim hardware strips into legible targets. The engine
// still uses the physical dimensions in geometry. Map contacts into the same
// visual rectangles used for both drawing and hit testing.
struct Diagram {
    frame: RECT,
    middle: RECT,
    gap: i32,
}
impl Diagram {
    fn new(client: RECT, scale: f32, st: &Settings) -> Self {
        let p = |v: f32| (v * scale).round() as i32;
        let free = (client.bottom - p(TABLE_HEIGHT + 56.)).max(p(58.));
        let width = (client.right - p(42.)).min(p(840.)).min((free * 3).max(p(395.)));
        let height = (width * 45 / 100).max(free.min(width * 64 / 100)).min(free);
        let left = (client.right - width) / 2;
        let top = p(9.) + (free - height) / 2;
        let frame = RECT {
            left,
            top,
            right: left + width,
            bottom: top + height,
        };
        let gap = p(if height < p(170.) { 4. } else { 7. }).max(2);
        let dx = (width as f64 * (0.175 + 0.16 * st.corner_size + 0.21 * st.edge_depth)) as i32;
        let dy = (height as f64 * (0.169 + 0.15 * st.corner_size + 0.27 * st.edge_depth)) as i32;
        let middle = RECT {
            left: left + dx,
            top: top + dy,
            right: left + width - dx,
            bottom: top + height - dy,
        };
        Self { frame, middle, gap }
    }
    fn zone(&self, s: Section, split: bool, second: bool) -> RECT {
        use Section::*;
        let (f, m, g) = (self.frame, self.middle, self.gap);
        let (mut left, mut right) = match s {
            Left | TopLeft | BottomLeft => (f.left + g, m.left - g / 2),
            Right | TopRight | BottomRight => (m.right + g - g / 2, f.right - g),
            _ => (m.left + g - g / 2, m.right - g / 2),
        };
        let (mut top, mut bottom) = match s {
            Top | TopLeft | TopRight => (f.top + g, m.top - g / 2),
            Bottom | BottomLeft | BottomRight => (m.bottom + g - g / 2, f.bottom - g),
            _ => (m.top + g - g / 2, m.bottom - g / 2),
        };
        if split {
            if s.is_vertical() {
                let mid = (top + bottom) / 2;
                if second {
                    top = mid + g - g / 2
                } else {
                    bottom = mid - g / 2
                }
            } else {
                let mid = (left + right) / 2;
                if second {
                    left = mid + g - g / 2
                } else {
                    right = mid - g / 2
                }
            }
        }
        RECT {
            left,
            top,
            right,
            bottom,
        }
    }
    fn zones<'a>(&'a self, st: &'a Settings) -> impl Iterator<Item = (Spot, RECT)> + 'a {
        geometry::ALL.into_iter().flat_map(move |section| {
            let split = !section.is_corner() && st.section(section).second_half.is_some();
            (0..if split { 2 } else { 1 }).map(move |i| {
                let second = i == 1;
                (Spot { section, second }, self.zone(section, split, second))
            })
        })
    }
    fn hit(&self, st: &Settings, x: i32, y: i32) -> Option<Spot> {
        self.zones(st)
            .find(|(_, r)| (r.left..r.right).contains(&x) && (r.top..r.bottom).contains(&y))
            .map(|v| v.0)
    }
    fn contact(&self, st: &Settings, p: Pt) -> (f32, f32) {
        let d = st.edge_depth as f32;
        let (b, r) = if let Some(s) = geometry::hit(p, st) {
            let split = !s.is_corner() && st.section(s).second_half.is_some();
            let second = split && geometry::in_second_half(s, p);
            let b = if split {
                geometry::half_bounds(s, st, second)
            } else {
                geometry::bounds(s, st)
            };
            (b, self.zone(s, split, second))
        } else {
            (
                Rect {
                    x: d,
                    y: d,
                    w: 1. - 2. * d,
                    h: 1. - 2. * d,
                },
                self.middle,
            )
        };
        let x = (p.x - b.x) / b.w;
        let y = 1. - (p.y - b.y) / b.h;
        (
            r.left as f32 + x.clamp(0., 1.) * (r.right - r.left - 1) as f32,
            r.top as f32 + y.clamp(0., 1.) * (r.bottom - r.top - 1) as f32,
        )
    }
}
#[test]
fn diagram_clicks_match_contacts() {
    for (w, h, scale) in [(450, 356, 1.), (680, 492, 1.), (851, 615, 1.25), (1300, 940, 2.)] {
        for (corner, edge) in [(0.08, 0.05), (0.2, 0.1), (0.3, 0.25)] {
            let mut st = Settings {
                corner_size: corner,
                edge_depth: edge,
                ..Default::default()
            };
            for split in [false, true] {
                for s in geometry::ALL {
                    if !s.is_corner() {
                        st.section_mut(s).set_split(split);
                    }
                }
                let d = Diagram::new(
                    RECT {
                        left: 0,
                        top: 0,
                        right: w,
                        bottom: h,
                    },
                    scale,
                    &st,
                );
                assert_eq!(d.zones(&st).count(), if split { 12 } else { 8 });
                assert!(d.hit(&st, w / 2, (d.middle.top + d.middle.bottom) / 2).is_none());
                for (spot, r) in d.zones(&st) {
                    assert!(r.right > r.left && r.bottom > r.top);
                    let s = spot.section;
                    let b = if split && !s.is_corner() {
                        geometry::half_bounds(s, &st, spot.second)
                    } else {
                        geometry::bounds(s, &st)
                    };
                    let (x, y) = d.contact(&st, Pt::new(b.x + b.w / 2., b.y + b.h / 2.));
                    assert!(d.hit(&st, x.round() as i32, y.round() as i32) == Some(spot));
                    assert!(d.hit(&st, (r.left + r.right) / 2, (r.top + r.bottom) / 2) == Some(spot));
                }
            }
        }
    }
}
unsafe fn tile(dc: HDC, r: RECT, radius: i32, color: COLORREF, line: COLORREF) {
    let b = SelectObject(dc, GetStockObject(DC_BRUSH));
    let p = SelectObject(dc, GetStockObject(DC_PEN));
    SetDCBrushColor(dc, color);
    SetDCPenColor(dc, line);
    let _ = RoundRect(dc, r.left, r.top, r.right, r.bottom, radius, radius);
    SelectObject(dc, p);
    SelectObject(dc, b);
}
fn symbol(s: Section, st: &Settings, second: bool) -> &'static str {
    let v = st.section(s);
    if s.is_corner() {
        return match v.corner_actions().next().map(|c| c.action) {
            Some(ClickAction::Lock) => "\u{E72E}",
            Some(ClickAction::PlayPause) => "\u{E768}",
            Some(ClickAction::TaskView) => "\u{E7C4}",
            Some(ClickAction::ShowDesktop) => "\u{E7F4}",
            Some(ClickAction::Keys) => "\u{E765}",
            Some(ClickAction::Mute) => "\u{E74F}",
            Some(_) => "\u{E8A7}",
            None => "\u{E710}",
        };
    }
    match v.half(second).slide {
        SlideAction::Brightness => "\u{E706}",
        SlideAction::Volume => "\u{E767}",
        SlideAction::Zoom => "\u{E71E}",
        SlideAction::Off => "\u{E710}",
        SlideAction::Tabs | SlideAction::Desktops => "\u{E8A7}",
        SlideAction::Scroll => "\u{E72B}",
        _ => "\u{E713}",
    }
}

fn hit_test(hwnd: HWND, x: i32, y: i32) -> Option<Spot> {
    let mut client = RECT::default();
    unsafe {
        let _ = GetClientRect(hwnd, &mut client);
    }
    let scale = unsafe { GetDpiForWindow(hwnd) } as f32 / 96.0;
    for (i, &section) in Section::GESTURES.iter().enumerate() {
        let mut r = table_cell(&client, scale, i as i32 / 3 + 1, i as i32 % 3 + 1);
        if i >= 9 {
            let left = table_cell(&client, scale, 4, 1).left;
            let right = table_cell(&client, scale, 4, 3).right;
            if i == 9 {
                r.right = (left + right) / 2;
            } else {
                r.left = (left + right) / 2;
                r.right = right;
            }
        }
        if (r.left..r.right).contains(&x) && (r.top..r.bottom).contains(&y) {
            return Some(Spot { section, second: false });
        }
    }
    let st = super::settings_window::view_settings();
    Diagram::new(client, scale, &st).hit(&st, x, y)
}

/// Coalesce input bursts without a repeating timer when the pad is idle.
pub fn frame_changed() {
    let hwnd = HWND(PAD.with(|p| p.get()) as *mut _);
    if hwnd.0.is_null() || REPAINT_PENDING.with(|p| p.get()) {
        return;
    }
    if unsafe { SetTimer(hwnd, TIMER_REPAINT, 33, None) } != 0 {
        REPAINT_PENDING.with(|p| p.set(true));
    }
}

unsafe extern "system" fn wnd_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_CREATE => {
            PAD.with(|p| p.set(hwnd.0 as isize));
            LRESULT(0)
        }
        WM_DESTROY => {
            PAD.with(|p| p.set(0));
            REPAINT_PENDING.with(|p| p.set(false));
            let _ = KillTimer(hwnd, TIMER_REPAINT);
            HOVER.with(|h| h.set(None));
            LRESULT(0)
        }
        WM_TIMER if wparam.0 == TIMER_REPAINT => {
            let _ = KillTimer(hwnd, TIMER_REPAINT);
            REPAINT_PENDING.with(|p| p.set(false));
            let _ = InvalidateRect(hwnd, None, false);
            LRESULT(0)
        }
        WM_ERASEBKGND => LRESULT(1),
        WM_MOUSEMOVE => {
            let (x, y) = ((lparam.0 & 0xFFFF) as i16 as i32, ((lparam.0 >> 16) & 0xFFFF) as i16 as i32);
            if !TRACKING.with(|t| t.get()) {
                let mut tme = TRACKMOUSEEVENT {
                    cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_LEAVE,
                    hwndTrack: hwnd,
                    dwHoverTime: 0,
                };
                let _ = TrackMouseEvent(&mut tme);
                TRACKING.with(|t| t.set(true));
            }
            let h = hit_test(hwnd, x, y);
            if HOVER.with(|c| c.replace(h)) != h {
                let _ = InvalidateRect(hwnd, None, false);
            }
            LRESULT(0)
        }
        WM_MOUSELEAVE => {
            TRACKING.with(|t| t.set(false));
            HOVER.with(|h| h.set(None));
            let _ = InvalidateRect(hwnd, None, false);
            LRESULT(0)
        }
        WM_SETCURSOR => {
            let mut at = POINT::default();
            let _ = GetCursorPos(&mut at);
            let _ = ScreenToClient(hwnd, &mut at);
            let id = if hit_test(hwnd, at.x, at.y).is_some() {
                IDC_HAND
            } else {
                IDC_ARROW
            };
            SetCursor(LoadCursorW(None, id).unwrap_or_default());
            LRESULT(1)
        }
        WM_LBUTTONUP => {
            let (x, y) = ((lparam.0 & 0xFFFF) as i16 as i32, ((lparam.0 >> 16) & 0xFFFF) as i16 as i32);
            if let Some(spot) = hit_test(hwnd, x, y) {
                SELECTED.with(|s| s.set(spot.section));
                SELECTED_HALF.with(|h| h.set(spot.second));
                let _ = InvalidateRect(hwnd, None, false);
                if let Ok(parent) = GetParent(hwnd) {
                    let _ = PostMessageW(parent, WM_PAD_CLICKED, WPARAM(0), LPARAM(0));
                }
            }
            LRESULT(0)
        }
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            let hdc = BeginPaint(hwnd, &mut ps);
            paint_buffered(hwnd, hdc);
            let _ = EndPaint(hwnd, &ps);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

unsafe fn paint_buffered(hwnd: HWND, target: HDC) {
    let mut client = RECT::default();
    let _ = GetClientRect(hwnd, &mut client);
    let (w, h) = (client.right.max(1), client.bottom.max(1));
    let mem = CreateCompatibleDC(target);
    let bitmap = CreateCompatibleBitmap(target, w, h);
    let old = SelectObject(mem, bitmap);

    paint(hwnd, mem, client);

    let _ = BitBlt(target, 0, 0, w, h, mem, 0, 0, SRCCOPY);
    SelectObject(mem, old);
    let _ = DeleteObject(bitmap);
    let _ = DeleteDC(mem);
}

fn summary(s: Section, st: &Settings, second: bool) -> String {
    let v = st.section(s);
    if !s.is_corner() {
        return labels::slide_short(v.half(second).slide).to_string();
    }
    // Corners are small: show the first action (clicks before press and hold), plus how many more are set.
    let used: Vec<ClickAction> = v.corner_actions().map(|c| c.action).collect();
    match used.len() {
        0 => String::new(),
        1 => labels::click_short(used[0]).to_string(),
        n => format!("{} +{}", labels::click_short(used[0]), n - 1),
    }
}

/// What a gesture does, for its cell. There is room for the shortcut itself.
fn gesture_summary(s: Section, st: &Settings) -> String {
    let v = st.section(s);
    match s {
        Section::FourPinch => return "↘  4-finger pinch".into(),
        Section::FourSpread => return "↗  4-finger spread".into(),
        Section::ThreeAcross | Section::ThreeUpDown if st.three_finger_drag => return "Drag".into(),
        Section::ThreeAcross | Section::ThreeUpDown if st.ipad_navigation => return "iPad".into(),
        _ => {}
    }
    if s.is_click() {
        return labels::click_brief(&v.corner_slot(0));
    }
    match (v.slide, v.forward.as_deref()) {
        (SlideAction::Custom, Some(keys)) if !keys.trim().is_empty() => keys.to_string(),
        (SlideAction::Actions, _) => {
            // in reading order: left / right, up / down
            let order = if s.is_vertical() { [0, 1] } else { [1, 0] };
            let used: Vec<String> = order
                .map(|i| labels::click_brief(&v.corner_slot(i)))
                .into_iter()
                .filter(|t| !t.is_empty())
                .collect();
            used.join(" / ")
        }
        _ => labels::slide_short(v.slide).to_string(),
    }
}

unsafe fn make_font(scale: f32, points: f32, bold: bool, symbol_font: i32) -> HFONT {
    CreateFontW(
        -((points * 96.0 / 72.0 * scale).round() as i32),
        0,
        0,
        0,
        if bold { FW_BOLD.0 as i32 } else { FW_NORMAL.0 as i32 },
        0,
        0,
        0,
        DEFAULT_CHARSET.0 as u32,
        OUT_DEFAULT_PRECIS.0 as u32,
        CLIP_DEFAULT_PRECIS.0 as u32,
        CLEARTYPE_QUALITY.0 as u32,
        DEFAULT_PITCH.0 as u32,
        if symbol_font == 1 {
            w!("Segoe MDL2 Assets")
        } else {
            w!("Segoe UI")
        },
    )
}

/// The box of a section or gesture: tinted when it does something, outlined when it is selected.
unsafe fn draw_box(hdc: HDC, r: RECT, s: Section, (is_selected, hovered, assigned): (bool, bool, bool), scale: f32) {
    let own = super::settings_window::overrides(s);
    let color = if is_selected {
        rgb(ACCENT.0, ACCENT.1, ACCENT.2)
    } else if hovered {
        rgb(54, 81, 95)
    } else if !assigned {
        rgb(34, 45, 60)
    } else if s.is_corner() {
        rgb(215, 228, 240)
    } else if s.is_gesture() {
        rgb(34, 45, 60)
    } else {
        rgb(202, 234, 228)
    };
    let fill = CreateSolidBrush(color);
    let border = if own {
        rgb(OWN.0, OWN.1, OWN.2)
    } else if hovered {
        rgb(13, 128, 114)
    } else {
        color
    };
    let pen = CreatePen(PS_SOLID, if own { (2.0 * scale) as i32 } else { 1 }, border);
    let (old_b, old_p) = (SelectObject(hdc, fill), SelectObject(hdc, pen));
    let radius = (12.0 * scale) as i32;
    let _ = RoundRect(hdc, r.left, r.top, r.right, r.bottom, radius, radius);
    SelectObject(hdc, old_b);
    SelectObject(hdc, old_p);
    let _ = DeleteObject(fill);
    let _ = DeleteObject(pen);
}

unsafe fn text_in(hdc: HDC, font: HFONT, text: &str, r: RECT, color: COLORREF, align: DRAW_TEXT_FORMAT) {
    if text.is_empty() {
        return;
    }
    SetTextColor(hdc, color);
    let old = SelectObject(hdc, font);
    let mut wide: Vec<u16> = text.encode_utf16().collect();
    let mut rc = r;
    DrawTextW(
        hdc,
        &mut wide,
        &mut rc,
        align | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX | DT_END_ELLIPSIS,
    );
    SelectObject(hdc, old);
}

unsafe fn paint(hwnd: HWND, hdc: HDC, client: RECT) {
    let scale = GetDpiForWindow(hwnd) as f32 / 96.0;
    SetDCBrushColor(hdc, rgb(34, 45, 60));
    FillRect(hdc, &client, HBRUSH(GetStockObject(DC_BRUSH).0));
    let st = super::settings_window::view_settings();
    let diagram = Diagram::new(client, scale, &st);
    let pad_rc = diagram.frame;
    let step = |n: f32| (n * scale).round() as i32;
    let selected = selected();
    let hover = HOVER.with(|h| h.get());
    let selected_half = selected_half();
    let normal = make_font(scale, 9.7, false, 0);
    let bold = make_font(scale, 9.7, true, 0);
    let small = make_font(scale, 8.6, false, 0);
    let icons = make_font(scale, 12., false, 1);
    let large = make_font(scale, 16., false, 1);
    let heading = make_font(scale, 11.3, true, 0);
    let white = rgb(235, 244, 252);
    let mint = rgb(114, 224, 210);
    let muted = rgb(163, 185, 205);
    SetBkMode(hdc, TRANSPARENT);
    let mut shadow = pad_rc;
    let _ = OffsetRect(&mut shadow, 0, step(4.));
    tile(hdc, shadow, step(36.), rgb(17, 27, 39), rgb(22, 32, 43));
    tile(hdc, pad_rc, step(36.), rgb(20, 32, 47), rgb(72, 98, 119));
    for (spot, r) in diagram.zones(&st) {
        let Spot { section: s, second } = spot;
        let v = st.section(s);
        let split = !s.is_corner() && v.second_half.is_some();
        let active = s == selected && (!split || second == selected_half);
        let hot = hover == Some(spot);
        let own = super::settings_window::overrides(s);
        let assigned = if split {
            v.half(second).slide != SlideAction::Off
        } else {
            geometry::is_assigned(s, &st)
        };
        let (bg, outline, accent) = if active {
            (rgb(30, 77, 91), rgb(93, 221, 207), rgb(134, 255, 234))
        } else if hot {
            (rgb(47, 71, 92), rgb(113, 165, 194), white)
        } else if s.is_corner() {
            (rgb(41, 55, 73), rgb(57, 76, 95), rgb(176, 191, 249))
        } else {
            (rgb(34, 53, 70), rgb(48, 76, 93), mint)
        };
        let ink = if assigned { white } else { muted };
        if active {
            let mut glow = r;
            let _ = InflateRect(&mut glow, step(2.), step(2.));
            tile(hdc, glow, step(24.), rgb(30, 70, 81), rgb(34, 84, 92));
        }
        tile(hdc, r, step(20.), bg, outline);
        if own {
            let x = r.left + step(7.);
            let y = r.top + step(7.);
            let a = step(3.);
            tile(
                hdc,
                RECT {
                    left: x - a,
                    right: x + a,
                    top: y - a,
                    bottom: y + a,
                },
                2 * a,
                rgb(255, 164, 82),
                rgb(255, 164, 82),
            );
        }
        let w = r.right - r.left;
        let h = r.bottom - r.top;
        let cx = (r.left + r.right) / 2;
        let cy = (r.top + r.bottom) / 2;
        let label = summary(s, &st, second);
        let (label, count) = label.split_once(" +").map_or((label.as_str(), None), |(a, n)| (a, Some(n)));
        let label = match label {
            "" => "Assign",
            "Tasks" => "Task View",
            "Play" => "Play / pause",
            "Windows" if !split => "Switch windows",
            other => other,
        };
        let icon = symbol(s, &st, second);
        if s.is_vertical() && h >= step(57.) {
            let shift = if h > step(90.) { step(15.) } else { step(11.) };
            text_in(
                hdc,
                if h > step(90.) { large } else { icons },
                icon,
                RECT {
                    top: cy - shift - step(13.),
                    bottom: cy - shift + step(13.),
                    ..r
                },
                accent,
                DT_CENTER,
            );
            text_in(
                hdc,
                if w < step(90.) { small } else { bold },
                label,
                RECT {
                    top: cy + shift - step(11.),
                    bottom: cy + shift + step(11.),
                    ..r
                },
                ink,
                DT_CENTER,
            );
            if h >= step(104.) && assigned {
                text_in(
                    hdc,
                    icons,
                    "\u{E70E}",
                    RECT {
                        top: r.top + step(5.),
                        bottom: r.top + step(25.),
                        ..r
                    },
                    accent,
                    DT_CENTER,
                );
                text_in(
                    hdc,
                    icons,
                    "\u{E70D}",
                    RECT {
                        top: r.bottom - step(25.),
                        bottom: r.bottom - step(5.),
                        ..r
                    },
                    accent,
                    DT_CENTER,
                );
            }
        } else {
            let badge = count.is_some() && w >= step(80.) && h >= step(25.);
            let bw = if badge { step(29.) } else { 0 };
            let label = match label {
                "Play / pause" if w < step(143.) => "Play",
                "Task View" if w < step(137.) => "Tasks",
                "Switch windows" if w < step(160.) => "Windows",
                _ => label,
            };
            let font = if w < step(105.) || h < step(22.) {
                small
            } else if active || !s.is_corner() {
                bold
            } else {
                normal
            };
            let mut size = windows::Win32::Foundation::SIZE::default();
            let old = SelectObject(hdc, font);
            let _ = GetTextExtentPoint32W(hdc, &label.encode_utf16().collect::<Vec<_>>(), &mut size);
            SelectObject(hdc, old);
            let iw = if size.cx + bw + step(34.) <= w && h >= step(22.) {
                step(25.)
            } else {
                0
            };
            let start = cx - (size.cx + iw + bw) / 2;
            if iw > 0 {
                text_in(
                    hdc,
                    icons,
                    icon,
                    RECT {
                        left: start,
                        right: start + step(19.),
                        ..r
                    },
                    accent,
                    DT_CENTER,
                );
            }
            text_in(
                hdc,
                font,
                label,
                RECT {
                    left: r.left + iw,
                    right: r.right - bw,
                    ..r
                },
                ink,
                DT_CENTER,
            );
            if badge {
                let end = (cx + (size.cx + iw + bw) / 2).min(r.right - step(3.));
                let b = RECT {
                    left: end - step(23.),
                    right: end,
                    top: cy - step(9.),
                    bottom: cy + step(9.),
                };
                tile(hdc, b, step(13.), rgb(57, 73, 98), rgb(70, 89, 117));
                text_in(
                    hdc,
                    small,
                    &format!("+{}", count.unwrap_or_default()),
                    b,
                    rgb(213, 226, 255),
                    DT_CENTER,
                );
            }
            if !s.is_corner() && assigned && w >= step(210.) && h >= step(21.) {
                text_in(
                    hdc,
                    icons,
                    "\u{E76B}",
                    RECT {
                        left: r.left + step(9.),
                        right: r.left + step(28.),
                        ..r
                    },
                    muted,
                    DT_CENTER,
                );
                text_in(
                    hdc,
                    icons,
                    "\u{E76C}",
                    RECT {
                        left: r.right - step(28.),
                        right: r.right - step(9.),
                        ..r
                    },
                    muted,
                    DT_CENTER,
                );
            }
        }
    }
    let middle = diagram.middle;
    let cx = (middle.left + middle.right) / 2;
    let cy = (middle.top + middle.bottom) / 2;
    let tall = middle.bottom - middle.top >= step(102.);
    let text_y = cy + if tall { step(7.) } else { 0 };
    if tall {
        let coords = [(-9, -12), (10, 1), (2, 3), (7, 11), (2, 13), (-3, 5), (-8, 11)];
        let points = coords.map(|(x, y)| POINT {
            x: cx + step(x as f32),
            y: cy - step(24.) + step(y as f32),
        });
        let b = SelectObject(hdc, GetStockObject(DC_BRUSH));
        let p = SelectObject(hdc, GetStockObject(DC_PEN));
        SetDCBrushColor(hdc, rgb(58, 100, 122));
        SetDCPenColor(hdc, rgb(150, 223, 229));
        let _ = Polygon(hdc, &points);
        SelectObject(hdc, b);
        SelectObject(hdc, p);
    }
    text_in(
        hdc,
        heading,
        "Pointer area",
        RECT {
            top: text_y - step(12.),
            bottom: text_y + step(12.),
            ..middle
        },
        white,
        DT_CENTER,
    );
    if middle.bottom - middle.top >= step(70.) {
        text_in(
            hdc,
            normal,
            "Move, tap and scroll",
            RECT {
                top: text_y + step(10.),
                bottom: text_y + step(32.),
                ..middle
            },
            muted,
            DT_CENTER,
        );
    }

    let grid = table_cell(&client, scale, 0, 0);
    let mut hdr = grid;
    hdr.right = table_cell(&client, scale, 0, 3).right;

    let head = make_font(scale, 11., true, 0);
    text_in(
        hdc,
        head,
        "Multi-Finger Gestures",
        RECT {
            top: grid.top - step(31.),
            bottom: grid.top - step(3.),
            ..hdr
        },
        rgb(238, 247, 250),
        DT_LEFT,
    );
    let _ = DeleteObject(head);
    if grid.top - pad_rc.bottom >= step(43.) {
        let legend = RECT {
            top: pad_rc.bottom + step(8.),
            bottom: grid.top - step(25.),
            ..hdr
        };
        text_in(hdc, normal, "Live touch feedback", legend, rgb(188, 202, 214), DT_CENTER);
        let x = client.right / 2 - step(72.);
        let y = (legend.top + legend.bottom) / 2;
        let rad = step(5.);
        let old = SelectObject(hdc, GetStockObject(DC_BRUSH));
        let pen = SelectObject(hdc, GetStockObject(NULL_PEN));
        SetDCBrushColor(hdc, rgb(247, 158, 80));
        let _ = Ellipse(hdc, x - rad, y - rad, x + rad, y + rad);
        SelectObject(hdc, pen);
        SelectObject(hdc, old);
    }
    SetDCBrushColor(hdc, rgb(46, 62, 78));
    FillRect(hdc, &hdr, HBRUSH(GetStockObject(DC_BRUSH).0));
    for i in 0..=4 {
        let y = table_cell(&client, scale, i, 0).bottom;
        SetDCBrushColor(hdc, rgb(61, 79, 95));
        FillRect(
            hdc,
            &RECT {
                top: y,
                bottom: y + 1,
                ..hdr
            },
            HBRUSH(GetStockObject(DC_BRUSH).0),
        );
    }

    for (column, title) in ["", "↔  Horizontal", "↕  Vertical", "Tap"].into_iter().enumerate() {
        let r = table_cell(&client, scale, 0, column as i32);
        text_in(
            hdc,
            bold,
            title,
            r,
            rgb(198, 218, 230),
            if column == 0 { DT_LEFT } else { DT_CENTER },
        );
    }
    for (row, title) in ["3 Fingers", "4 Fingers", "5 Fingers", "Pinch & Spread"]
        .into_iter()
        .enumerate()
    {
        let mut r = table_cell(&client, scale, row as i32 + 1, 0);
        r.left += (6. * scale) as i32;
        text_in(hdc, normal, title, r, rgb(235, 244, 252), DT_LEFT);
    }
    for (i, &s) in Section::GESTURES.iter().enumerate() {
        let mut r = table_cell(&client, scale, i as i32 / 3 + 1, i as i32 % 3 + 1);
        let gap = (1.0 * scale).round() as i32;
        if i >= 9 {
            let left = table_cell(&client, scale, 4, 1).left;
            let right = table_cell(&client, scale, 4, 3).right;
            if i == 9 {
                r.right = (left + right) / 2;
            } else {
                r.left = (left + right) / 2;
                r.right = right;
            }
        }
        (r.left, r.top, r.right, r.bottom) = (r.left + gap, r.top + gap, r.right - gap, r.bottom - gap);
        let is_selected = s == selected;
        let hovered = hover
            == Some(Spot {
                section: s,
                second: false,
            });
        let title = gesture_summary(s, &st);
        let assigned = !title.is_empty();
        draw_box(hdc, r, s, (is_selected, hovered, assigned), scale);
        let color = if is_selected {
            rgb(255, 255, 255)
        } else if assigned {
            rgb(228, 240, 246)
        } else {
            rgb(168, 186, 203)
        };
        text_in(
            hdc,
            if is_selected { bold } else { normal },
            if assigned { &title } else { "＋  Assign" },
            r,
            color,
            DT_CENTER,
        );
    }

    // fingers on the real touchpad
    let fingers: Vec<(Pt, Pt)> =
        app::with(|s| s.tracker.snapshot().iter().map(|t| (t.start, t.current)).collect()).unwrap_or_default();
    if !fingers.is_empty() {
        let dot = CreateSolidBrush(rgb(255, 140, 0));
        let none = GetStockObject(NULL_PEN);
        let (old_b, old_p) = (SelectObject(hdc, dot), SelectObject(hdc, none));
        let rad = (6.0 * scale).round() as i32;
        for (start, p) in fingers {
            let (x, y) = diagram.contact(&st, p);
            let (x, y) = (x.round() as i32, y.round() as i32);
            let (sx, sy) = diagram.contact(&st, start);
            let d = (sx - x as f32).hypot(sy - y as f32);
            let last = SelectObject(hdc, GetStockObject(DC_BRUSH));
            if d > rad as f32 * 2. {
                let n = ((d / (8. * scale)) as i32).clamp(2, 28);
                for i in 0..n {
                    let k = i as f32 / n as f32;
                    let a = (sx + (x as f32 - sx) * k) as i32;
                    let b = (sy + (y as f32 - sy) * k) as i32;
                    let rt = ((1. + 1.8 * k) * scale) as i32;
                    SetDCBrushColor(hdc, rgb((114. + 135. * k) as u8, (120. + 32. * k) as u8, 90));
                    let _ = Ellipse(hdc, a - rt, b - rt, a + rt, b + rt);
                }
            }
            for (r, col) in [
                (rad * 2, rgb(105, 87, 72)),
                (rad + 2, rgb(174, 109, 67)),
                (rad, rgb(255, 164, 82)),
            ] {
                SetDCBrushColor(hdc, col);
                let _ = Ellipse(hdc, x - r, y - r, x + r, y + r);
            }
            SelectObject(hdc, last);
        }
        SelectObject(hdc, old_b);
        SelectObject(hdc, old_p);
        let _ = DeleteObject(dot);
    }

    for f in [normal, bold, small, icons, large, heading] {
        let _ = DeleteObject(f);
    }
}
