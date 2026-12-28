const ID_VIEW: u16 = 120;
const RESIZE_TIMER: usize = 712;
thread_local! {
    static EDITOR_PAGE:Cell<bool>=const{Cell::new(false)};
    static SCROLL_Y:Cell<i32>=const{Cell::new(0)};
    static LAYING_OUT:Cell<bool>=const{Cell::new(false)};
    static CURRENT:Cell<Option<Dashboard>>=const{Cell::new(None)};
}
#[derive(Clone, Copy, PartialEq, Debug)]
struct Dashboard {
    width: i32,
    height: i32,
    header: i32,
    top: i32,
    bottom: i32,
    map_end: i32,
    editor_left: i32,
    compact: bool,
    editor: bool,
}
impl Dashboard {
    fn new(w: i32, h: i32, s: f32, page: bool) -> Self {
        let p = |n| px(n, s);
        let compact = w < p(886.);
        let header = if compact {
            p(60.)
        } else {
            (h - p(606.)).clamp(p(54.), p(80.))
        };
        let top = header + p(if compact { 102. } else { 68. });
        let height = h.max(top + p(554.));
        let bottom = height - p(40.);
        let end = w - p(22.);
        let editor_left = if compact { p(22.) } else { end - editor_width(w, s) };
        let map_end = if compact { end } else { editor_left - p(18.) };
        Self {
            width: w,
            height,
            header,
            top,
            bottom,
            map_end,
            editor_left,
            compact,
            editor: compact && page,
        }
    }
    fn show_map(self) -> bool {
        !self.editor
    }
    fn show_editor(self) -> bool {
        !self.compact || self.editor
    }
}
fn narrow() -> bool {
    CURRENT.with(|v| v.get().is_some_and(|d| d.compact))
}
fn scroll_to(hwnd: HWND, y: i32) {
    let Some(d) = CURRENT.with(Cell::get) else { return };
    unsafe {
        let mut r = RECT::default();
        let _ = GetClientRect(hwnd, &mut r);
        let y = y.clamp(0, (d.height - r.bottom).max(0));
        let delta = SCROLL_Y.with(|v| v.replace(y)) - y;
        if delta != 0 {
            let info = SCROLLINFO {
                cbSize: std::mem::size_of::<SCROLLINFO>() as u32,
                fMask: SIF_POS,
                nPos: y,
                ..Default::default()
            };
            SetScrollInfo(hwnd, SB_VERT, &info, true);
            let _ = ScrollWindow(hwnd, 0, delta, None, None);
            let _ = InvalidateRect(hwnd, None, true);
        }
    }
}
unsafe fn arrange_viewport(hwnd: HWND, client: RECT, s: f32) -> Dashboard {
    let page = EDITOR_PAGE.with(Cell::get);
    let mut d = Dashboard::new(client.right, client.bottom, s, page);
    let mut r = client;
    // A vertical bar can reduce the client width enough to change the breakpoint.
    for _ in 0..2 {
        let y = SCROLL_Y.with(|v| v.get().min((d.height - r.bottom).max(0)));
        SCROLL_Y.with(|v| v.set(y));
        let info = SCROLLINFO {
            cbSize: std::mem::size_of::<SCROLLINFO>() as u32,
            fMask: SIF_RANGE | SIF_PAGE | SIF_POS,
            nMin: 0,
            nMax: d.height - 1,
            nPage: r.bottom.max(1) as u32,
            nPos: y,
            ..Default::default()
        };
        SetScrollInfo(hwnd, SB_VERT, &info, true);
        let _ = GetClientRect(hwnd, &mut r);
        if r.right == d.width {
            break;
        }
        d = Dashboard::new(r.right, r.bottom, s, page);
    }
    d
}
fn visibility(h: HWND, show: bool) {
    unsafe {
        if (GetWindowLongW(h, GWL_STYLE) as u32 & WS_VISIBLE.0 != 0) != show {
            let _ = ShowWindow(h, if show { SW_SHOWNA } else { SW_HIDE });
        }
    }
}
fn set_editor_page(hwnd: HWND, editor: bool) {
    EDITOR_PAGE.with(|v| v.set(editor));
    if narrow() {
        scroll_to(hwnd, 0);
        layout(hwnd);
    }
}
fn layout(hwnd: HWND) {
    if LAYING_OUT.with(|v| v.replace(true)) {
        return;
    }
    if ui(|u| u.fixed.len() >= 13).unwrap_or(false) {
        position_controls(hwnd);
    }
    LAYING_OUT.with(|v| v.set(false));
}
unsafe fn finish_resize(hwnd: HWND) {
    let _ = KillTimer(hwnd, RESIZE_TIMER);
    if !IsIconic(hwnd).as_bool() && CURRENT.with(Cell::get).is_some() {
        let _ = PostMessageW(hwnd, WM_REBUILD, WPARAM(0), LPARAM(0));
    }
}
#[test]
fn responsive_panels() {
    for dpi in [96, 120, 144, 192] {
        let s = dpi as f32 / 96.;
        let p = |n| px(n, s);
        for w in [590., 640., 768., 885., 886., 900., 1160., 1920.] {
            for h in [430., 600., 670., 699., 700., 782., 1080.] {
                for page in [false, true] {
                    let d = Dashboard::new(p(w), p(h), s, page);
                    assert!(d.bottom - d.top >= p(513.));
                    assert!(d.height >= p(h));
                    if d.show_map() {
                        assert!(d.map_end - p(22.) >= p(460.));
                    }
                    if d.show_editor() {
                        assert!(p(w) - p(22.) - d.editor_left >= p(337.));
                    }
                    if d.compact {
                        assert_ne!(d.show_map(), d.show_editor());
                    } else {
                        assert!(d.map_end < d.editor_left);
                    }
                }
            }
        }
    }
}

unsafe fn ensure_focus_visible(hwnd: HWND) {
    let focus = GetFocus();
    if !IsChild(hwnd, focus).as_bool() {
        return;
    }
    let mut client = RECT::default();
    let mut bounds = RECT::default();
    if GetClientRect(hwnd, &mut client).is_err() || GetWindowRect(focus, &mut bounds).is_err() {
        return;
    }
    let mut pt = windows::Win32::Foundation::POINT {
        x: bounds.left,
        y: bounds.top,
    };
    let _ = ScreenToClient(hwnd, &mut pt);
    let cut = pt.y + (bounds.bottom - bounds.top) - client.bottom;
    let offset = SCROLL_Y.with(Cell::get);
    if pt.y < 0 {
        scroll_to(hwnd, offset + pt.y - 10);
    } else if cut > 0 {
        scroll_to(hwnd, offset + cut + 10);
    }
}
