//! The settings window: pick a section on the touchpad map, then choose what it does.
//! Every change applies immediately and is saved. Native Win32 controls, laid out by hand in
//! 96-DPI units and scaled to the monitor.

use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::ffi::c_void;

use windows::core::{w, PCWSTR, PWSTR};
use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Controls::Dialogs::{
    GetOpenFileNameW, GetSaveFileNameW, OFN_FILEMUSTEXIST, OFN_NOCHANGEDIR, OFN_OVERWRITEPROMPT, OFN_PATHMUSTEXIST, OPENFILENAMEW,
};
use windows::Win32::UI::Controls::*;
use windows::Win32::UI::HiDpi::{AdjustWindowRectExForDpi, GetDpiForWindow, SystemParametersInfoForDpi};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    EnableWindow, GetFocus, GetKeyState, IsWindowEnabled, SetFocus, VK_CONTROL, VK_LWIN, VK_MENU, VK_RWIN, VK_SHIFT,
};
use windows::Win32::UI::Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::*;

use super::pad_view::{self, WM_PAD_CLICKED};
use crate::app;
use crate::keys;
use crate::labels;
use crate::settings::{
    self, AppProfile, ClickAction, ClickSpec, Section, SectionSettings, Settings, SlideAction, Speed, CORNER_SLOTS,
    LONG_PRESS_SLOT, MAX_STEPS,
};
use crate::startup;

// control ids
const ID_ENABLED: u16 = 100;
const ID_ACTIVATION: u16 = 101;
const ID_SPEED: u16 = 102;
const ID_STARTUP: u16 = 103;
const ID_PROFILE: u16 = 104;
const ID_ADD_APP: u16 = 105;
const ID_REMOVE_APP: u16 = 106;
const ID_FULLSCREEN: u16 = 107;
const ID_EXPORT: u16 = 108;
const ID_IMPORT: u16 = 109;
const ID_GUIDE: u16 = 110;
const ID_SLIDE: u16 = 200;
const ID_PRESET: u16 = 201;
const ID_FWD_BOX: u16 = 202;
const ID_FWD_REC: u16 = 203;
const ID_BACK_BOX: u16 = 204;
const ID_BACK_REC: u16 = 205;
const ID_HOLD: u16 = 206;
const ID_CUSTOMIZE: u16 = 207;
const ID_OVERRIDE: u16 = 208;
const ID_NEEDS_CLICK: u16 = 209;
const ID_REVERSE: u16 = 210;
const ID_MOMENTUM: u16 = 211;
const ID_SPLIT: u16 = 212;
const ID_HALF: u16 = 213;
const ID_IPAD: u16 = 223;
const ID_TWIST: u16 = 224;
const ID_DRAG: u16 = 222;
const ID_REPEAT: u16 = 214;
const ID_TOUCHPAD: u16 = 215;
const ID_STEPS: u16 = 216;
const ID_STEP_ADD: u16 = 217;
const ID_STEP_REMOVE: u16 = 218;
const ID_STEP_UP: u16 = 219;
const ID_STEP_DOWN: u16 = 220;
const ID_STEPS_BACK: u16 = 221;

const TIP_ALL_APPS: &str = "◷   Changes save automatically to local profiles";
const ID_CORNER_BASE: u16 = 300; // + slot * 10: +0 combo, +1 value, +2 browse or record, +3 edit a list
/// Slots 0-2 are clicks and 3 is press and hold, as in the settings. This one is the chosen step of the
/// list being edited.
const STEP_SLOT: usize = CORNER_SLOTS;

const WM_REBUILD: u32 = WM_APP + 20;

// raw control constants (kept numeric to stay independent of the generated wrapper types)
const BS_PUSHBUTTON: u32 = 0;
const BS_AUTOCHECKBOX: u32 = 3;
const BS_3STATE: u32 = 5;
const ID_PREFS: u16 = 111;
const CBS_DROPDOWNLIST: u32 = 3;
const ES_AUTOHSCROLL: u32 = 0x80;
const SS_NOPREFIX: u32 = 0x80;
const CB_ADDSTRING: u32 = 0x143;
const CB_GETCURSEL: u32 = 0x147;
const CB_SETCURSEL: u32 = 0x14E;
const LBS_NOTIFY: u32 = 0x1;
const LBS_NOINTEGRALHEIGHT: u32 = 0x100;
const LB_ADDSTRING: u32 = 0x180;
const LB_INSERTSTRING: u32 = 0x181;
const LB_DELETESTRING: u32 = 0x182;
const LB_SETCURSEL: u32 = 0x186;
const LB_GETCURSEL: u32 = 0x188;
const LBN_SELCHANGE: u32 = 1;
const BM_GETCHECK: u32 = 0xF0;
const BM_SETCHECK: u32 = 0xF1;
const EM_SETCUEBANNER: u32 = 0x1501;
const CBN_SELCHANGE: u32 = 1;
const EN_CHANGE: u32 = 0x300;
const WM_DPICHANGED_: u32 = 0x02E0;
const TBM_GETPOS: u32 = 0x0400;
const DLGC_WANTALLKEYS: isize = 0x0004;

const SHORTCUT_SUBCLASS_ID: usize = 1;

const KEY_PRESETS: [(&str, &str, &str, bool); 6] = [
    ("Alt+Tab: switch windows", "Alt+Tab", "Alt+Shift+Tab", true),
    ("Ctrl+Tab: switch browser tabs", "Ctrl+Tab", "Ctrl+Shift+Tab", false),
    (
        "Ctrl+PageDown / PageUp: next / previous tab",
        "Ctrl+PageDown",
        "Ctrl+PageUp",
        false,
    ),
    ("Page Up / Page Down: scroll", "PageUp", "PageDown", false),
    ("Right / Left arrow", "Right", "Left", false),
    ("Ctrl+Y / Ctrl+Z: redo / undo", "Ctrl+Y", "Ctrl+Z", false),
];

struct Ui {
    hwnd: HWND,
    dpi: u32,
    font: HFONT,
    bold: HFONT,
    /// larger bold font of the on/off switch
    big: HFONT,
    icon_big: HICON,
    icon_small: HICON,
    /// static parts of the window
    fixed: Vec<HWND>,
    enabled: HWND,
    activation: HWND,
    speed: HWND,
    startup: HWND,
    fullscreen: HWND,
    /// "Profile" list of All apps and the per-app profiles, with its Add / Remove buttons
    profile: HWND,
    add_app: HWND,
    remove_app: HWND,
    export: HWND,
    import: HWND,
    pad: HWND,
    edge_trk: HWND,
    corner_trk: HWND,
    tip: HWND,
    /// controls of the section editor, rebuilt whenever the selection or an action changes
    detail: Vec<HWND>,
    gray: HashSet<isize>,
    bad_boxes: HashSet<isize>,
    /// (record button id, its shortcut box)
    record_pairs: Vec<(u16, HWND)>,
    bad_brush: HBRUSH,
}

thread_local! {
    static PREFS: Cell<bool> = const { Cell::new(false) };
    static UI: RefCell<Option<Ui>> = const { RefCell::new(None) };
    /// True while the program itself fills controls, so their change notifications are ignored.
    static LOADING: Cell<bool> = const { Cell::new(false) };
    /// The shortcut box currently listening for a key combination (0 = none).
    static RECORDING: Cell<isize> = const { Cell::new(0) };
    static RECORD_BUTTON: Cell<isize> = const { Cell::new(0) };
    /// The slot whose list of actions is being edited, and the step chosen in it.
    static STEPS: Cell<Option<usize>> = const { Cell::new(None) };
    static STEP: Cell<usize> = const { Cell::new(0) };
    /// The app whose settings are shown (`None` = all apps).
    static PROFILE: RefCell<Option<String>> = const { RefCell::new(None) };
}

/// The app whose settings the window shows, or `None` for all apps.
pub fn selected_profile() -> Option<String> {
    PROFILE.with(|p| p.borrow().clone())
}

/// The settings the window shows: those for all apps, or the chosen app's.
pub fn view_settings() -> Settings {
    let profile = selected_profile();
    app::read_settings(|s| s.for_app(profile.as_deref())).unwrap_or_default()
}

/// Whether the chosen app has its own settings for this section.
pub fn overrides(section: Section) -> bool {
    match selected_profile() {
        Some(app) => app::read_settings(|s| s.overrides(&app, section)).unwrap_or(false),
        None => false,
    }
}

/// Edits a section: the chosen app's own copy, or the one for all apps.
fn edit_section<R>(section: Section, f: impl FnOnce(&mut SectionSettings) -> R) -> Option<R> {
    let profile = selected_profile();
    app::edit_settings(|s| f(s.section_for_edit(section, profile.as_deref())))
}

/// Edits the chosen half of a split edge, or the whole edge when it isn't split.
fn edit_half<R>(section: Section, f: impl FnOnce(&mut SectionSettings) -> R) -> Option<R> {
    let second = pad_view::selected_half();
    edit_section(section, |v| f(v.half_mut(second)))
}

/// An action as shown: of a corner, a tap, or one direction of an edge or swipe.
fn view_spec(section: Section, slot: usize) -> ClickSpec {
    let st = view_settings();
    let v = st.section(section).half(pad_view::selected_half());
    match (slot, STEPS.with(|s| s.get())) {
        (STEP_SLOT, Some(list)) => v
            .corner_slot(list)
            .steps
            .get(STEP.with(|s| s.get()))
            .cloned()
            .unwrap_or_default(),
        _ => v.corner_slot(slot),
    }
}

/// Edits the same.
fn edit_spec(section: Section, slot: usize, f: impl FnOnce(&mut ClickSpec)) {
    edit_half(section, |v| {
        if slot != STEP_SLOT {
            f(v.corner_slot_mut(slot));
        } else if let Some(list) = STEPS.with(|s| s.get()) {
            if let Some(step) = v.corner_slot_mut(list).steps.get_mut(STEP.with(|s| s.get())) {
                f(step);
            }
        }
    });
}

/// The entries of an action drop-down.
fn slot_choices(slot: usize) -> Vec<ClickAction> {
    let mut choices: Vec<_> = if slot == STEP_SLOT {
        ClickAction::step_choices().collect()
    } else {
        ClickAction::choices().collect()
    };
    choices.retain(|&action| action != ClickAction::Command);
    choices
}

/// "Top half" / "Bottom half" of a vertical edge, "Left half" / "Right half" of the others.
fn half_names(section: Section) -> [&'static str; 2] {
    if section.is_vertical() {
        ["Top half", "Bottom half"]
    } else {
        ["Left half", "Right half"]
    }
}

fn ui<R>(f: impl FnOnce(&mut Ui) -> R) -> Option<R> {
    UI.with(|c| c.try_borrow_mut().ok().and_then(|mut g| g.as_mut().map(f)))
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

fn px(v: f32, scale: f32) -> i32 {
    (v * scale).round() as i32
}

// ---------------------------------------------------------------- public entry points

/// Opens the settings window, or brings the open one to the front.
pub fn show() {
    if let Some(hwnd) = ui(|u| u.hwnd) {
        unsafe {
            reveal(hwnd);
        }
        return;
    }
    create();
}

unsafe fn reveal(hwnd: HWND) {
    let cmd = if IsIconic(hwnd).as_bool() { SW_RESTORE } else { SW_SHOW };
    let _ = ShowWindow(hwnd, cmd);
    // Windows may override the first ShowWindow with the launcher's hidden startup state.
    if !IsWindowVisible(hwnd).as_bool() || IsIconic(hwnd).as_bool() {
        let _ = ShowWindow(hwnd, SW_RESTORE);
    }
    let _ = SetForegroundWindow(hwnd);
}

/// The settings were replaced from settings.json: show the new values if the window is open.
pub fn reload() {
    let Some((hwnd, enabled, activation, speed, edge_trk, corner_trk, pad, fullscreen)) = ui(|u| {
        (
            u.hwnd,
            u.enabled,
            u.activation,
            u.speed,
            u.edge_trk,
            u.corner_trk,
            u.pad,
            u.fullscreen,
        )
    }) else {
        return;
    };
    let st = app::read_settings(|s| s.clone()).unwrap_or_default();
    let pct = |f: f64, lo: i32, hi: i32| ((f * 100.0).round() as i32).clamp(lo, hi);
    end_recording(); // the box being recorded into is about to be rebuilt
    LOADING.with(|l| l.set(true));
    unsafe {
        set_all_click_box(activation, &st);
        SendMessageW(speed, CB_SETCURSEL, WPARAM(st.speed as usize), LPARAM(0));
        SendMessageW(fullscreen, BM_SETCHECK, WPARAM(st.off_in_fullscreen as usize), LPARAM(0));
        refresh_switch_control(enabled, st.enabled);
        SendMessageW(edge_trk, TBM_SETPOS, WPARAM(1), LPARAM(pct(st.edge_depth, 5, 25) as isize));
        SendMessageW(corner_trk, TBM_SETPOS, WPARAM(1), LPARAM(pct(st.corner_size, 8, 30) as isize));
        let _ = InvalidateRect(pad, None, false);
    }
    LOADING.with(|l| l.set(false));
    fill_profiles();
    post_rebuild(hwnd); // the section editor reads the new settings when it is rebuilt
}

/// Lets the dialog manager handle Tab / arrow keys for the window's controls.
pub fn pre_translate(msg: &MSG) -> bool {
    if RECORDING.with(|r| r.get()) != 0 {
        return false; // a key combination is being recorded: every key belongs to the box
    }
    let Some(hwnd) = ui(|u| u.hwnd) else { return false };
    if msg.message == WM_KEYDOWN && msg.wParam.0 == 13 && narrow() && ui(|u| u.fixed.get(6) == Some(&msg.hwnd)).unwrap_or(false) {
        jump(hwnd, pad_view::selected());
        return true;
    }
    unsafe {
        let handled = (msg.hwnd == hwnd || IsChild(hwnd, msg.hwnd).as_bool()) && IsDialogMessageW(hwnd, msg).as_bool();
        if handled && msg.message == WM_KEYDOWN && msg.wParam.0 == 9 {
            ensure_focus_visible(hwnd);
        }
        handled
    }
}

// ---------------------------------------------------------------- creation

fn create() {
    pad_view::register();
    unsafe {
        let instance = GetModuleHandleW(None).unwrap_or_default();
        let class = w!("EdgeFlowSettingsWindow");
        let icon_big = crate::tray::make_icon(32);
        let icon_small = crate::tray::make_icon(16);
        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(wnd_proc),
            hInstance: instance.into(),
            lpszClassName: class,
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            hbrBackground: HBRUSH((COLOR_3DFACE.0 + 1) as usize as *mut c_void),
            hIcon: icon_big,
            hIconSm: icon_small,
            ..Default::default()
        };
        RegisterClassExW(&wc);

        let hwnd = match CreateWindowExW(
            WS_EX_CONTROLPARENT,
            class,
            w!("EdgeFlow  \u{2014}  Touchpad settings"),
            WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            900,
            640,
            None,
            None,
            instance,
            None,
        ) {
            Ok(h) => h,
            Err(e) => {
                crate::log::error(format!("could not create the settings window: {e}"));
                return;
            }
        };

        use windows::Win32::Graphics::Dwm::*;
        let dark = 1i32;
        let _ = DwmSetWindowAttribute(hwnd, DWMWA_USE_IMMERSIVE_DARK_MODE, &dark as *const _ as _, 4);
        let dpi = GetDpiForWindow(hwnd).max(96);
        SetTimer(hwnd, 711, 1200, None);
        let scale = dpi as f32 / 96.0;
        // size the window for a 900x630 client area at this DPI, centred on the screen
        let mut want = RECT {
            left: 0,
            top: 0,
            right: px(1160.0, scale),
            bottom: px(782.0, scale),
        };
        let _ = AdjustWindowRectExForDpi(&mut want, WS_OVERLAPPEDWINDOW, false, WS_EX_CONTROLPARENT, dpi);
        let (ww, wh) = (want.right - want.left, want.bottom - want.top);
        let mut work = RECT::default();
        let _ = SystemParametersInfoW(
            SPI_GETWORKAREA,
            0,
            Some(&mut work as *mut _ as *mut c_void),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        );
        let (sw, sh) = (work.right.max(1), work.bottom.max(1));
        let (ww, wh) = if sw > 1 && sh > 1 {
            (ww.min(sw), wh.min(sh))
        } else {
            (ww, wh)
        };
        let _ = SetWindowPos(
            hwnd,
            None,
            (sw - ww) / 2,
            (sh - wh) / 2,
            ww,
            wh,
            SWP_NOZORDER | SWP_NOACTIVATE,
        );

        let (font, bold, big) = make_fonts(dpi);
        UI.with(|c| {
            *c.borrow_mut() = Some(Ui {
                hwnd,
                dpi,
                font,
                bold,
                big,
                icon_big,
                icon_small,
                fixed: Vec::new(),
                enabled: HWND::default(),
                activation: HWND::default(),
                speed: HWND::default(),
                startup: HWND::default(),
                fullscreen: HWND::default(),
                profile: HWND::default(),
                add_app: HWND::default(),
                remove_app: HWND::default(),
                export: HWND::default(),
                import: HWND::default(),
                pad: HWND::default(),
                edge_trk: HWND::default(),
                corner_trk: HWND::default(),
                tip: HWND::default(),
                detail: Vec::new(),
                gray: HashSet::new(),
                bad_boxes: HashSet::new(),
                record_pairs: Vec::new(),
                bad_brush: CreateSolidBrush(COLORREF(255 | 228 << 8 | 228 << 16)),
            });
        });
        create_controls(hwnd);
        layout(hwnd);
        build_detail(pad_view::selected());
        reveal(hwnd);
    }
}

/// Segoe UI at the system message-box size for this DPI, plus a bold variant.
fn make_fonts(dpi: u32) -> (HFONT, HFONT, HFONT) {
    unsafe {
        let mut ncm = NONCLIENTMETRICSW {
            cbSize: std::mem::size_of::<NONCLIENTMETRICSW>() as u32,
            ..Default::default()
        };
        let ok = SystemParametersInfoForDpi(
            SPI_GETNONCLIENTMETRICS.0,
            ncm.cbSize,
            Some(&mut ncm as *mut _ as *mut c_void),
            0,
            dpi,
        )
        .is_ok();
        let mut lf = if ok { ncm.lfMessageFont } else { LOGFONTW::default() };
        if !ok {
            lf.lfHeight = -((9.0 * dpi as f32 / 72.0).round() as i32);
            for (i, c) in "Segoe UI".encode_utf16().enumerate() {
                lf.lfFaceName[i] = c;
            }
        }
        lf.lfHeight = -px(14.5, dpi as f32 / 96.0);
        let normal = CreateFontIndirectW(&lf);
        lf.lfWeight = 600;
        let bold = CreateFontIndirectW(&lf);
        lf.lfHeight = (lf.lfHeight as f32 * 1.4).round() as i32; // the on/off switch
        let big = CreateFontIndirectW(&lf);
        (normal, bold, big)
    }
}

#[allow(clippy::too_many_arguments)]
fn make_child(parent: HWND, class: PCWSTR, text: &str, style: u32, ex: u32, id: u16, font: HFONT) -> HWND {
    unsafe {
        let instance = GetModuleHandleW(None).unwrap_or_default();
        let t = wide(text);
        let h = CreateWindowExW(
            WINDOW_EX_STYLE(ex),
            class,
            PCWSTR(t.as_ptr()),
            WINDOW_STYLE(style | WS_CHILD.0 | WS_VISIBLE.0),
            0,
            0,
            10,
            10,
            parent,
            HMENU(id as usize as *mut c_void),
            instance,
            None,
        )
        .unwrap_or_default();
        SendMessageW(h, WM_SETFONT, WPARAM(font.0 as usize), LPARAM(1));
        let kind = if class.as_wide() == w!("BUTTON").as_wide() {
            match style & 15 {
                BS_AUTOCHECKBOX | BS_3STATE => 1,
                BS_PUSHBUTTON => 4,
                _ => 0,
            }
        } else if class.as_wide() == w!("COMBOBOX").as_wide() {
            2
        } else if class.as_wide() == w!("msctls_trackbar32").as_wide() {
            3
        } else {
            0
        };
        if kind != 0 {
            let _ = SetWindowSubclass(h, Some(skin), 900, kind);
        }
        if kind == 2 && matches!(id, ID_PROFILE | ID_SLIDE | ID_SPEED) {
            let height = px(28., GetDpiForWindow(parent) as f32 / 96.);
            SendMessageW(h, CB_SETITEMHEIGHT, WPARAM(usize::MAX), LPARAM(height as isize));
        }

        h
    }
}

fn create_controls(hwnd: HWND) {
    devices_changed();
    let Some((font, _bold)) = ui(|u| (u.font, u.bold)) else {
        return;
    };
    let st = app::read_settings(|s| s.clone()).unwrap_or_default();
    let tab = WS_TABSTOP.0;

    // drawn as a large on/off switch (see draw_switch); the text is what screen readers announce
    let enabled = make_child(
        hwnd,
        w!("BUTTON"),
        switch_text(st.enabled),
        BS_OWNERDRAW as u32 | tab,
        0,
        ID_ENABLED,
        font,
    );
    // one box for every edge and corner at once; it shows a dash when they differ
    let activation = make_child(
        hwnd,
        w!("BUTTON"),
        "Require a click on all edges and corners",
        BS_3STATE | tab,
        0,
        ID_ACTIVATION,
        font,
    );
    let speed = make_child(
        hwnd,
        w!("COMBOBOX"),
        "",
        CBS_DROPDOWNLIST | WS_VSCROLL.0 | tab,
        0,
        ID_SPEED,
        font,
    );
    let startup = make_child(
        hwnd,
        w!("BUTTON"),
        "Start with Windows",
        BS_AUTOCHECKBOX | tab,
        0,
        ID_STARTUP,
        font,
    );
    let fullscreen = make_child(
        hwnd,
        w!("BUTTON"),
        "Pause in full-screen apps and games",
        BS_AUTOCHECKBOX | tab,
        0,
        ID_FULLSCREEN,
        font,
    );
    let cap_speed = make_child(hwnd, w!("STATIC"), "Slide speed", 0, 0, 0, font);
    let cap_profile = make_child(hwnd, w!("STATIC"), "Profile", 0, 0, 0, font);
    let profile = make_child(
        hwnd,
        w!("COMBOBOX"),
        "",
        CBS_DROPDOWNLIST | WS_VSCROLL.0 | tab,
        0,
        ID_PROFILE,
        font,
    );
    let add_app = make_child(
        hwnd,
        w!("BUTTON"),
        "+  Add App",
        BS_OWNERDRAW as u32 | tab,
        0,
        ID_ADD_APP,
        font,
    );
    let remove_app = make_child(
        hwnd,
        w!("BUTTON"),
        "☷   Manage Profiles",
        BS_OWNERDRAW as u32 | tab,
        0,
        ID_REMOVE_APP,
        font,
    );
    let export = make_child(
        hwnd,
        w!("BUTTON"),
        "⇧   Export",
        BS_OWNERDRAW as u32 | tab,
        0,
        ID_EXPORT,
        font,
    );
    let import = make_child(
        hwnd,
        w!("BUTTON"),
        "⇩   Import",
        BS_OWNERDRAW as u32 | tab,
        0,
        ID_IMPORT,
        font,
    );

    LOADING.with(|l| l.set(true));
    unsafe {
        set_all_click_box(activation, &st);
        for text in ["Slow", "Medium", "Fast"] {
            SendMessageW(speed, CB_ADDSTRING, WPARAM(0), LPARAM(wide(text).as_ptr() as isize));
        }
        SendMessageW(speed, CB_SETCURSEL, WPARAM(st.speed as usize), LPARAM(0));
        SendMessageW(startup, BM_SETCHECK, WPARAM(startup::enabled() as usize), LPARAM(0));
        SendMessageW(fullscreen, BM_SETCHECK, WPARAM(st.off_in_fullscreen as usize), LPARAM(0));
    }
    LOADING.with(|l| l.set(false));

    let pad = make_child(hwnd, pad_view::CLASS, "", WS_TABSTOP.0, 0, 0, font);
    let prefs = make_child(
        hwnd,
        w!("BUTTON"),
        "Preferences",
        BS_OWNERDRAW as u32 | tab,
        0,
        ID_PREFS,
        font,
    );

    let edge_cap = make_child(hwnd, w!("STATIC"), "Edge size", 0, 0, 0, font);
    let corner_cap = make_child(hwnd, w!("STATIC"), "Corner size", 0, 0, 0, font);
    let edge_trk = make_child(hwnd, w!("msctls_trackbar32"), "", TBS_NOTICKS | tab, 0, 0, font);
    let corner_trk = make_child(hwnd, w!("msctls_trackbar32"), "", TBS_NOTICKS | tab, 0, 0, font);
    let pct = |f: f64, lo: i32, hi: i32| ((f * 100.0).round() as i32).clamp(lo, hi);
    unsafe {
        SendMessageW(edge_trk, TBM_SETRANGE, WPARAM(1), LPARAM(5 | (25 << 16)));
        SendMessageW(edge_trk, TBM_SETTICFREQ, WPARAM(5), LPARAM(0));
        SendMessageW(edge_trk, TBM_SETPOS, WPARAM(1), LPARAM(pct(st.edge_depth, 5, 25) as isize));
        SendMessageW(corner_trk, TBM_SETRANGE, WPARAM(1), LPARAM(8 | (30 << 16)));
        SendMessageW(corner_trk, TBM_SETTICFREQ, WPARAM(2), LPARAM(0));
        SendMessageW(corner_trk, TBM_SETPOS, WPARAM(1), LPARAM(pct(st.corner_size, 8, 30) as isize));
    }
    let btn = |id, text| make_child(hwnd, w!("BUTTON"), text, BS_OWNERDRAW as u32 | tab, 0, id, font);
    let search_label = make_child(hwnd, w!("STATIC"), "Search gestures", 0, 0, 0, font);
    unsafe {
        let _ = ShowWindow(search_label, SW_HIDE);
    }
    let search_box = make_child(hwnd, w!("EDIT"), "", ES_AUTOHSCROLL as u32 | tab, 0, ID_SEARCH, font);
    unsafe {
        let _ = SetWindowSubclass(search_box, Some(search_paint), 954, 0);
        SendMessageW(
            search_box,
            EM_SETCUEBANNER,
            WPARAM(1),
            LPARAM(w!("Search gestures…").as_ptr() as isize),
        );
    }
    let extra = [
        search_box,
        btn(ID_CUSTOM, "＋  Custom Gesture"),
        btn(ID_SENS, "☷  Sensitivity"),
        btn(ID_OS, "Windows Touchpad"),
        btn(ID_HELP, "?"),
        search_label,
        btn(ID_VIEW, "Zone editor  ›"),
    ];
    let guide = make_child(
        hwnd,
        w!("BUTTON"),
        "▣   Gesture Guide",
        BS_OWNERDRAW as u32 | tab,
        0,
        ID_GUIDE,
        font,
    );
    let tip = make_child(hwnd, w!("STATIC"), TIP_ALL_APPS, SS_NOPREFIX, 0, 0, font);

    ui(|u| {
        u.fixed = vec![cap_speed, edge_cap, corner_cap, cap_profile, guide, prefs];
        u.fixed.extend(extra);
        u.profile = profile;
        u.add_app = add_app;
        u.remove_app = remove_app;
        u.export = export;
        u.import = import;
        u.enabled = enabled;
        u.activation = activation;
        u.speed = speed;
        u.startup = startup;
        u.fullscreen = fullscreen;
        u.pad = pad;
        u.edge_trk = edge_trk;
        u.corner_trk = corner_trk;
        u.tip = tip;
        u.gray.insert(tip.0 as isize);
    });
    fill_profiles();
}

/// Fills the "Settings for" list and selects the chosen app, falling back to all apps when that app's
/// profile is gone.
fn fill_profiles() {
    let Some((profile, remove, tip)) = ui(|u| (u.profile, u.remove_app, u.tip)) else {
        return;
    };
    let apps: Vec<String> =
        app::read_settings(|s| s.apps.iter().map(|p| settings::app_name(&p.app)).collect()).unwrap_or_default();
    let chosen = selected_profile()
        .map(|a| settings::app_name(&a))
        .filter(|a| apps.contains(a));
    PROFILE.with(|p| *p.borrow_mut() = chosen.clone());
    LOADING.with(|l| l.set(true));
    unsafe {
        SendMessageW(profile, CB_RESETCONTENT, WPARAM(0), LPARAM(0));
        SendMessageW(profile, CB_ADDSTRING, WPARAM(0), LPARAM(wide("All apps").as_ptr() as isize));
        for a in &apps {
            SendMessageW(profile, CB_ADDSTRING, WPARAM(0), LPARAM(wide(a).as_ptr() as isize));
        }
        let index = chosen.and_then(|c| apps.iter().position(|a| *a == c)).map_or(0, |i| i + 1);
        SendMessageW(profile, CB_SETCURSEL, WPARAM(index), LPARAM(0));
        let _ = EnableWindow(remove, true);
        // the hint line explains what the chosen view edits
        let text = match selected_profile() {
            Some(app) => format!("Orange outlines show custom actions for {app}."),
            None => TIP_ALL_APPS.to_string(),
        };
        let t = wide(&text);
        let _ = SetWindowTextW(tip, PCWSTR(t.as_ptr()));
    }
    LOADING.with(|l| l.set(false));
}

fn move_to(h: HWND, x: i32, y: i32, w: i32, hgt: i32) {
    unsafe {
        let _ = MoveWindow(h, x, y - SCROLL_Y.with(Cell::get), w.max(1), hgt.max(1), true);
    }
}

/// Positions every fixed control for the current client size and DPI.
fn position_controls(hwnd: HWND) {
    let Some((
        u_dpi,
        fixed,
        enabled,
        activation,
        speed,
        startup,
        fullscreen,
        pad,
        edge_trk,
        corner_trk,
        tip,
        profile,
        add_app,
        remove_app,
    )) = ui(|u| {
        (
            u.dpi,
            u.fixed.clone(),
            u.enabled,
            u.activation,
            u.speed,
            u.startup,
            u.fullscreen,
            u.pad,
            u.edge_trk,
            u.corner_trk,
            u.tip,
            u.profile,
            u.add_app,
            u.remove_app,
        )
    })
    else {
        return;
    };
    let s = u_dpi as f32 / 96.0;
    let mut client = RECT::default();
    unsafe {
        let _ = GetClientRect(hwnd, &mut client);
    }
    if client.bottom <= 0 || client.right <= 0 {
        return;
    }
    let old_offset = SCROLL_Y.with(Cell::get);
    let d = unsafe { arrange_viewport(hwnd, client, s) };
    let previous = CURRENT.with(|v| v.replace(Some(d)));
    let p = |n| px(n, s);
    let (cw, ch) = (d.width, d.height);
    let m = p(22.);
    let right = cw - m;
    let top = d.top;
    let header = d.header;
    let bottom = d.bottom;
    let split = d.editor_left;
    let map_right = d.map_end + p(18.);
    let row = header + p(if d.compact { 8. } else { 18. });
    move_to(fixed[4], right - p(147.), header / 2 - p(17.), p(147.), p(34.));
    move_to(fixed[5], right - p(309.), header / 2 - p(17.), p(111.), p(34.));
    move_to(fixed[10], right - p(190.), header / 2 - p(17.), p(34.), p(34.));
    move_to(fixed[3], m, row + p(6.), p(51.), p(23.));
    let width = if d.compact {
        (cw - p(392.)).min(p(256.))
    } else {
        (cw - p(770.)).clamp(p(86.), p(150.))
    };
    move_to(profile, m + p(54.), row, width, p(240.));
    let bx = m + p(66.) + width;
    move_to(add_app, bx, row, p(100.), p(32.));
    move_to(remove_app, bx + p(110.), row, p(150.), p(32.));
    let (export, import) = ui(|u| (u.export, u.import)).unwrap_or_default();
    let second = if d.compact { row + p(43.) } else { row };
    let files = if d.compact { m } else { bx + p(274.) };
    move_to(import, files, second, p(91.), p(32.));
    move_to(export, files + p(101.), second, p(91.), p(32.));
    move_to(enabled, right - p(207.), second - p(2.), p(207.), p(36.));
    let view = fixed[12];
    if d.compact {
        move_to(view, m + p(202.), second, p(130.), p(32.));
        let label = if d.editor { "‹  Touchpad map" } else { "Zone editor  ›" };
        if read_text(view) != label {
            unsafe {
                let _ = SetWindowTextW(view, PCWSTR(wide(label).as_ptr()));
            }
        }
    }
    visibility(view, d.compact);
    for h in [pad, fixed[6], fixed[7], fixed[8], fixed[9]] {
        visibility(h, d.show_map());
    }
    let tip_width = if d.compact { right - m } else { split - m - p(30.) };
    move_to(tip, m, ch - p(29.), tip_width, p(21.));
    move_to(
        pad,
        m + p(6.),
        top + p(58.),
        map_right - m - p(30.),
        (bottom - top - p(103.)).max(10),
    );
    move_to(fixed[6], map_right - p(196.), top + p(25.), p(150.), p(20.));
    let bw = ((map_right - m - p(72.)) / 3).min(p(166.));
    for i in 0..3 {
        move_to(
            fixed[7 + i],
            m + p(18.) + (bw + p(8.)) * i as i32,
            bottom - p(37.),
            bw,
            p(26.),
        );
    }
    // Move the existing editor as a unit during a drag. Reflow wrapped
    // rows once the size settles, outside the native sizing callback.
    if let Some(prev) = previous {
        let dx = split - prev.editor_left;
        let dy = top - prev.top + old_offset - SCROLL_Y.with(Cell::get);
        let items = ui(|u| u.detail.clone()).unwrap_or_default();
        for h in items {
            visibility(h, d.show_editor());
            if (dx != 0 || dy != 0) && d.show_editor() {
                unsafe {
                    let mut old = RECT::default();
                    if GetWindowRect(h, &mut old).is_ok() {
                        let mut pt = windows::Win32::Foundation::POINT { x: old.left, y: old.top };
                        let _ = ScreenToClient(hwnd, &mut pt);
                        let _ = SetWindowPos(
                            h,
                            None,
                            pt.x + dx,
                            pt.y + dy,
                            0,
                            0,
                            SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
                        );
                    }
                }
            }
        }
    }

    let x = split + p(20.);
    let w = right - x - p(20.);
    move_to(fixed[0], x, top + p(78.), p(119.), p(23.));
    move_to(speed, x + p(130.), top + p(73.), w - p(130.), p(190.));
    move_to(startup, x, top + p(119.), w, p(24.));
    move_to(fullscreen, x, top + p(152.), w, p(24.));
    move_to(activation, x, top + p(185.), w, p(24.));
    move_to(fixed[1], x, top + p(249.), w - p(82.), p(22.));
    move_to(edge_trk, x, top + p(278.), w, p(26.));
    move_to(fixed[2], x, top + p(315.), w - p(82.), p(22.));
    move_to(corner_trk, x, top + p(344.), w, p(26.));
    update_preferences();
    unsafe {
        let _ = InvalidateRect(hwnd, None, true);
    }
}

fn update_preferences() {
    let pref = PREFS.with(|p| p.get()) && CURRENT.with(Cell::get).is_some_and(|d| d.show_editor());
    if let Some((handles, button)) = ui(|u| {
        (
            [
                u.fixed[0],
                u.fixed[1],
                u.fixed[2],
                u.speed,
                u.startup,
                u.fullscreen,
                u.activation,
                u.edge_trk,
                u.corner_trk,
            ],
            u.fixed[5],
        )
    }) {
        unsafe {
            for h in handles {
                visibility(h, pref);
            }
            let _ = SetWindowTextW(
                button,
                PCWSTR(wide(if pref { "Back to editor" } else { "⚙  Settings" }).as_ptr()),
            );
            let _ = InvalidateRect(button, None, true);
        }
    }
}

// ---------------------------------------------------------------- section editor

fn destroy_detail() {
    let list = ui(|u| {
        u.gray.clear();
        u.bad_boxes.clear();
        u.record_pairs.clear();
        std::mem::take(&mut u.detail)
    })
    .unwrap_or_default();
    unsafe {
        for h in list {
            let _ = DestroyWindow(h);
        }
        // the tip stays gray
    }
    ui(|u| {
        let tip = u.tip.0 as isize;
        u.gray.insert(tip);
    });
}

/// A small layout cursor for stacking controls inside the editor group.
struct Cursor {
    x: i32,
    y: i32,
    width: i32,
    /// The lower end of the group: a `hint` that would go past it is left out.
    bottom: i32,
    scale: f32,
    parent: HWND,
    font: HFONT,
    bold: HFONT,
}

impl Cursor {
    fn gap(&mut self, v: f32) {
        self.y += px(v, self.scale);
    }

    fn register(&self, h: HWND, gray: bool) {
        ui(|u| {
            u.detail.push(h);
            if gray {
                u.gray.insert(h.0 as isize);
            }
        });
    }

    /// A wrapped paragraph of text.
    fn para(&mut self, text: &str, bold: bool, gray: bool, below: f32) -> HWND {
        let font = if bold { self.bold } else { self.font };
        let h = make_child(self.parent, w!("STATIC"), text, SS_NOPREFIX, 0, 0, font);
        let height = measure(self.parent, font, text, self.width);
        move_to(h, self.x, self.y, self.width, height);
        self.y += height + px(below, self.scale);
        self.register(h, gray);
        h
    }

    /// Gray text that helps but isn't needed: shown only when there is room for all of it. Put hints
    /// last, so the controls always fit; a taller window shows more of them.
    fn hint(&mut self, text: &str) {
        if self.y + measure(self.parent, self.font, text, self.width) <= self.bottom {
            self.para(text, false, true, 6.0);
        }
    }

    fn combo(&mut self, id: u16, items: &[&str], selected: usize, below: f32) -> HWND {
        let h = make_child(
            self.parent,
            w!("COMBOBOX"),
            "",
            CBS_DROPDOWNLIST | WS_VSCROLL.0 | WS_TABSTOP.0,
            0,
            id,
            self.font,
        );
        LOADING.with(|l| l.set(true));
        unsafe {
            for it in items {
                SendMessageW(h, CB_ADDSTRING, WPARAM(0), LPARAM(wide(it).as_ptr() as isize));
            }
            SendMessageW(h, CB_SETCURSEL, WPARAM(selected), LPARAM(0));
        }
        LOADING.with(|l| l.set(false));
        let row = px(if id == ID_SLIDE { 32. } else { 25. }, self.scale);
        move_to(h, self.x, self.y, self.width, px(260.0, self.scale));
        self.y += row + px(below, self.scale);
        self.register(h, false);
        h
    }

    /// A checkbox on its own line.
    fn check(&mut self, id: u16, text: &str, checked: bool, below: f32) -> HWND {
        let h = make_child(
            self.parent,
            w!("BUTTON"),
            text,
            BS_AUTOCHECKBOX | WS_TABSTOP.0,
            0,
            id,
            self.font,
        );
        unsafe {
            SendMessageW(h, BM_SETCHECK, WPARAM(checked as usize), LPARAM(0));
        }
        move_to(h, self.x, self.y, self.width, px(22.0, self.scale));
        self.y += px(22.0 + below, self.scale);
        self.register(h, false);
        h
    }

    /// An edit box with an optional button to its right.
    fn edit_row(&mut self, id: u16, text: &str, button: Option<(u16, &str)>, shortcut: bool, below: f32) -> (HWND, Option<HWND>) {
        let row = px(24.0, self.scale);
        let btn_w = px(78.0, self.scale);
        let edit_w = if button.is_some() {
            self.width - btn_w - px(6.0, self.scale)
        } else {
            self.width
        };
        let edit = make_child(
            self.parent,
            w!("EDIT"),
            "",
            ES_AUTOHSCROLL | WS_TABSTOP.0,
            WS_EX_CLIENTEDGE.0,
            id,
            self.font,
        );
        LOADING.with(|l| l.set(true));
        unsafe {
            let t = wide(text);
            let _ = SetWindowTextW(edit, PCWSTR(t.as_ptr()));
        }
        LOADING.with(|l| l.set(false));
        move_to(edit, self.x, self.y, edit_w, row);
        self.register(edit, false);
        if shortcut {
            unsafe {
                let _ = SetWindowSubclass(edit, Some(shortcut_proc), SHORTCUT_SUBCLASS_ID, 0);
            }
        }
        let btn = button.map(|(bid, label)| {
            let b = make_child(
                self.parent,
                w!("BUTTON"),
                label,
                BS_PUSHBUTTON | WS_TABSTOP.0,
                0,
                bid,
                self.font,
            );
            move_to(b, self.x + edit_w + px(6.0, self.scale), self.y, btn_w, row);
            self.register(b, false);
            b
        });
        self.y += row + px(below, self.scale);
        (edit, btn)
    }
}

/// Height needed to show `text` word-wrapped to `width` pixels in `font`.
fn measure(hwnd: HWND, font: HFONT, text: &str, width: i32) -> i32 {
    if text.is_empty() || width <= 0 {
        return 0;
    }
    unsafe {
        let hdc = GetDC(hwnd);
        let old = SelectObject(hdc, font);
        let mut rc = RECT {
            left: 0,
            top: 0,
            right: width,
            bottom: 0,
        };
        let mut wt: Vec<u16> = text.encode_utf16().collect();
        DrawTextW(hdc, &mut wt, &mut rc, DT_CALCRECT | DT_WORDBREAK | DT_NOPREFIX);
        SelectObject(hdc, old);
        ReleaseDC(hwnd, hdc);
        rc.bottom + 2
    }
}

fn build_detail(section: Section) {
    let Some(d) = CURRENT.with(Cell::get) else {
        return;
    };
    end_recording();
    destroy_detail();
    let Some((parent, dpi, font, bold)) = ui(|u| (u.hwnd, u.dpi, u.font, u.bold)) else {
        return;
    };
    if PREFS.with(|p| p.get()) || !d.show_editor() {
        unsafe {
            let _ = InvalidateRect(parent, None, true);
        }
        return;
    }
    let scale = dpi as f32 / 96.0;
    let st = view_settings();
    let pad = px(20.0, scale);
    let mut c = Cursor {
        x: d.editor_left + pad,
        y: d.top + px(if d.bottom - d.top < px(515., scale) { 72. } else { 84. }, scale),
        width: d.width - px(22., scale) - d.editor_left - 2 * pad,
        bottom: d.bottom - px(6.0, scale),
        scale,
        parent,
        font,
        bold,
    };
    let profile = selected_profile();
    let own = overrides(section);
    if let Some(app) = &profile {
        let check = make_child(
            parent,
            w!("BUTTON"),
            &format!("Different in {app}"),
            BS_AUTOCHECKBOX | WS_TABSTOP.0,
            0,
            ID_OVERRIDE,
            bold,
        );
        unsafe {
            SendMessageW(check, BM_SETCHECK, WPARAM(own as usize), LPARAM(0));
        }
        move_to(check, c.x, c.y, c.width, px(22.0, scale));
        c.y += px(30.0, scale);
        c.register(check, false);
    }
    let first_editor_control = ui(|u| u.detail.len()).unwrap_or(0);
    let list = STEPS
        .with(|s| s.get())
        .filter(|&slot| view_spec(section, slot).action == ClickAction::Several);
    STEPS.with(|s| s.set(list));
    if let Some(slot) = list {
        build_steps(&mut c, section, slot);
    } else if section.is_gesture() {
        build_gesture(&mut c, section, &st);
    } else if section.is_corner() {
        build_corner(&mut c, section, &st);
    } else {
        build_edge(&mut c, section, &st);
    }
    if profile.is_some() && !own {
        // shown for reference: these are the all-apps settings, edited when "All apps" is chosen
        let list = ui(|u| u.detail[first_editor_control..].to_vec()).unwrap_or_default();
        for h in list {
            unsafe {
                let _ = EnableWindow(h, false);
            }
        }
    }
    unsafe {
        let _ = InvalidateRect(parent, None, true);
    }
}

fn slide_labels(action: SlideAction) -> Option<(&'static str, &'static str)> {
    match action {
        SlideAction::Brightness => Some(("Dimmer", "Brighter")),
        SlideAction::Volume => Some(("Quieter", "Louder")),
        SlideAction::Zoom => Some(("Zoom out", "Zoom in")),
        SlideAction::Seek => Some(("Rewind", "Forward")),
        SlideAction::Tracks | SlideAction::Desktops => Some(("Previous", "Next")),
        _ => None,
    }
}

fn build_edge(c: &mut Cursor, section: Section, st: &Settings) {
    let whole = st.section(section);
    let split = whole.second_half.is_some();
    let second = split && pad_view::selected_half();
    let v = whole.half(second).clone();
    if split {
        c.check(ID_SPLIT, "Split into two independent zones", split, 4.0);
    }
    if split {
        c.combo(ID_HALF, &half_names(section), second as usize, 10.0);
        c.para("Action for this half", true, false, 4.0);
    } else {
        c.para("Slide Action", true, false, 8.0);
    }
    let tiles = selected_profile().is_none()
        && !split
        && CURRENT.with(Cell::get).is_some_and(|d| d.bottom - d.top >= px(470., c.scale))
        && slide_labels(v.slide).is_some();
    build_slide_choice(c, section, &v, tiles);
    if tiles && v.slide == SlideAction::Brightness {
        brightness_control(c);
    }
    let click = st.needs_click(section);
    let how = if click {
        "Click and hold the edge, then slide without lifting your finger."
    } else {
        "Start just outside the touchpad and slide along the edge. Lift your finger to finish."
    };
    if tiles && c.bottom - c.y > px(335., c.scale) {
        c.gap(14.);
    }
    if !split {
        c.check(
            ID_SPLIT,
            if section.is_vertical() {
                "Split into upper and lower zones"
            } else {
                "Split into left and right zones"
            },
            false,
            if tiles { 14. } else { 6. },
        );
    }
    c.check(
        ID_NEEDS_CLICK,
        "Require a physical click",
        click,
        if tiles { 18. } else { 10. },
    );
    if tiles && c.bottom - c.y > px(226., c.scale) {
        let h = make_child(
            c.parent,
            w!("BUTTON"),
            &format!(
                "Edge detection width   ·   {:.0}%             Adjust   ›",
                st.edge_depth * 100.
            ),
            BS_OWNERDRAW as u32 | WS_TABSTOP.0,
            0,
            ID_ZONE,
            c.font,
        );
        move_to(h, c.x, c.y, c.width, px(32., c.scale));
        c.register(h, false);
        c.gap(53.);
    }
    c.hint(how);
    if split {
        c.hint("The starting half determines the action. The click setting applies to both halves.");
    }
    if v.slide == SlideAction::Custom {
        c.hint(
            "Each step of the slide presses the shortcut once. \"Hold shared modifiers\" keeps Alt down until you lift your \
             finger, like holding Alt while pressing Tab.",
        );
    }
}

/// The action of an edge or a swipe, with everything that belongs to it.
fn build_slide_choice(c: &mut Cursor, section: Section, v: &SectionSettings, tiles: bool) {
    let labels_list: Vec<&str> = SlideAction::ALL.iter().map(|&a| labels::slide_long(a)).collect();
    c.combo(ID_SLIDE, &labels_list, v.slide as usize, 12.0);

    if v.slide == SlideAction::Actions {
        for slot in 0..2 {
            c.para(&format!("{}:", slot_title(section, slot, false)), false, false, 2.0);
            build_click_slot(c, &v.corner_slot(slot), slot);
            c.gap(6.0);
        }
    } else if v.slide == SlideAction::Custom {
        build_custom_keys(c, section, v);
    } else if v.slide == SlideAction::Tabs {
        // "Switch tabs" is fixed to Alt+Tab; this is the way to other keys and the presets.
        c.para(
            "Sliding sends Alt+Tab and keeps Alt held, so the window picker stays open. To use other keys, or a preset \
             such as Ctrl+Tab for browser tabs, change the keys:",
            false,
            false,
            6.0,
        );
        let button = make_child(
            c.parent,
            w!("BUTTON"),
            "Change the keys\u{2026}",
            BS_PUSHBUTTON | WS_TABSTOP.0,
            0,
            ID_CUSTOMIZE,
            c.font,
        );
        move_to(button, c.x, c.y, px(150.0, c.scale), px(28.0, c.scale));
        c.y += px(38.0, c.scale);
        c.register(button, false);
    }

    if tiles {
        c.gap(5.0);
        return;
    }
    let direction = if section.is_vertical() && v.slide == SlideAction::Brightness {
        "↑  Brighter          ↓  Dimmer"
    } else if section.is_vertical() && v.slide == SlideAction::Volume {
        "↑  Louder            ↓  Quieter"
    } else if v.slide == SlideAction::Scroll {
        match (section.is_vertical(), v.reverse) {
            (true, false) => {
                "Slide up to scroll up, down to scroll down, like dragging a scroll bar. The window under the pointer scrolls."
            }
            (true, true) => {
                "Slide up to scroll down, down to scroll up, like moving the page itself. The window under the pointer scrolls."
            }
            (false, false) => "Slide right to scroll right, left to scroll left. The window under the pointer scrolls.",
            (false, true) => "Slide right to scroll left, left to scroll right. The window under the pointer scrolls.",
        }
    } else if section.is_vertical() {
        "Slide up for more / next, down for less / previous."
    } else {
        "Slide right for forward / next, left for back / previous."
    };
    if matches!(v.slide, SlideAction::Custom | SlideAction::Actions) {
        // the two boxes already say which way does what
    } else if section.is_gesture() {
        c.para(&direction.replace("Slide", "Swipe"), false, false, 6.0);
    } else {
        c.para(direction, false, false, 16.0);
    }
    if v.slide == SlideAction::Scroll {
        c.check(ID_REVERSE, "Reverse direction (natural scrolling)", v.reverse, 4.0);
        c.check(
            ID_MOMENTUM,
            "Keep scrolling after a quick flick",
            v.momentum != Some(false),
            10.0,
        );
    }
}

/// The editor of a swipe or tap with several fingers.
fn build_gesture(c: &mut Cursor, section: Section, st: &Settings) {
    let v = st.section(section).clone();
    if matches!(section, Section::FourPinch | Section::FourSpread) {
        c.para("Action for this gesture", true, false, 4.0);
        build_click_slot(c, &v.corner_slot(0), 0);
        c.para("Pause for half a second before lifting", true, false, 4.0);
        build_click_slot(c, &v.long_press, LONG_PRESS_SLOT);
        c.check(
            ID_TWIST,
            "Two-finger PDF rotation in Microsoft Edge",
            st.edge_pdf_rotation,
            6.0,
        );
        return;
    }
    if matches!(section, Section::ThreeAcross | Section::ThreeUpDown) {
        c.check(ID_DRAG, "Three-finger drag in all apps", st.three_finger_drag, 5.0);
        c.check(ID_IPAD, "iPad navigation in all apps", st.ipad_navigation, 5.0);
        if st.ipad_navigation && !st.three_finger_drag {
            c.para("Swipe sideways to switch apps, down to search, or up for Start. Pause half a second after swiping up for Task View. Set Windows three-finger swipes to Nothing.", false, false, 6.0);
            return;
        }
        if st.three_finger_drag {
            c.para("Move three fingers to drag, then lift to drop. This replaces both three-finger swipes. Set Windows three-finger swipes to Nothing.", false, false, 6.0);
            return;
        }
    }
    if section.is_click() {
        c.para("A quick tap with these fingers:", true, false, 4.0);
        build_click_slot(c, &v.corner_slot(0), 0);
        c.gap(10.0);
        c.para(
            "Touch the touchpad with all the fingers and lift them again, without pressing it down or moving them.",
            false,
            false,
            6.0,
        );
    } else {
        c.para("Swiping with these fingers controls:", true, false, 4.0);
        build_slide_choice(c, section, &v, false);
        let presses = matches!(v.slide, SlideAction::Tracks | SlideAction::Desktops | SlideAction::Custom);
        if presses && !(v.slide == SlideAction::Custom && v.hold_modifiers) {
            c.check(ID_REPEAT, "Repeat for as long as the fingers move", v.repeat, 4.0);
        }
    }
    let n = Section::GESTURES.iter().position(|&s| s == section).map_or(3, |i| i / 3 + 3);
    let note = if n == 5 {
        "Works anywhere on the touchpad, if it can tell five fingers apart; some stop at three or four."
    } else {
        "Windows has its own three- and four-finger gestures. Set them to \"Nothing\", or both will react."
    };
    c.para(note, false, true, 6.0);
    if n < 5 {
        let button = make_child(
            c.parent,
            w!("BUTTON"),
            "Windows touchpad settings\u{2026}",
            BS_PUSHBUTTON | WS_TABSTOP.0,
            0,
            ID_TOUCHPAD,
            c.font,
        );
        move_to(button, c.x, c.y, px(190.0, c.scale), px(28.0, c.scale));
        c.register(button, false);
    }
}

fn build_custom_keys(c: &mut Cursor, section: Section, v: &crate::settings::SectionSettings) {
    let gesture = section.is_gesture();
    let slide = if gesture { "Swipe" } else { "Slide" };
    let (fwd, back) = if section.is_vertical() {
        ("up", "down")
    } else {
        ("right", "left")
    };

    let mut items: Vec<&str> = vec!["Choose a preset\u{2026}"];
    items.extend(KEY_PRESETS.iter().map(|p| p.0));
    c.combo(ID_PRESET, &items, 0, 8.0);

    c.para(&format!("{slide} {fwd} presses:"), false, false, 2.0);
    let (fwd_box, _) = c.edit_row(
        ID_FWD_BOX,
        v.forward.as_deref().unwrap_or(""),
        Some((ID_FWD_REC, "Record")),
        true,
        6.0,
    );
    c.para(&format!("{slide} {back} presses:"), false, false, 2.0);
    let (back_box, _) = c.edit_row(
        ID_BACK_BOX,
        v.back.as_deref().unwrap_or(""),
        Some((ID_BACK_REC, "Record")),
        true,
        6.0,
    );
    ui(|u| {
        u.record_pairs.push((ID_FWD_REC, fwd_box));
        u.record_pairs.push((ID_BACK_REC, back_box));
    });
    mark_validity(fwd_box);
    mark_validity(back_box);

    let hold = make_child(
        c.parent,
        w!("BUTTON"),
        if gesture {
            "Hold shared modifiers while swiping"
        } else {
            "Hold shared modifiers while sliding"
        },
        BS_AUTOCHECKBOX | WS_TABSTOP.0,
        0,
        ID_HOLD,
        c.font,
    );
    unsafe {
        SendMessageW(hold, BM_SETCHECK, WPARAM(v.hold_modifiers as usize), LPARAM(0));
    }
    move_to(hold, c.x, c.y, c.width, px(22.0, c.scale));
    c.y += px(28.0, c.scale);
    c.register(hold, false);

    c.para(
        "Record the keys, or type the ones Windows keeps to itself, like Alt+Tab or Win+Ctrl+Right.",
        false,
        true,
        6.0,
    );
}

fn build_corner(c: &mut Cursor, section: Section, st: &Settings) {
    let v = st.section(section).clone();
    let click = st.needs_click(section);
    c.check(ID_NEEDS_CLICK, "Require a physical click", click, 8.0);
    c.para(if click { "Click this corner" } else { "Tap this corner" }, true, false, 2.0);
    for i in 0..CORNER_SLOTS {
        c.gap(6.0);
        c.para(&slot_title(section, i, click), false, false, 2.0);
        build_click_slot(c, &v.corner_slot(i), i);
    }
    c.gap(10.0);
    let hint = if click {
        "This corner reacts only to a real press, never to a tap. Press and hold means keeping the touchpad pressed for half a second. Untick \"Needs a click\" if your touchpad doesn't click here (many only click near the bottom)."
    } else {
        "A tap is a quick touch that doesn't move away; the tap's own click is hidden from apps. Touch and hold means resting the finger still for half a second. Unused corners stay normal touchpad."
    };
    c.hint(hint);
}

/// What starts the action in a slot: "2 clicks", "Swipe left".
fn slot_title(section: Section, slot: usize, click: bool) -> String {
    if section.is_corner() {
        return match (slot, click) {
            (0, true) => "1 click".into(),
            (0, false) => "1 tap".into(),
            (LONG_PRESS_SLOT, true) => "Press and hold".into(),
            (LONG_PRESS_SLOT, false) => "Touch and hold".into(),
            (n, true) => format!("{} clicks", n + 1),
            (n, false) => format!("{} taps", n + 1),
        };
    }
    if section.is_click() {
        return "Tap".into();
    }
    let verb = if section.is_gesture() { "Swipe" } else { "Slide" };
    let way = match (section.is_vertical(), slot) {
        (true, 0) => "up",
        (true, _) => "down",
        (false, 0) => "right",
        (false, _) => "left",
    };
    format!("{verb} {way}")
}

/// Edits a list of actions: the list, buttons to change it, and the chosen action below.
fn build_steps(c: &mut Cursor, section: Section, slot: usize) {
    let steps = view_spec(section, slot).steps;
    let chosen = STEP.with(|s| s.get()).min(steps.len().saturating_sub(1));
    STEP.with(|s| s.set(chosen));

    let back = make_child(
        c.parent,
        w!("BUTTON"),
        "\u{2039} Back",
        BS_PUSHBUTTON | WS_TABSTOP.0,
        0,
        ID_STEPS_BACK,
        c.font,
    );
    move_to(back, c.x, c.y, px(80.0, c.scale), px(26.0, c.scale));
    c.y += px(34.0, c.scale);
    c.register(back, false);
    let title = slot_title(section, slot, view_settings().needs_click(section));
    c.para(&format!("{title}: do these one after another"), true, false, 4.0);

    let style = LBS_NOTIFY | LBS_NOINTEGRALHEIGHT | WS_VSCROLL.0 | WS_TABSTOP.0;
    let list = make_child(c.parent, w!("LISTBOX"), "", style, WS_EX_CLIENTEDGE.0, ID_STEPS, c.font);
    unsafe {
        for (i, step) in steps.iter().enumerate() {
            SendMessageW(
                list,
                LB_ADDSTRING,
                WPARAM(0),
                LPARAM(wide(&step_text(i, step)).as_ptr() as isize),
            );
        }
        SendMessageW(list, LB_SETCURSEL, WPARAM(chosen), LPARAM(0));
    }
    move_to(list, c.x, c.y, c.width, px(122.0, c.scale));
    c.y += px(128.0, c.scale);
    c.register(list, false);

    let gap = px(6.0, c.scale);
    let w = (c.width - 3 * gap) / 4;
    let buttons = [
        (ID_STEP_ADD, "Add", steps.len() < MAX_STEPS),
        (ID_STEP_REMOVE, "Remove", !steps.is_empty()),
        (ID_STEP_UP, "Move up", chosen > 0),
        (ID_STEP_DOWN, "Move down", chosen + 1 < steps.len()),
    ];
    for (i, (id, text, on)) in buttons.into_iter().enumerate() {
        let b = make_child(c.parent, w!("BUTTON"), text, BS_PUSHBUTTON | WS_TABSTOP.0, 0, id, c.font);
        move_to(b, c.x + i as i32 * (w + gap), c.y, w, px(26.0, c.scale));
        unsafe {
            let _ = EnableWindow(b, on);
        }
        c.register(b, false);
    }
    c.y += px(38.0, c.scale);

    if let Some(step) = steps.get(chosen) {
        c.para(&format!("Action {}:", chosen + 1), false, false, 2.0);
        build_click_slot(c, step, STEP_SLOT);
        c.gap(8.0);
    } else {
        c.para("Nothing here yet. Click Add for the first action.", false, false, 6.0);
    }
    c.hint("Put a Wait after opening an app, so it is ready for the next action.");
}

fn step_text(i: usize, step: &ClickSpec) -> String {
    format!("{}.  {}", i + 1, labels::step_line(step))
}

/// The drop-down for one action, with a box for its value if it has one.
fn build_click_slot(c: &mut Cursor, spec: &ClickSpec, i: usize) {
    let choices = slot_choices(i);
    let names: Vec<&str> = choices.iter().map(|&a| labels::click_long(a)).collect();
    let base = ID_CORNER_BASE + (i as u16) * 10;
    c.combo(base, &names, choices.iter().position(|&a| a == spec.action).unwrap_or(0), 4.0);
    if spec.action == ClickAction::Several {
        let text = match spec.steps.len() {
            0 => "Choose the actions\u{2026}".to_string(),
            1 => "Edit 1 action\u{2026}".to_string(),
            n => format!("Edit {n} actions\u{2026}"),
        };
        let b = make_child(
            c.parent,
            w!("BUTTON"),
            &text,
            BS_PUSHBUTTON | WS_TABSTOP.0,
            0,
            base + 3,
            c.font,
        );
        move_to(b, c.x, c.y, c.width, px(24.0, c.scale));
        c.y += px(26.0, c.scale);
        c.register(b, false);
    }
    if labels::needs_value(spec.action) {
        let button = match spec.action {
            ClickAction::App => Some((base + 2, "Browse\u{2026}")),
            ClickAction::Keys => Some((base + 2, "Record")),
            _ => None,
        };
        let (edit, _) = c.edit_row(
            base + 1,
            spec.value.as_deref().unwrap_or(""),
            button,
            spec.action == ClickAction::Keys,
            2.0,
        );
        if spec.action == ClickAction::Keys {
            ui(|u| u.record_pairs.push((base + 2, edit)));
        }
        let hint = wide(labels::placeholder(spec.action));
        unsafe {
            SendMessageW(edit, EM_SETCUEBANNER, WPARAM(1), LPARAM(hint.as_ptr() as isize));
        }
        mark_box(edit, labels::is_valid(spec.action, spec.value.as_deref().unwrap_or("")));
    }
}

// ---------------------------------------------------------------- change handling

fn changed() {
    app::settings_changed();
    refresh_pad();
}

fn switch_text(on: bool) -> &'static str {
    if on {
        "Edge Detection: Active"
    } else {
        "Edge Detection: Paused"
    }
}

/// The on/off switch shows the setting: repaint it, and keep its text (read by screen readers) in step.
fn refresh_switch_control(control: HWND, on: bool) {
    unsafe {
        let t = wide(switch_text(on));
        let _ = SetWindowTextW(control, PCWSTR(t.as_ptr()));
        let _ = InvalidateRect(control, None, true);
        if let Ok(owner) = GetParent(control) {
            let _ = InvalidateRect(owner, None, true);
        }
    }
}

/// The "every edge and corner needs a click" box: ticked, empty, or a dash when the sections differ.
fn set_all_click_box(control: HWND, st: &Settings) {
    const BST_INDETERMINATE: usize = 2;
    let state = match st.all_need_click() {
        Some(true) => 1,
        Some(false) => 0,
        None => BST_INDETERMINATE,
    };
    unsafe {
        SendMessageW(control, BM_SETCHECK, WPARAM(state), LPARAM(0));
    }
}

/// EdgeFlow was turned on or off elsewhere (the tray menu): update the switch if the window is open.
pub fn enabled_changed() {
    if let Some(control) = ui(|u| u.enabled) {
        refresh_switch_control(control, app::read_settings(|s| s.enabled).unwrap_or(true));
    }
}

include!("flow.rs");
include!("resize.rs");
unsafe fn draw_switch(dis: &DRAWITEMSTRUCT) {
    let r = dis.rcItem;
    let h = dis.hDC;
    let Some((font, dpi)) = ui(|u| (u.font, u.dpi)) else { return };
    let on = app::read_settings(|st| st.enabled).unwrap_or(false);
    let s = dpi as f32 / 96.;
    fill_rect(h, r, canvas());
    switch_surface(h, r, on as i32, s);
    caption(
        h,
        font,
        RECT {
            right: r.right - px(53., s),
            ..r
        },
        switch_text(on),
        if dis.itemState.0 & ODS_FOCUS.0 != 0 {
            accent_color()
        } else {
            ink()
        },
        DT_RIGHT,
    );
}
fn rgb(r: u8, g: u8, b: u8) -> COLORREF {
    COLORREF(r as u32 | (g as u32) << 8 | (b as u32) << 16)
}

fn navy() -> COLORREF {
    rgb(28, 42, 52)
}
fn canvas() -> COLORREF {
    rgb(21, 31, 43)
}

unsafe fn fill_rect(dc: HDC, r: RECT, color: COLORREF) {
    SetDCBrushColor(dc, color);
    FillRect(dc, &r, HBRUSH(GetStockObject(DC_BRUSH).0));
}

unsafe fn panel(dc: HDC, r: RECT, radius: i32, fill: COLORREF, border: COLORREF) {
    let b = SelectObject(dc, GetStockObject(DC_BRUSH));
    let pen = SelectObject(dc, GetStockObject(DC_PEN));
    SetDCBrushColor(dc, fill);
    SetDCPenColor(dc, border);
    let _ = RoundRect(dc, r.left, r.top, r.right, r.bottom, radius, radius);
    SelectObject(dc, b);
    SelectObject(dc, pen);
}

unsafe fn caption(dc: HDC, font: HFONT, mut rect: RECT, text: &str, color: COLORREF, align: DRAW_TEXT_FORMAT) {
    // DrawTextW can dereference the UTF-16 pointer even for zero characters.
    if text.is_empty() || rect.right <= rect.left || rect.bottom <= rect.top || dc.0.is_null() {
        return;
    }
    let old = SelectObject(dc, font);
    SetBkMode(dc, TRANSPARENT);
    SetTextColor(dc, color);
    let mut value = wide(text);
    let n = value.len() - 1;
    DrawTextW(
        dc,
        &mut value[..n],
        &mut rect,
        align | DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX | DT_END_ELLIPSIS,
    );
    SelectObject(dc, old);
}

unsafe fn toolbar_button(dis: &DRAWITEMSTRUCT) {
    let Some((font, dpi)) = ui(|u| (u.font, u.dpi)) else { return };
    let id = dis.CtlID as u16;
    let head = matches!(id, ID_GUIDE | ID_PREFS | ID_HELP);
    let pressed = dis.itemState.0 & ODS_SELECTED.0 != 0;
    let disabled = dis.itemState.0 & ODS_DISABLED.0 != 0;
    let focus = dis.itemState.0 & ODS_FOCUS.0 != 0 && dis.itemState.0 & ODS_NOFOCUSRECT.0 == 0;
    let (bg, fg, border) = (
        if id == ID_GUIDE { rgb(49, 65, 81) } else { control_bg() },
        if disabled { faint() } else { ink() },
        stroke(),
    );
    let h = dis.hDC;
    fill_rect(
        h,
        dis.rcItem,
        if head {
            navy()
        } else if matches!(id, ID_SENS | ID_CUSTOM | ID_OS | ID_ZONE) {
            card()
        } else {
            canvas()
        },
    );
    panel(
        h,
        dis.rcItem,
        px(14., dpi as f32 / 96.),
        if pressed { rgb(8, 111, 102) } else { bg },
        border,
    );
    let mut buf = [0u16; 64];
    let n = GetWindowTextW(dis.hwndItem, &mut buf).max(0) as usize;
    caption(
        h,
        font,
        dis.rcItem,
        &String::from_utf16_lossy(&buf[..n]),
        if pressed { rgb(255, 255, 255) } else { fg },
        DT_CENTER,
    );
    if focus {
        let mut r = dis.rcItem;
        let _ = InflateRect(&mut r, -4, -4);
        let _ = DrawFocusRect(h, &r);
    }
}

fn refresh_pad() {
    ui(|u| unsafe {
        let _ = InvalidateRect(u.pad, None, false);
    });
}

fn read_text(h: HWND) -> String {
    unsafe {
        let len = GetWindowTextLengthW(h) as usize;
        let mut buf = vec![0u16; len + 1];
        let n = GetWindowTextW(h, &mut buf) as usize;
        String::from_utf16_lossy(&buf[..n])
    }
}

fn combo_index(h: HWND) -> usize {
    let i = unsafe { SendMessageW(h, CB_GETCURSEL, WPARAM(0), LPARAM(0)) }.0;
    i.max(0) as usize
}

fn is_checked(h: HWND) -> bool {
    unsafe { SendMessageW(h, BM_GETCHECK, WPARAM(0), LPARAM(0)) }.0 == 1
}

/// Shortcut boxes turn red while their text isn't a shortcut EdgeFlow understands.
fn mark_validity(edit: HWND) {
    mark_box(edit, labels::is_valid(ClickAction::Keys, &read_text(edit)));
}

fn mark_box(edit: HWND, valid: bool) {
    let key = edit.0 as isize;
    ui(|u| {
        if !valid {
            u.bad_boxes.insert(key);
        } else {
            u.bad_boxes.remove(&key);
        }
    });
    unsafe {
        let _ = InvalidateRect(edit, None, true);
    }
}

fn on_command(hwnd: HWND, wparam: WPARAM, lparam: LPARAM) {
    if LOADING.with(|l| l.get()) {
        return;
    }
    let id = (wparam.0 & 0xFFFF) as u16;
    let code = ((wparam.0 >> 16) & 0xFFFF) as u32;
    let control = HWND(lparam.0 as *mut c_void);
    let section = pad_view::selected();

    match id {
        ID_VIEW if code == 0 => {
            PREFS.with(|v| v.set(false));
            set_editor_page(hwnd, !EDITOR_PAGE.with(Cell::get));
            build_detail(section);
        }
        ID_SEARCH if code == EN_CHANGE => {
            if read_text(control).trim().is_empty() {
                fill_profiles();
            } else {
                search(hwnd, control);
            }
        }
        ID_HELP if code == 0 => {
            message(hwnd,"Choose a zone or gesture to edit its action. Use Search to jump to one by name. Orange dots follow your fingers on the map.\n\nChoose Settings for speed, activation and zone sizes. Gesture Guide opens 46 animated examples. Changes save locally.",MB_OK|MB_ICONINFORMATION);
        }
        ID_CUSTOM if code == 0 => {
            let choices: Vec<_> = Section::GESTURES.iter().map(|s| s.name().to_string()).collect();
            let n = unsafe { popup(hwnd, control, &choices) };
            if let Some(&s) = Section::GESTURES.get(n.wrapping_sub(1)) {
                jump(hwnd, s);
            }
        }
        ID_REMOVE_APP if code == 0 => {
            let mut choices = vec!["All apps".to_owned()];
            choices.extend(
                app::read_settings(|s| s.apps.iter().map(|p| settings::app_name(&p.app)).collect::<Vec<_>>()).unwrap_or_default(),
            );
            let n = choices.len();
            choices.push("+ Add app…".to_owned());
            if let Some(name) = selected_profile() {
                choices.push(format!("Remove {name}…"));
            }
            let index = unsafe { popup(hwnd, control, &choices) };
            if index > 0 && index <= n {
                PROFILE.with(|p| *p.borrow_mut() = if index == 1 { None } else { Some(choices[index - 1].clone()) });
                STEPS.with(|s| s.set(None));
                fill_profiles();
                refresh_pad();
                post_rebuild(hwnd);
            } else if index > n {
                on_command(
                    hwnd,
                    WPARAM(if index == n + 1 {
                        ID_ADD_APP as usize
                    } else {
                        ID_REMOVE_APP as usize | (2 << 16)
                    }),
                    LPARAM(0),
                );
            }
        }

        ID_ENABLED if code == BN_CLICKED => {
            let on = app::edit_settings(|s| {
                s.enabled = !s.enabled;
                s.enabled
            })
            .unwrap_or(true);
            changed();
            refresh_switch_control(control, on);
        }
        ID_ACTIVATION if code == BN_CLICKED => {
            // ticked -> nothing needs a click; empty or mixed -> everything does
            let click = app::read_settings(|s| s.all_need_click() != Some(true)).unwrap_or(true);
            app::edit_settings(|s| s.set_all_need_click(click));
            changed();
            if let Some(st) = app::read_settings(|s| s.clone()) {
                set_all_click_box(control, &st);
            }
            build_detail(section); // the section's own box and how-to text
        }
        ID_REVERSE if code == 0 => {
            let on = is_checked(control);
            edit_half(section, |v| v.reverse = on);
            changed();
            post_rebuild(hwnd); // the direction text
        }
        ID_MOMENTUM if code == 0 => {
            let on = is_checked(control);
            edit_half(section, |v| v.momentum = if on { None } else { Some(false) });
            changed();
        }
        ID_NEEDS_CLICK if code == 0 => {
            let click = is_checked(control);
            edit_section(section, |v| v.needs_click = Some(click));
            changed();
            if let (Some(header), Some(st)) = (ui(|u| u.activation), app::read_settings(|s| s.clone())) {
                set_all_click_box(header, &st);
            }
            post_rebuild(hwnd); // titles say click or tap
        }
        ID_SPEED if code == CBN_SELCHANGE => {
            let speed = [Speed::Slow, Speed::Medium, Speed::Fast][combo_index(control).min(2)];
            app::edit_settings(|s| s.speed = speed);
            changed();
        }
        ID_STARTUP if code == 0 => startup::set_enabled(is_checked(control)),
        ID_FULLSCREEN if code == 0 => {
            let on = is_checked(control);
            app::edit_settings(|s| s.off_in_fullscreen = on);
            changed();
        }
        ID_SPLIT if code == 0 => {
            let split = is_checked(control);
            edit_section(section, |v| v.set_split(split));
            pad_view::select_half(false);
            changed();
            post_rebuild(hwnd);
        }
        ID_HALF if code == CBN_SELCHANGE => {
            pad_view::select_half(combo_index(control) == 1);
            refresh_pad();
            post_rebuild(hwnd);
        }
        ID_PROFILE if code == CBN_SELCHANGE => {
            let index = combo_index(control);
            let apps: Vec<String> =
                app::read_settings(|s| s.apps.iter().map(|p| settings::app_name(&p.app)).collect()).unwrap_or_default();
            PROFILE.with(|p| *p.borrow_mut() = index.checked_sub(1).and_then(|i| apps.get(i).cloned()));
            STEPS.with(|s| s.set(None));
            fill_profiles();
            refresh_pad();
            post_rebuild(hwnd);
        }
        ID_ADD_APP if code == 0 => {
            if let Some(path) = browse_for_app(hwnd) {
                let name = settings::app_name(&path);
                if !name.is_empty() {
                    app::edit_settings(|s| {
                        if s.profile(&name).is_none() {
                            s.apps.push(AppProfile {
                                app: name.clone(),
                                sections: Default::default(),
                            });
                        }
                    });
                    changed();
                    PROFILE.with(|p| *p.borrow_mut() = Some(name));
                    fill_profiles();
                    refresh_pad();
                    post_rebuild(hwnd);
                }
            }
        }
        ID_PREFS | ID_SENS | ID_ZONE if code == 0 => {
            set_editor_page(hwnd, true);
            PREFS.with(|p| p.set(id != ID_PREFS || !p.get()));
            STEPS.with(|s| s.set(None));
            build_detail(section);
            update_preferences();
            unsafe {
                let _ = InvalidateRect(hwnd, None, true);
            }
        }
        ID_EXPORT if code == 0 => export_settings(hwnd),
        ID_GUIDE if code == 0 => {
            let dir = settings::directory();
            let path = dir.join("EdgeFlow-guide.html");
            let result =
                std::fs::create_dir_all(&dir).and_then(|_| settings::replace_file(&path, include_bytes!("../../guide.html")));
            match result {
                Ok(()) => crate::actions::shell_open(&path.to_string_lossy()),
                Err(e) => {
                    message(hwnd, &format!("Cannot save the gesture guide: {e}"), MB_OK | MB_ICONERROR);
                }
            }
        }
        ID_IMPORT if code == 0 => import_settings(hwnd),
        ID_REMOVE_APP if code == 2 => {
            if let Some(name) = selected_profile() {
                let question = wide(&format!(
                    "Remove the settings for {name}? It will use the settings for all apps again."
                ));
                let answer = unsafe { MessageBoxW(hwnd, PCWSTR(question.as_ptr()), w!("EdgeFlow"), MB_YESNO | MB_ICONQUESTION) };
                if answer == IDYES {
                    app::edit_settings(|s| s.apps.retain(|p| settings::app_name(&p.app) != name));
                    changed();
                    PROFILE.with(|p| *p.borrow_mut() = None);
                    fill_profiles();
                    refresh_pad();
                    post_rebuild(hwnd);
                }
            }
        }
        ID_OVERRIDE if code == 0 => {
            if let Some(name) = selected_profile() {
                let own = is_checked(control);
                STEPS.with(|s| s.set(None));
                app::edit_settings(|s| s.set_override(&name, section, own));
                changed();
                post_rebuild(hwnd);
            }
        }
        ID_SLIDE if code == CBN_SELCHANGE => {
            let action = SlideAction::ALL[combo_index(control).min(SlideAction::ALL.len() - 1)];
            edit_half(section, |v| {
                v.slide = action;
                if action == SlideAction::Custom
                    && v.forward.as_deref().unwrap_or("").trim().is_empty()
                    && v.back.as_deref().unwrap_or("").trim().is_empty()
                {
                    v.forward = Some("Ctrl+Tab".into());
                    v.back = Some("Ctrl+Shift+Tab".into());
                    v.hold_modifiers = false;
                }
            });
            changed();
            post_rebuild(hwnd); // rebuild so the key fields appear or disappear
        }
        ID_PRESET if code == CBN_SELCHANGE => {
            let index = combo_index(control);
            if index > 0 {
                let (_, fwd, back, hold) = KEY_PRESETS[index - 1];
                edit_half(section, |v| {
                    v.forward = Some(fwd.into());
                    v.back = Some(back.into());
                    v.hold_modifiers = hold;
                });
                changed();
                post_rebuild(hwnd);
            }
        }
        ID_FWD_BOX | ID_BACK_BOX if code == EN_CHANGE => {
            let text = read_text(control);
            let value = (!text.is_empty()).then_some(text);
            edit_half(section, |v| {
                if id == ID_FWD_BOX {
                    v.forward = value;
                } else {
                    v.back = value;
                }
            });
            mark_validity(control);
            changed();
        }
        ID_FWD_REC | ID_BACK_REC if code == 0 => begin_recording(id),
        ID_CUSTOMIZE if code == 0 => {
            // start from what "Switch tabs" does today, so nothing changes until the user edits it
            edit_half(section, |v| {
                v.slide = SlideAction::Custom;
                v.forward = Some("Alt+Tab".into());
                v.back = Some("Alt+Shift+Tab".into());
                v.hold_modifiers = true;
            });
            changed();
            post_rebuild(hwnd); // shows the preset list and the key fields
        }
        ID_HOLD if code == 0 => {
            let on = is_checked(control);
            edit_half(section, |v| v.hold_modifiers = on);
            changed();
            if section.is_gesture() {
                post_rebuild(hwnd); // the "Repeat" box
            }
        }
        ID_TWIST if code == 0 => {
            let on = is_checked(control);
            app::edit_settings(|s| s.edge_pdf_rotation = on);
            changed();
        }
        ID_IPAD if code == 0 => {
            let on = is_checked(control);
            app::edit_settings(|s| {
                s.ipad_navigation = on;
                if on {
                    s.three_finger_drag = false;
                }
            });
            changed();
            post_rebuild(hwnd);
        }
        ID_DRAG if code == 0 => {
            let on = is_checked(control);
            app::edit_settings(|s| {
                s.three_finger_drag = on;
                if on {
                    s.ipad_navigation = false;
                }
            });
            changed();
            post_rebuild(hwnd);
        }
        ID_REPEAT if code == 0 => {
            let on = is_checked(control);
            edit_section(section, |v| v.repeat = on);
            changed();
        }
        ID_TOUCHPAD | ID_OS if code == 0 => {
            crate::actions::shell_open("ms-settings:devices-touchpad");
        }
        ID_STEPS if code == LBN_SELCHANGE => {
            let i = unsafe { SendMessageW(control, LB_GETCURSEL, WPARAM(0), LPARAM(0)) }.0;
            STEP.with(|s| s.set(i.max(0) as usize));
            post_rebuild(hwnd);
        }
        ID_STEPS_BACK if code == 0 => {
            STEPS.with(|s| s.set(None));
            post_rebuild(hwnd);
        }
        ID_STEP_ADD | ID_STEP_REMOVE | ID_STEP_UP | ID_STEP_DOWN if code == 0 => {
            let Some(list) = STEPS.with(|s| s.get()) else { return };
            let mut at = STEP.with(|s| s.get());
            edit_spec(section, list, |spec| at = change_steps(&mut spec.steps, id, at));
            STEP.with(|s| s.set(at));
            changed();
            post_rebuild(hwnd);
        }
        _ if (ID_CORNER_BASE..ID_CORNER_BASE + 10 * (STEP_SLOT as u16 + 1)).contains(&id) => {
            on_corner_command(hwnd, id, code, control, section)
        }
        _ => {}
    }
}

/// Carries out one of the buttons under a list of actions. Returns which one is chosen afterwards.
fn change_steps(steps: &mut Vec<ClickSpec>, button: u16, at: usize) -> usize {
    match button {
        ID_STEP_ADD if steps.len() < MAX_STEPS => {
            let new = (at + 1).min(steps.len());
            steps.insert(new, ClickSpec::of(ClickAction::Keys));
            new
        }
        ID_STEP_REMOVE if at < steps.len() => {
            steps.remove(at);
            at.min(steps.len().saturating_sub(1))
        }
        ID_STEP_UP if at > 0 && at < steps.len() => {
            steps.swap(at, at - 1);
            at - 1
        }
        ID_STEP_DOWN if at + 1 < steps.len() => {
            steps.swap(at, at + 1);
            at + 1
        }
        _ => at,
    }
}

fn on_corner_command(hwnd: HWND, id: u16, code: u32, control: HWND, section: Section) {
    let slot = ((id - ID_CORNER_BASE) / 10) as usize;
    let part = (id - ID_CORNER_BASE) % 10;
    match part {
        0 if code == CBN_SELCHANGE => {
            let choices = slot_choices(slot);
            let action = choices[combo_index(control).min(choices.len() - 1)];
            edit_spec(section, slot, |spec| {
                spec.choose(action);
                if action == ClickAction::Wait && spec.value.is_none() {
                    spec.value = Some("500".into());
                }
            });
            if action == ClickAction::Several {
                open_steps(slot);
            }
            changed();
            post_rebuild(hwnd);
        }
        1 if code == EN_CHANGE => {
            let text = read_text(control);
            let value = (!text.is_empty()).then_some(text);
            edit_spec(section, slot, |spec| spec.value = value);
            let spec = view_spec(section, slot);
            mark_box(control, labels::is_valid(spec.action, spec.value.as_deref().unwrap_or("")));
            if slot == STEP_SLOT {
                refresh_step_line(hwnd, &spec);
            }
            changed();
        }
        3 if code == 0 => {
            open_steps(slot);
            post_rebuild(hwnd);
        }
        2 if code == 0 && view_spec(section, slot).action == ClickAction::Keys => begin_recording(id),
        2 if code == 0 => {
            if let Some(path) = browse_for_app(hwnd) {
                // the value edit sits right before the Browse button in id order
                let edit = unsafe { GetDlgItem(hwnd, (ID_CORNER_BASE + slot as u16 * 10 + 1) as i32) }.unwrap_or_default();
                if edit != HWND::default() {
                    unsafe {
                        let t = wide(&path);
                        let _ = SetWindowTextW(edit, PCWSTR(t.as_ptr())); // fires EN_CHANGE, which saves it
                    }
                }
            }
        }
        _ => {}
    }
}

fn open_steps(slot: usize) {
    STEPS.with(|s| s.set(Some(slot)));
    STEP.with(|s| s.set(0));
}

/// Shows the chosen action's new value in the list above it while it is typed.
fn refresh_step_line(hwnd: HWND, spec: &ClickSpec) {
    let Ok(list) = (unsafe { GetDlgItem(hwnd, ID_STEPS as i32) }) else {
        return;
    };
    let i = STEP.with(|s| s.get());
    let text = wide(&step_text(i, spec));
    unsafe {
        SendMessageW(list, LB_DELETESTRING, WPARAM(i), LPARAM(0));
        SendMessageW(list, LB_INSERTSTRING, WPARAM(i), LPARAM(text.as_ptr() as isize));
        SendMessageW(list, LB_SETCURSEL, WPARAM(i), LPARAM(0));
    }
}

fn post_rebuild(hwnd: HWND) {
    unsafe {
        let _ = PostMessageW(hwnd, WM_REBUILD, WPARAM(0), LPARAM(0));
    }
}

fn message(owner: HWND, text: &str, style: MESSAGEBOX_STYLE) -> MESSAGEBOX_RESULT {
    let text = wide(text);
    unsafe { MessageBoxW(owner, PCWSTR(text.as_ptr()), w!("EdgeFlow"), style) }
}

fn export_settings(hwnd: HWND) {
    let Some(path) = ask_for_file(hwnd, "Export the settings", SETTINGS_FILES, Some("EdgeFlow-settings.json")) else {
        return;
    };
    let Some(st) = app::read_settings(|s| s.clone()) else { return };
    if let Err(e) = settings::write_to(&st, path.as_ref()) {
        message(
            hwnd,
            &format!("The settings could not be exported: {e}"),
            MB_OK | MB_ICONERROR,
        );
    }
}

fn import_settings(hwnd: HWND) {
    let Some(path) = ask_for_file(hwnd, "Import settings", SETTINGS_FILES, None) else {
        return;
    };
    let Some(current) = app::read_settings(|s| s.clone()) else {
        return;
    };
    let read = settings::read_limited(std::path::Path::new(&path)).map_err(|e| format!("The file can't be read: {e}"));
    let new = match read.and_then(|text| settings::import(&text, &current)) {
        Ok(new) => new,
        Err(e) => {
            message(hwnd, &e, MB_OK | MB_ICONERROR);
            return;
        }
    };
    let copy = settings::before_import_path();
    let shortcuts = match crate::security::review(&new) {
        Ok(keys) => keys,
        Err(reason) => {
            message(hwnd, reason, MB_OK | MB_ICONWARNING);
            return;
        }
    };
    let question = format!("Replace your settings with this profile? Only accept profiles you trust. Gestures can send shortcuts, close windows and lock your PC.\n\nCustom shortcuts\n{}\n\nBackup location\n{}", if shortcuts.is_empty() { "None".to_string() } else { shortcuts.join(", ") }, copy.display());
    if message(hwnd, &question, MB_YESNO | MB_ICONWARNING | MB_DEFBUTTON2) != IDYES {
        return;
    }
    if let Err(e) = settings::write_to(&current, &copy) {
        message(
            hwnd,
            &format!("Nothing was imported, because your settings could not be copied first: {e}"),
            MB_OK | MB_ICONERROR,
        );
        return;
    }
    app::edit_settings(|s| *s = new);
    PROFILE.with(|p| *p.borrow_mut() = None);
    STEPS.with(|s| s.set(None));
    app::settings_changed();
    reload();
}

const SETTINGS_FILES: &str = "EdgeFlow settings\0*.json\0All files\0*.*\0\0";

fn browse_for_app(owner: HWND) -> Option<String> {
    ask_for_file(owner, "Choose an app", "Programs\0*.exe\0\0", None)
}

/// Asks for an existing file, or for a new one when `save_as` suggests a name.
fn ask_for_file(owner: HWND, title: &str, filter: &str, save_as: Option<&str>) -> Option<String> {
    let mut file = [0u16; 1024];
    for (to, from) in file.iter_mut().zip(save_as.unwrap_or("").encode_utf16()) {
        *to = from;
    }
    let filter: Vec<u16> = filter.encode_utf16().collect();
    let title = wide(title);
    let mut ofn = OPENFILENAMEW {
        lStructSize: std::mem::size_of::<OPENFILENAMEW>() as u32,
        hwndOwner: owner,
        lpstrFilter: PCWSTR(filter.as_ptr()),
        lpstrFile: PWSTR(file.as_mut_ptr()),
        nMaxFile: file.len() as u32,
        lpstrTitle: PCWSTR(title.as_ptr()),
        lpstrDefExt: if save_as.is_some() { w!("json") } else { PCWSTR::null() },
        Flags: OFN_NOCHANGEDIR
            | OFN_PATHMUSTEXIST
            | if save_as.is_some() {
                OFN_OVERWRITEPROMPT
            } else {
                OFN_FILEMUSTEXIST
            },
        ..Default::default()
    };
    if unsafe {
        if save_as.is_some() {
            GetSaveFileNameW(&mut ofn)
        } else {
            GetOpenFileNameW(&mut ofn)
        }
    }
    .as_bool()
    {
        let len = file.iter().position(|&c| c == 0).unwrap_or(file.len());
        Some(String::from_utf16_lossy(&file[..len]))
    } else {
        None
    }
}

// ---------------------------------------------------------------- shortcut recording

fn begin_recording(button_id: u16) {
    let Some((hwnd, box_hwnd)) = ui(|u| (u.hwnd, u.record_pairs.iter().find(|p| p.0 == button_id).map(|p| p.1))) else {
        return;
    };
    let Some(box_hwnd) = box_hwnd else { return };
    let button = unsafe { GetDlgItem(hwnd, button_id as i32) }.unwrap_or_default();
    RECORDING.with(|r| r.set(box_hwnd.0 as isize));
    RECORD_BUTTON.with(|r| r.set(button.0 as isize));
    set_button_text(button, "Press keys\u{2026}");
    unsafe {
        let _ = SetFocus(box_hwnd);
    }
}

fn set_button_text(button: HWND, text: &str) {
    if button != HWND::default() {
        unsafe {
            let t = wide(text);
            let _ = SetWindowTextW(button, PCWSTR(t.as_ptr()));
        }
    }
}

fn end_recording() {
    if RECORDING.with(|r| r.replace(0)) != 0 {
        let button = HWND(RECORD_BUTTON.with(|r| r.replace(0)) as *mut c_void);
        set_button_text(button, "Record");
    }
}

/// Subclass of the shortcut edit boxes: while recording, the next key combination becomes the text.
unsafe extern "system" fn shortcut_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _id: usize,
    _data: usize,
) -> LRESULT {
    let recording = RECORDING.with(|r| r.get()) == hwnd.0 as isize;
    if recording {
        match msg {
            WM_GETDLGCODE => return LRESULT(DLGC_WANTALLKEYS),
            WM_KEYDOWN | WM_SYSKEYDOWN => {
                let vk = wparam.0 as u32;
                let modifier = [
                    VK_CONTROL.0,
                    VK_SHIFT.0,
                    VK_MENU.0,
                    VK_LWIN.0,
                    VK_RWIN.0,
                    0xA0,
                    0xA1,
                    0xA2,
                    0xA3,
                    0xA4,
                    0xA5,
                ]
                .contains(&(vk as u16));
                if !modifier {
                    if let Some(name) = keys::key_name(vk) {
                        let down = |k: u16| (GetKeyState(k as i32) as u16 & 0x8000) != 0;
                        let mut parts: Vec<String> = Vec::new();
                        if down(VK_CONTROL.0) {
                            parts.push("Ctrl".into());
                        }
                        if down(VK_MENU.0) {
                            parts.push("Alt".into());
                        }
                        if down(VK_SHIFT.0) {
                            parts.push("Shift".into());
                        }
                        if down(VK_LWIN.0) || down(VK_RWIN.0) {
                            parts.push("Win".into());
                        }
                        parts.push(name);
                        end_recording();
                        let t = wide(&parts.join("+"));
                        let _ = SetWindowTextW(hwnd, PCWSTR(t.as_ptr())); // EN_CHANGE saves it
                    }
                }
                return LRESULT(0);
            }
            WM_CHAR | WM_SYSCHAR | WM_KEYUP | WM_SYSKEYUP | WM_DEADCHAR | WM_SYSDEADCHAR => return LRESULT(0),
            _ => {}
        }
    }
    if msg == WM_KILLFOCUS && recording {
        end_recording();
    }
    if msg == WM_NCDESTROY {
        let _ = RemoveWindowSubclass(hwnd, Some(shortcut_proc), SHORTCUT_SUBCLASS_ID);
    }
    DefSubclassProc(hwnd, msg, wparam, lparam)
}

// ---------------------------------------------------------------- window procedure

fn trackbar_pos(h: HWND) -> i32 {
    unsafe { SendMessageW(h, TBM_GETPOS, WPARAM(0), LPARAM(0)) }.0 as i32
}

unsafe extern "system" fn wnd_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_SIZE => {
            if wparam.0 != SIZE_MINIMIZED as usize && !LAYING_OUT.with(Cell::get) && ui(|u| u.fixed.len() >= 13).unwrap_or(false)
            {
                let old = CURRENT.with(Cell::get);
                layout(hwnd);
                let new = CURRENT.with(Cell::get);
                if new.is_some_and(|d| {
                    d.show_editor()
                        && old.is_none_or(|o| {
                            !o.show_editor()
                                || o.width - o.editor_left != d.width - d.editor_left
                                || o.bottom - o.top != d.bottom - d.top
                        })
                }) {
                    SetTimer(hwnd, RESIZE_TIMER, 110, None);
                }
            }
            return LRESULT(0);
        }
        WM_TIMER if wparam.0 == RESIZE_TIMER => {
            finish_resize(hwnd);
            return LRESULT(0);
        }
        WM_VSCROLL if lparam.0 == 0 => {
            let mut info = SCROLLINFO {
                cbSize: std::mem::size_of::<SCROLLINFO>() as u32,
                fMask: SIF_ALL,
                ..Default::default()
            };
            let _ = GetScrollInfo(hwnd, SB_VERT, &mut info);
            let next = match wparam.0 & 65535 {
                0 => info.nPos - 36,
                1 => info.nPos + 36,
                2 => info.nPos - info.nPage as i32,
                3 => info.nPos + info.nPage as i32,
                4 | 5 => info.nTrackPos,
                6 => 0,
                7 => info.nMax,
                _ => info.nPos,
            };
            scroll_to(hwnd, next);
            return LRESULT(0);
        }
        WM_MOUSEWHEEL => {
            let delta = (wparam.0 >> 16) as i16 as i32;
            scroll_to(hwnd, SCROLL_Y.with(Cell::get) - delta * GetDpiForWindow(hwnd) as i32 / 120);
            return LRESULT(0);
        }

        WM_GETMINMAXINFO => {
            let dpi = GetDpiForWindow(hwnd).max(96);
            let info = &mut *(lparam.0 as *mut MINMAXINFO);
            info.ptMinTrackSize.x = (636.0 * dpi as f32 / 96.0) as i32;
            info.ptMinTrackSize.y = (470.0 * dpi as f32 / 96.0) as i32;
            return LRESULT(0);
        }
        WM_DPICHANGED_ => {
            if !ui(|u| u.fixed.len() >= 13).unwrap_or(false) {
                return LRESULT(0);
            }
            let _ = KillTimer(hwnd, RESIZE_TIMER);
            LAYING_OUT.with(|v| v.set(true));
            let new_dpi = (wparam.0 & 0xFFFF) as u32;
            let suggested = &*(lparam.0 as *const RECT);
            let _ = SetWindowPos(
                hwnd,
                None,
                suggested.left,
                suggested.top,
                suggested.right - suggested.left,
                suggested.bottom - suggested.top,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
            LAYING_OUT.with(|v| v.set(false));
            rebuild_for_dpi(hwnd, new_dpi.max(96));
            return LRESULT(0);
        }
        WM_ERASEBKGND => {
            let dc = HDC(wparam.0 as *mut c_void);
            let save = SaveDC(dc);
            let _ = SetViewportOrgEx(dc, 0, -SCROLL_Y.with(Cell::get), None);
            let painted = paint_workspace(hwnd, dc);
            let _ = RestoreDC(dc, save);
            if painted {
                return LRESULT(1);
            }
        }
        WM_DRAWITEM => {
            let dis = &*(lparam.0 as *const DRAWITEMSTRUCT);
            if dis.CtlID == ID_ENABLED as u32 {
                draw_switch(dis);
                return LRESULT(1);
            } else if matches!(
                dis.CtlID as u16,
                ID_PREFS
                    | ID_GUIDE
                    | ID_ADD_APP
                    | ID_REMOVE_APP
                    | ID_EXPORT
                    | ID_IMPORT
                    | ID_HELP
                    | ID_CUSTOM
                    | ID_SENS
                    | ID_OS
                    | ID_VIEW
                    | ID_ZONE
            ) {
                toolbar_button(dis);
                return LRESULT(1);
            }
        }
        WM_PAD_CLICKED => {
            set_editor_page(hwnd, true);
            if PREFS.with(|p| p.replace(false)) {
                update_preferences();
            }
            STEPS.with(|s| s.set(None));
            build_detail(pad_view::selected());
            return LRESULT(0);
        }
        m if m == WM_APP + 86 => {
            sync_level(hwnd);
            return LRESULT(0);
        }
        WM_TIMER if wparam.0 == 711 => {
            let _ = KillTimer(hwnd, 711);
            sync_level(hwnd);
            let _ = InvalidateRect(hwnd, None, true);
            return LRESULT(0);
        }
        WM_REBUILD => {
            // the same controls again, more or less: the keyboard stays where it was
            let focused = GetFocus();
            let id = if ui(|u| u.detail.contains(&focused)).unwrap_or(false) {
                GetDlgCtrlID(focused)
            } else {
                0
            };
            build_detail(pad_view::selected());
            if id != 0 {
                let usable = |id: i32| GetDlgItem(hwnd, id).ok().filter(|&h| IsWindowEnabled(h).as_bool());
                if let Some(h) = usable(id).or_else(|| usable(ID_STEPS as i32)) {
                    let _ = SetFocus(h);
                }
            }
            return LRESULT(0);
        }
        WM_COMMAND => {
            on_command(hwnd, wparam, lparam);
            return LRESULT(0);
        }
        WM_HSCROLL => {
            let slider = HWND(lparam.0 as *mut c_void);
            if GetDlgCtrlID(slider) == ID_LIGHT as i32 {
                let old = app::display_level(0);
                if old >= 0 {
                    app::display_level(trackbar_pos(slider) as i32 - old);
                    sync_level(hwnd);
                }
                return LRESULT(0);
            }
            let _ = InvalidateRect(hwnd, None, true);
            let from = HWND(lparam.0 as *mut c_void);
            let (edge, corner) = ui(|u| (u.edge_trk, u.corner_trk)).unwrap_or_default();
            if from == edge {
                let v = trackbar_pos(edge) as f64 / 100.0;
                app::edit_settings(|s| s.edge_depth = v);
                changed();
            } else if from == corner {
                let v = trackbar_pos(corner) as f64 / 100.0;
                app::edit_settings(|s| s.corner_size = v);
                changed();
                build_detail(pad_view::selected());
            }
            return LRESULT(0);
        }
        WM_CTLCOLORSTATIC | WM_CTLCOLORBTN | WM_CTLCOLORLISTBOX => {
            let target = HWND(lparam.0 as *mut c_void);
            let (gray, outer) = ui(|u| {
                (
                    u.gray.contains(&(target.0 as isize)),
                    u.tip == target || u.fixed.get(3) == Some(&target),
                )
            })
            .unwrap_or_default();
            let dc = HDC(wparam.0 as *mut c_void);
            SetTextColor(dc, if gray || outer { faint() } else { ink() });
            SetBkMode(dc, TRANSPARENT);
            SetBkColor(dc, if outer { canvas() } else { card() });
            SetDCBrushColor(dc, if outer { canvas() } else { card() });
            return LRESULT(GetStockObject(DC_BRUSH).0 as isize);
        }
        WM_CTLCOLOREDIT => {
            let target = HWND(lparam.0 as *mut c_void);
            if let Some((true, brush)) = ui(|u| (u.bad_boxes.contains(&(target.0 as isize)), u.bad_brush)) {
                let hdc = HDC(wparam.0 as *mut c_void);
                SetBkColor(hdc, COLORREF(255 | 228 << 8 | 228 << 16));
                return LRESULT(brush.0 as isize);
            }
            let dc = HDC(wparam.0 as *mut c_void);
            SetBkColor(dc, control_bg());
            SetTextColor(dc, ink());
            SetDCBrushColor(dc, control_bg());
            return LRESULT(GetStockObject(DC_BRUSH).0 as isize);
        }
        WM_CLOSE => {
            let _ = DestroyWindow(hwnd);
            return LRESULT(0);
        }
        WM_DESTROY => {
            CURRENT.with(|v| v.set(None));
            SCROLL_Y.with(|v| v.set(0));
            EDITOR_PAGE.with(|v| v.set(false));
            PREFS.with(|p| p.set(false));
            end_recording();
            if let Some(Some(u)) = UI.with(|c| c.try_borrow_mut().ok().map(|mut g| g.take())) {
                let _ = DeleteObject(u.font);
                let _ = DeleteObject(u.bold);
                let _ = DeleteObject(u.big);
                let _ = DeleteObject(u.bad_brush);
                let _ = DestroyIcon(u.icon_big);
                let _ = DestroyIcon(u.icon_small);
            }
            return LRESULT(0);
        }
        _ => {}
    }
    DefWindowProcW(hwnd, msg, wparam, lparam)
}

/// The window moved to a monitor with a different DPI: new fonts, then every control is rebuilt.
fn rebuild_for_dpi(hwnd: HWND, dpi: u32) {
    let (font, bold, big) = make_fonts(dpi);
    let old = ui(|u| {
        let old = (u.font, u.bold, u.big);
        u.font = font;
        u.bold = bold;
        u.big = big;
        u.dpi = dpi;
        old
    });
    destroy_detail();
    let fixed: Vec<HWND> = ui(|u| {
        let mut all = std::mem::take(&mut u.fixed);
        all.extend([
            u.enabled,
            u.activation,
            u.speed,
            u.startup,
            u.fullscreen,
            u.pad,
            u.edge_trk,
            u.corner_trk,
            u.tip,
        ]);
        all.extend([u.profile, u.add_app, u.remove_app, u.export, u.import]);
        all
    })
    .unwrap_or_default();
    unsafe {
        for h in fixed {
            let _ = DestroyWindow(h);
        }
    }
    create_controls(hwnd);
    layout(hwnd);
    build_detail(pad_view::selected());
    if let Some((a, b, c)) = old {
        unsafe {
            let _ = DeleteObject(a);
            let _ = DeleteObject(b);
            let _ = DeleteObject(c);
        }
    }
}
