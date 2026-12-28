const ID_SEARCH: u16 = 112;
const ID_CUSTOM: u16 = 113;
const ID_SENS: u16 = 114;
const ID_OS: u16 = 115;
const ID_LIGHT: u16 = 116;
const ID_HELP: u16 = 117;
const ID_ZONE: u16 = 118;
fn card() -> COLORREF {
    rgb(34, 45, 60)
}
fn ink() -> COLORREF {
    rgb(236, 244, 250)
}
fn faint() -> COLORREF {
    rgb(173, 193, 206)
}
fn stroke() -> COLORREF {
    rgb(62, 78, 95)
}
fn control_bg() -> COLORREF {
    rgb(46, 59, 76)
}
fn accent_color() -> COLORREF {
    rgb(100, 225, 210)
}
fn editor_width(cw: i32, s: f32) -> i32 {
    (cw * 35 / 100).clamp(px(338., s), px(435., s))
}

unsafe fn switch_surface(dc: HDC, r: RECT, on: i32, s: f32) {
    let p = |v| px(v, s);
    let y = (r.bottom + r.top) / 2;
    let x = r.right - p(21.);
    let track = RECT {
        left: x - p(20.),
        right: x + p(20.),
        top: y - p(10.),
        bottom: y + p(10.),
    };
    let bg = if on == 1 { rgb(58, 172, 160) } else { rgb(31, 40, 54) };
    panel(
        dc,
        track,
        p(20.),
        bg,
        if on == 1 { accent_color() } else { rgb(125, 141, 158) },
    );
    let k = x + match on {
        1 => p(10.),
        0 => -p(10.),
        _ => 0,
    };
    let rad = p(7.5);
    let fg = if on == 0 { faint() } else { ink() };
    panel(
        dc,
        RECT {
            left: k - rad,
            right: k + rad,
            top: y - rad,
            bottom: y + rad,
        },
        2 * rad,
        fg,
        fg,
    );
}
unsafe extern "system" fn skin(h: HWND, msg: u32, w: WPARAM, l: LPARAM, id: usize, kind: usize) -> LRESULT {
    if msg == WM_NCDESTROY {
        let _ = RemoveWindowSubclass(h, Some(skin), id);
        return DefSubclassProc(h, msg, w, l);
    }
    if matches!(
        msg,
        BM_SETCHECK | CB_SETCURSEL | WM_SETFOCUS | WM_KILLFOCUS | WM_ENABLE | WM_SETTEXT | TBM_SETPOS
    ) {
        let result = DefSubclassProc(h, msg, w, l);
        let _ = InvalidateRect(h, None, false);
        return result;
    }
    if msg == WM_ERASEBKGND {
        return LRESULT(1);
    }
    if msg != WM_PAINT {
        return DefSubclassProc(h, msg, w, l);
    }
    let mut ps = PAINTSTRUCT::default();
    let dc = BeginPaint(h, &mut ps);
    let mut r = RECT::default();
    let _ = GetClientRect(h, &mut r);
    let s = GetDpiForWindow(h) as f32 / 96.;
    let p = |v| px(v, s);
    let font = HFONT(SendMessageW(h, WM_GETFONT, WPARAM(0), LPARAM(0)).0 as *mut c_void);
    let focus = GetFocus() == h;
    let ctl = GetDlgCtrlID(h) as u16;
    let color = if !IsWindowEnabled(h).as_bool() { faint() } else { ink() };
    let line = if focus { accent_color() } else { stroke() };
    fill_rect(dc, r, if ctl == ID_PROFILE { canvas() } else { card() });
    if kind == 1 {
        let checked = SendMessageW(h, BM_GETCHECK, WPARAM(0), LPARAM(0)).0 as i32;
        switch_surface(dc, r, checked, s);
        caption(
            dc,
            font,
            RECT {
                right: r.right - p(48.),
                ..r
            },
            &read_text(h),
            if focus { accent_color() } else { color },
            DT_LEFT,
        );
    } else if kind == 2 {
        panel(dc, r, p(12.), control_bg(), line);
        caption(
            dc,
            font,
            RECT {
                left: p(10.),
                right: r.right - p(26.),
                ..r
            },
            &read_text(h),
            color,
            DT_LEFT,
        );
        caption(
            dc,
            font,
            RECT {
                left: r.right - p(30.),
                ..r
            },
            "⌄",
            faint(),
            DT_CENTER,
        );
    } else if kind == 3 {
        let level = SendMessageW(h, TBM_GETPOS, WPARAM(0), LPARAM(0)).0 as i32;
        let lo = SendMessageW(h, TBM_GETRANGEMIN, WPARAM(0), LPARAM(0)).0 as i32;
        let hi = SendMessageW(h, TBM_GETRANGEMAX, WPARAM(0), LPARAM(0)).0 as i32;
        let y = r.bottom / 2;
        let x = p(10.) + (r.right - p(20.)) * (level - lo) / (hi - lo).max(1);
        let bar = RECT {
            left: p(9.),
            right: r.right - p(9.),
            top: y - p(3.),
            bottom: y + p(3.),
        };
        panel(dc, bar, p(6.), stroke(), stroke());
        for i in 0..40 {
            let left = bar.left + (x - bar.left) * i / 40;
            let right = bar.left + (x - bar.left) * (i + 1) / 40;
            fill_rect(
                dc,
                RECT { left, right, ..bar },
                rgb(79 + 2 * i as u8, 203 - 2 * i as u8, 213 + i as u8),
            );
        }
        panel(
            dc,
            RECT {
                left: x - p(7.),
                right: x + p(7.),
                top: y - p(7.),
                bottom: y + p(7.),
            },
            p(14.),
            rgb(173, 148, 246),
            if focus { ink() } else { rgb(176, 152, 246) },
        );
    } else {
        panel(dc, r, p(10.), control_bg(), line);
        caption(dc, font, r, &read_text(h), color, DT_CENTER);
    }
    let _ = EndPaint(h, &ps);
    LRESULT(0)
}

fn level_caption(v: i32) -> String {
    if v < 0 {
        "—".into()
    } else {
        format!("{v}%")
    }
}
pub fn level_changed() {
    if let Some(hwnd) = ui(|u| u.hwnd) {
        unsafe {
            let _ = PostMessageW(hwnd, WM_APP + 86, WPARAM(0), LPARAM(0));
        }
    }
}
unsafe fn sync_level(hwnd: HWND) {
    if let Ok(h) = GetDlgItem(hwnd, ID_LIGHT as i32) {
        let v = app::display_level(0);
        let _ = EnableWindow(h, v >= 0 && (selected_profile().is_none() || overrides(pad_view::selected())));
        SendMessageW(h, TBM_SETPOS, WPARAM(1), LPARAM(v.max(0) as isize));
        if let Ok(t) = GetDlgItem(hwnd, 119) {
            let _ = SetWindowTextW(t, PCWSTR(wide(&level_caption(v)).as_ptr()));
        }
    }
}
fn brightness_control(c: &mut Cursor) {
    let h = make_child(
        c.parent,
        w!("msctls_trackbar32"),
        "",
        TBS_NOTICKS | WS_TABSTOP.0,
        0,
        ID_LIGHT,
        c.font,
    );
    let t = make_child(c.parent, w!("STATIC"), "", 2, 0, 119, c.font);
    let sun = make_child(c.parent, w!("STATIC"), "☼", 0, 0, 0, c.bold);
    let p = |v| px(v, c.scale);
    move_to(sun, c.x, c.y + p(6.), p(20.), p(22.));
    move_to(h, c.x + p(20.), c.y, c.width - p(68.), p(30.));
    move_to(t, c.x + c.width - p(46.), c.y + p(6.), p(46.), p(22.));
    c.y += p(43.);
    for item in [h, t, sun] {
        c.register(item, false);
    }
    unsafe {
        sync_level(c.parent);
    }
}

unsafe fn popup(owner: HWND, button: HWND, items: &[String]) -> usize {
    let Ok(menu) = CreatePopupMenu() else { return 0 };
    for (i, text) in items.iter().enumerate() {
        let _ = AppendMenuW(menu, MF_STRING, i + 1, PCWSTR(wide(&text.replace('&', "&&")).as_ptr()));
    }
    let mut r = RECT::default();
    let _ = GetWindowRect(button, &mut r);
    let result = TrackPopupMenu(menu, TPM_RETURNCMD | TPM_NONOTIFY, r.left, r.bottom, 0, owner, None).0 as usize;
    let _ = DestroyMenu(menu);
    result
}
fn jump(hwnd: HWND, section: Section) {
    pad_view::select(section);
    refresh_pad();
    unsafe {
        let _ = PostMessageW(hwnd, WM_PAD_CLICKED, WPARAM(0), LPARAM(0));
    }
}
fn search(hwnd: HWND, h: HWND) {
    let q = read_text(h).trim().to_lowercase();
    if q.is_empty() {
        return;
    }
    let st = view_settings();
    let hit = Section::ALL.into_iter().chain(Section::GESTURES).find(|&s| {
        let name = pad_view::search_name(s, &st).to_lowercase();
        q.split_whitespace().all(|word| name.contains(word))
    });
    if let Some(s) = hit {
        if narrow() {
            pad_view::select(s);
            refresh_pad();
        } else {
            jump(hwnd, s);
        }
    }
    if let Some(tip) = ui(|u| u.tip) {
        unsafe {
            let text = hit.map_or("No match. Try brightness, pinch or swipe.".into(), |s| {
                if narrow() {
                    format!("{}   ·   Press Enter to edit", s.name())
                } else {
                    format!("Found    ·    {}", s.name())
                }
            });
            let _ = SetWindowTextW(tip, PCWSTR(wide(&text).as_ptr()));
        }
    }
}
unsafe fn paint_workspace(hwnd: HWND, dc: HDC) -> bool {
    let Some((font, bold, big, dpi)) = ui(|u| (u.font, u.bold, u.big, u.dpi)) else {
        return false;
    };
    let mut r = RECT::default();
    let _ = GetClientRect(hwnd, &mut r);
    let scale = dpi as f32 / 96.;
    let p = |n| px(n, scale);
    let rc = |left, top, right, bottom| RECT {
        left,
        top,
        right,
        bottom,
    };
    let Some(d) = CURRENT.with(Cell::get) else { return false };
    r.bottom = d.height;
    let end = d.width - p(22.);
    let split = d.map_end + p(18.);
    let top = d.top;
    let bottom = d.bottom;
    let header = d.header;
    fill_rect(dc, r, canvas());
    fill_rect(dc, rc(0, 0, r.right, header), navy());
    fill_rect(dc, rc(0, header, r.right, header + 1), stroke());
    let logo = SendMessageW(hwnd, WM_GETICON, WPARAM(ICON_BIG as usize), LPARAM(0)).0;
    let logo = if logo == 0 {
        GetClassLongPtrW(hwnd, GCLP_HICON)
    } else {
        logo as usize
    };
    let _ = DrawIconEx(
        dc,
        p(22.),
        header / 2 - p(21.),
        HICON(logo as *mut c_void),
        p(42.),
        p(42.),
        0,
        None,
        DI_NORMAL,
    );
    caption(
        dc,
        big,
        rc(p(76.), header / 2 - p(23.), p(276.), header / 2 + p(4.)),
        "EdgeFlow",
        ink(),
        DT_LEFT,
    );
    caption(
        dc,
        font,
        rc(p(76.), header / 2 + p(3.), p(290.), header / 2 + p(24.)),
        if end < p(625.) {
            "Touchpad gestures"
        } else {
            "Touchpad Intelligence & Gestures"
        },
        faint(),
        DT_LEFT,
    );
    let enabled = app::read_settings(|s| s.enabled).unwrap_or(false);
    if end > p(716.) {
        let badge = rc(p(304.), header / 2 - p(13.), p(391.), header / 2 + p(13.));
        panel(
            dc,
            badge,
            p(26.),
            if enabled { rgb(32, 79, 80) } else { control_bg() },
            if enabled { rgb(58, 123, 125) } else { stroke() },
        );
        caption(
            dc,
            font,
            badge,
            if enabled { "●   Active" } else { "○   Paused" },
            if enabled { rgb(173, 248, 232) } else { faint() },
            DT_CENTER,
        );
    }
    let connected = CONNECTED.with(|c| c.get());
    if end > p(852.) {
        let status = rc(p(401.), header / 2 - p(13.), p(545.), header / 2 + p(13.));
        panel(dc, status, p(26.), rgb(41, 57, 67), stroke());
        caption(
            dc,
            font,
            status,
            if connected { "v0.10   Connected" } else { "Awaiting touch" },
            faint(),
            DT_CENTER,
        );
    }
    if d.show_map() {
        panel(dc, rc(p(22.), top, d.map_end, bottom), p(24.), card(), stroke());
        caption(
            dc,
            bold,
            rc(p(40.), top + p(10.), split - p(30.), top + p(35.)),
            "Touchpad Map",
            ink(),
            DT_LEFT,
        );
        caption(
            dc,
            font,
            rc(p(40.), top + p(34.), split - p(225.), top + p(55.)),
            if split < p(564.) {
                "Select a zone or gesture"
            } else {
                "Configure edge zones, corners and gestures"
            },
            faint(),
            DT_LEFT,
        );
        panel(
            dc,
            rc(split - p(226.), top + p(18.), split - p(36.), top + p(52.)),
            p(14.),
            control_bg(),
            stroke(),
        );
        caption(
            dc,
            font,
            rc(split - p(225.), top + p(18.), split - p(198.), top + p(52.)),
            "⌕",
            faint(),
            DT_CENTER,
        );
    }
    let split = d.editor_left;
    if !d.compact {
        caption(
            dc,
            font,
            rc(split, bottom, end, r.bottom),
            if connected {
                "◉   Precision touchpad detected"
            } else {
                "◌   Touch the pad to check input"
            },
            faint(),
            DT_RIGHT,
        );
    }
    if !d.show_editor() {
        return true;
    }
    panel(dc, rc(split, top, end, bottom), p(24.), card(), stroke());
    let x = split + p(18.);
    let right = end - p(18.);
    let prefs = PREFS.with(|p| p.get());
    let s = pad_view::selected();
    let st = view_settings();
    let cfg = st.section(s);
    let mut name = s.name().replace(" edge", " Edge").replace(" corner", " Corner");
    if !s.is_corner() && cfg.second_half.is_some() {
        name.push_str(", ");
        name.push_str(&half_names(s)[pad_view::selected_half() as usize].to_lowercase());
    }
    let title = if prefs { "Preferences" } else { &name };
    caption(
        dc,
        font,
        rc(x, top + p(10.), right, top + p(30.)),
        if prefs { "App settings" } else { "Zone Action" },
        faint(),
        DT_LEFT,
    );
    caption(
        dc,
        if title.len() > 22 { bold } else { big },
        rc(x, top + p(28.), right - p(64.), top + p(55.)),
        title,
        ink(),
        DT_LEFT,
    );
    fill_rect(dc, rc(x, top + p(65.), right, top + p(65.) + 1), stroke());
    if prefs {
        let (edge, corner) = app::read_settings(|s| (s.edge_depth, s.corner_size)).unwrap_or_default();
        fill_rect(dc, rc(x, top + p(226.), right, top + p(226.) + 1), stroke());
        for (offset, v) in [(249., edge), (315., corner)] {
            caption(
                dc,
                bold,
                rc(right - p(76.), top + p(offset), right, top + p(offset + 22.)),
                &format!("{:.0}%", 100. * v),
                accent_color(),
                DT_RIGHT,
            );
        }
    } else {
        let mini = rc(right - p(57.), top + p(14.), right, top + p(51.));
        panel(dc, mini, p(8.), control_bg(), rgb(122, 142, 156));
        if !s.is_gesture() {
            let b = crate::geometry::bounds(s, &st);
            let coord = |a: f32, b: f32| (mini.left + p(3. + 51. * a), mini.top + p(3. + 31. * (1. - b)));
            let (l, t) = coord(b.x, b.y + b.h);
            let (r, v) = coord(b.x + b.w, b.y);
            panel(dc, rc(l, t, r, v), p(3.), accent_color(), accent_color());
        } else {
            caption(dc, bold, mini, "•••", accent_color(), DT_CENTER);
        }
        if let Some((minus, plus)) = slide_labels(cfg.slide).filter(|_| {
            selected_profile().is_none()
                && !s.is_gesture()
                && !s.is_corner()
                && cfg.second_half.is_none()
                && bottom - top >= p(470.)
        }) {
            let tall = bottom - top >= p(550.);
            let y = bottom - p(if tall { 144. } else { 79. });
            let mid = (x + right) / 2;
            let (a, b) = if s.is_vertical() {
                (format!("↑   {plus}"), format!("↓   {minus}"))
            } else {
                (format!("←   {minus}"), format!("→   {plus}"))
            };
            for (l, h, text) in [(x, mid - p(5.), a), (mid + p(5.), right, b)] {
                let tile = rc(l, y, h, y + p(34.));
                panel(dc, tile, p(12.), control_bg(), stroke());
                caption(dc, font, tile, &text, ink(), DT_CENTER);
            }
            caption(
                dc,
                font,
                rc(x, y + p(35.), right, y + p(64.)),
                "Hold Ctrl + Shift for finer control",
                faint(),
                DT_CENTER,
            );
            if tall {
                let box_r = rc(x, bottom - p(70.), right, bottom - p(16.));
                panel(dc, box_r, p(14.), rgb(36, 63, 76), rgb(65, 113, 125));
                caption(
                    dc,
                    big,
                    rc(x, box_r.top, x + p(46.), box_r.bottom),
                    if cfg.slide == SlideAction::Brightness { "☼" } else { "◎" },
                    accent_color(),
                    DT_CENTER,
                );
                caption(
                    dc,
                    bold,
                    rc(x + p(46.), box_r.top + p(4.), right, box_r.top + p(26.)),
                    "Active zone",
                    ink(),
                    DT_LEFT,
                );
                caption(
                    dc,
                    font,
                    rc(x + p(46.), box_r.top + p(24.), right, box_r.bottom - p(4.)),
                    labels::slide_long(cfg.slide),
                    faint(),
                    DT_LEFT,
                );
            }
        }
    }
    true
}

thread_local! {static CONNECTED:Cell<bool>=const{Cell::new(false)};}
pub fn devices_changed() {
    if let Some(hwnd) = ui(|u| u.hwnd) {
        CONNECTED.with(|c| c.set(crate::touchpad::raw::connected() || app::touchpad_name().is_some()));
        unsafe {
            let _ = InvalidateRect(hwnd, None, true);
        }
    }
}

unsafe extern "system" fn search_paint(h: HWND, msg: u32, w: WPARAM, l: LPARAM, id: usize, _: usize) -> LRESULT {
    if msg == WM_NCDESTROY {
        let _ = RemoveWindowSubclass(h, Some(search_paint), id);
    }
    let result = DefSubclassProc(h, msg, w, l);
    if msg == WM_PAINT && GetFocus() != h && GetWindowTextLengthW(h) == 0 {
        let dc = GetDC(h);
        let mut r = RECT::default();
        let _ = GetClientRect(h, &mut r);
        let font = HFONT(SendMessageW(h, WM_GETFONT, WPARAM(0), LPARAM(0)).0 as *mut c_void);
        fill_rect(dc, r, control_bg());
        caption(dc, font, r, "Search gestures…", faint(), DT_LEFT);
        ReleaseDC(h, dc);
    }
    result
}
