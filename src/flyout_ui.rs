//! Native Win32 double-buffered Cosmic Glass HUD renderer for the tray flyout panel.

#![cfg(windows)]

use std::ffi::c_void;
use std::ptr::null;

use crate::flyout::{
    about_button_rects, brightness_to_x, cards_start_y, compute_flyout_height, footer_button_rects,
    lang_pill_rect, night_row_rects, settings_row_rects, sync_row_rect, FooterAction,
    CARD_GAP, CARD_HEIGHT, FLYOUT_WIDTH, HEADER_HEIGHT, PAD_X, SLIDER_LEFT, SLIDER_RIGHT,
};
use crate::i18n::{
    about_features, about_heading, autostart_label, btn_about, btn_back,
    btn_exit, btn_github, btn_night, btn_refresh, btn_reset, night_level_label,
    sync_label, update_available_label, update_check_label, update_checking_label,
    update_downloading_label, update_error_label, update_uptodate_label, Lang,
};
use crate::updater::{current_version, UpdateState};
use crate::win32_monitors::{Hwnd, Rect};

type Hdc = *mut c_void;
type Hbrush = *mut c_void;
type Hfont = *mut c_void;
type Hbitmap = *mut c_void;

// Win32 COLORREF is 0x00_BB_GG_RR — Unified Frosted Desktop Glass palette
// Aligned with PinShot, PulseHUD & cosmic-glass-hud/preview/frosted-glass-reference.jpg
const COL_BG: u32 = 0x00_1A_11_0C; // #0C111A smoked translucent obsidian base
const COL_HEADER_LINE: u32 = 0x00_36_29_20; // #202936 subtle hairline divider
const COL_CARD_BG: u32 = 0x00_26_1A_13; // #131A26 frosted card surface
const COL_CARD_BORDER: u32 = 0x00_43_31_26; // #263143 neutral hairline rim
const COL_CARD_ACTIVE_BORDER: u32 = 0x00_72_5A_49; // #495A72 calm elevated active rim
const COL_BTN_BG: u32 = 0x00_30_21_18; // #182130 neutral frosted button
const COL_BTN_BORDER: u32 = 0x00_4C_39_2C; // #2C394C subtle button hairline
const COL_BTN_EXIT_BG: u32 = 0x00_25_1B_1D; // #1D1B25 calm smoked exit tint
const COL_BTN_EXIT_BORDER: u32 = 0x00_3D_2F_3E; // #3E2F3D restrained rose hairline
const COL_BTN_EXIT_TEXT: u32 = 0x00_B8_A9_E2; // #E2A9B8 soft rose-slate exit text
const COL_TRACK_BG: u32 = 0x00_42_2F_24; // #242F42 calm slider track
const COL_ACCENT: u32 = 0x00_D4_EA_5E; // #5EEAD4 soft mint-teal unified telemetry accent
const COL_EMERALD: u32 = 0x00_5E_C5_22; // #22C55E emerald dot & active toggle switch
const COL_SWITCH_OFF: u32 = 0x00_4C_3B_2F; // #2F3B4C off toggle switch track
const COL_PILL_LIGHT: u32 = 0x00_F9_F5_F1; // #F1F5F9 crisp light pill / primary CTA
const COL_ERROR: u32 = 0x00_71_71_F8; // #F87171 soft error indicator
const COL_TITLE: u32 = 0x00_FF_FF_FF; // #FFFFFF headings & active %
const COL_TEXT: u32 = 0x00_FB_F7_F4; // #F4F7FB primary labels
const COL_SECONDARY: u32 = 0x00_EC_DF_D6; // #D6DFEC body copy & secondary values
const COL_MUTED: u32 = 0x00_BD_A6_96; // #96A6BD metadata & captions (high-contrast floor)
const COL_DARK_TEXT: u32 = 0x00_1A_10_0B; // #0B101A dark ink on light pill/CTA

const DT_LEFT: u32 = 0x0000_0000;
const DT_CENTER: u32 = 0x0000_0001;
const DT_RIGHT: u32 = 0x0000_0002;
const DT_VCENTER: u32 = 0x0000_0004;
const DT_WORDBREAK: u32 = 0x0000_0010;
const DT_SINGLELINE: u32 = 0x0000_0020;
const DT_NOPREFIX: u32 = 0x0000_0800;
const DT_END_ELLIPSIS: u32 = 0x0000_8000;
const TRANSPARENT_BK: i32 = 1;
const SRCCOPY: u32 = 0x00CC_0020;

#[link(name = "user32")]
extern "system" {
    fn FillRect(hdc: Hdc, lprc: *const Rect, hbr: Hbrush) -> i32;
    fn DrawTextW(hdc: Hdc, lpch_text: *const u16, cch_text: i32, lprc: *mut Rect, format: u32)
        -> i32;
}

#[link(name = "gdi32")]
extern "system" {
    fn CreateSolidBrush(color: u32) -> Hbrush;
    fn CreatePen(style: i32, width: i32, color: u32) -> *mut c_void;
    fn RoundRect(hdc: Hdc, left: i32, top: i32, right: i32, bottom: i32, w: i32, h: i32) -> i32;
    fn Ellipse(hdc: Hdc, left: i32, top: i32, right: i32, bottom: i32) -> i32;
    fn DeleteObject(ho: *mut c_void) -> i32;
    fn SetTextColor(hdc: Hdc, color: u32) -> u32;
    fn SetBkMode(hdc: Hdc, mode: i32) -> i32;
    fn SelectObject(hdc: Hdc, h: *mut c_void) -> *mut c_void;
    fn CreateFontW(
        h: i32,
        w: i32,
        esc: i32,
        ori: i32,
        weight: i32,
        italic: u32,
        underline: u32,
        strike: u32,
        charset: u32,
        out_prec: u32,
        clip_prec: u32,
        quality: u32,
        pitch: u32,
        face: *const u16,
    ) -> Hfont;
    fn CreateCompatibleDC(hdc: Hdc) -> Hdc;
    fn DeleteDC(hdc: Hdc) -> i32;
    fn CreateCompatibleBitmap(hdc: Hdc, cx: i32, cy: i32) -> Hbitmap;
    fn BitBlt(
        hdc: Hdc,
        x: i32,
        y: i32,
        cx: i32,
        cy: i32,
        hdc_src: Hdc,
        x1: i32,
        y1: i32,
        rop: u32,
    ) -> i32;
}

#[link(name = "shell32")]
extern "system" {
    fn ShellExecuteW(
        hwnd: Hwnd,
        lp_operation: *const u16,
        lp_file: *const u16,
        lp_parameters: *const u16,
        lp_directory: *const u16,
        n_show_cmd: i32,
    ) -> isize;
}

fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

pub fn open_external_url(url: &str) {
    unsafe {
        let open = to_wide("open");
        let target = to_wide(url);
        ShellExecuteW(std::ptr::null_mut(), open.as_ptr(), target.as_ptr(), null(), null(), 5);
    }
}

pub struct SliderCardItem {
    pub label: String,
    pub brightness: u8,
    #[allow(dead_code)]
    pub accent_amber: bool,
    pub is_active: bool,
}

pub struct FlyoutViewModel<'a> {
    pub lang: Lang,
    pub sync_all: bool,
    pub night_brightness: u8,
    pub autostart: bool,
    pub about_open: bool,
    pub monitor_count: usize,
    pub cards: Vec<SliderCardItem>,
    pub update_state: &'a UpdateState,
}

unsafe fn draw_round_box(
    hdc: Hdc,
    r: (i32, i32, i32, i32),
    radius: i32,
    fill: u32,
    border: u32,
) {
    let brush = CreateSolidBrush(fill);
    let pen = CreatePen(0, 1, border);
    let old_b = SelectObject(hdc, brush);
    let old_p = SelectObject(hdc, pen);
    RoundRect(hdc, r.0, r.1, r.2, r.3, radius, radius);
    SelectObject(hdc, old_b);
    SelectObject(hdc, old_p);
    DeleteObject(brush);
    DeleteObject(pen);
}

unsafe fn draw_text(hdc: Hdc, text: &str, r: (i32, i32, i32, i32), color: u32, flags: u32) {
    SetTextColor(hdc, color);
    let mut rect = Rect {
        left: r.0,
        top: r.1,
        right: r.2,
        bottom: r.3,
    };
    let w = to_wide(text);
    DrawTextW(hdc, w.as_ptr(), -1, &mut rect, flags | DT_NOPREFIX);
}

unsafe fn draw_dot(hdc: Hdc, cx: i32, cy: i32, radius: i32, color: u32) {
    let brush = CreateSolidBrush(color);
    let pen = CreatePen(0, 1, color);
    let old_b = SelectObject(hdc, brush);
    let old_p = SelectObject(hdc, pen);
    Ellipse(hdc, cx - radius, cy - radius, cx + radius, cy + radius);
    SelectObject(hdc, old_b);
    SelectObject(hdc, old_p);
    DeleteObject(brush);
    DeleteObject(pen);
}

unsafe fn draw_toggle_switch(hdc: Hdc, r: (i32, i32, i32, i32), checked: bool, label: &str) {
    let sw_w = 32;
    let sw_h = 18;
    let cy = (r.1 + r.3) / 2;
    let sx = r.0 + 2;
    let sy = cy - sw_h / 2;
    let track_r = (sx, sy, sx + sw_w, sy + sw_h);
    let (track_fill, track_border) = if checked {
        (COL_EMERALD, COL_EMERALD)
    } else {
        (COL_SWITCH_OFF, COL_CARD_BORDER)
    };
    draw_round_box(hdc, track_r, sw_h, track_fill, track_border);

    let knob = 14;
    let ky = sy + (sw_h - knob) / 2;
    let kx = if checked { sx + sw_w - knob - 2 } else { sx + 2 };
    let knob_brush = CreateSolidBrush(COL_TITLE);
    let knob_pen = CreatePen(0, 1, COL_TITLE);
    let old_b = SelectObject(hdc, knob_brush);
    let old_p = SelectObject(hdc, knob_pen);
    Ellipse(hdc, kx, ky, kx + knob, ky + knob);
    SelectObject(hdc, old_b);
    SelectObject(hdc, old_p);
    DeleteObject(knob_brush);
    DeleteObject(knob_pen);

    draw_text(
        hdc,
        label,
        (sx + sw_w + 10, r.1, r.2, r.3),
        COL_TEXT,
        DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
    );
}

unsafe fn draw_segmented_lang(hdc: Hdc, r: (i32, i32, i32, i32), lang: Lang) {
    draw_round_box(hdc, r, 16, COL_BTN_BG, COL_BTN_BORDER);
    let mid = (r.0 + r.2) / 2;
    let left_half = (r.0 + 2, r.1 + 2, mid, r.3 - 2);
    let right_half = (mid, r.1 + 2, r.2 - 2, r.3 - 2);
    match lang {
        Lang::Ru => {
            draw_round_box(hdc, left_half, 14, COL_PILL_LIGHT, COL_PILL_LIGHT);
            draw_text(hdc, "RU", left_half, COL_DARK_TEXT, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
            draw_text(hdc, "EN", right_half, COL_MUTED, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
        }
        Lang::En => {
            draw_round_box(hdc, right_half, 14, COL_PILL_LIGHT, COL_PILL_LIGHT);
            draw_text(hdc, "RU", left_half, COL_MUTED, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
            draw_text(hdc, "EN", right_half, COL_DARK_TEXT, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
        }
    }
}

pub unsafe fn paint_flyout(hdc_win: Hdc, vm: &FlyoutViewModel<'_>) {
    let width = FLYOUT_WIDTH;
    let height = compute_flyout_height(vm.monitor_count, vm.sync_all, vm.about_open);

    let mem_dc = CreateCompatibleDC(hdc_win);
    let mem_bmp = CreateCompatibleBitmap(hdc_win, width, height);
    let old_bmp = SelectObject(mem_dc, mem_bmp);

    let bg_brush = CreateSolidBrush(COL_BG);
    let full = Rect {
        left: 0,
        top: 0,
        right: width,
        bottom: height,
    };
    FillRect(mem_dc, &full, bg_brush);
    DeleteObject(bg_brush);

    SetBkMode(mem_dc, TRANSPARENT_BK);
    let face = to_wide("Segoe UI");
    let font_title = CreateFontW(16, 0, 0, 0, 700, 0, 0, 0, 1, 0, 0, 5, 0, face.as_ptr());
    let font_ui = CreateFontW(14, 0, 0, 0, 500, 0, 0, 0, 1, 0, 0, 5, 0, face.as_ptr());
    let font_bold = CreateFontW(14, 0, 0, 0, 700, 0, 0, 0, 1, 0, 0, 5, 0, face.as_ptr());
    let font_small = CreateFontW(13, 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 5, 0, face.as_ptr());

    // Header
    let old_font = SelectObject(mem_dc, font_title);
    let header_title = if vm.about_open {
        about_heading(vm.lang)
    } else {
        "Tray Dimmer"
    };
    let lang_r = lang_pill_rect();
    if vm.about_open {
        draw_text(
            mem_dc,
            header_title,
            (PAD_X, 8, lang_r.0 - 8, HEADER_HEIGHT - 6),
            COL_TITLE,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE,
        );
    } else {
        draw_text(
            mem_dc,
            header_title,
            (PAD_X, 8, PAD_X + 102, HEADER_HEIGHT - 6),
            COL_TITLE,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE,
        );
        SelectObject(mem_dc, font_small);
        let ver_badge = format!("v{}", current_version());
        draw_text(
            mem_dc,
            &ver_badge,
            (PAD_X + 102, 10, lang_r.0 - 8, HEADER_HEIGHT - 6),
            COL_MUTED,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE,
        );
    }

    // Segmented RU | EN pill
    SelectObject(mem_dc, font_bold);
    draw_segmented_lang(mem_dc, lang_r, vm.lang);

    // Header separator line
    let div_brush = CreateSolidBrush(COL_HEADER_LINE);
    let div_rect = Rect {
        left: PAD_X,
        top: HEADER_HEIGHT - 1,
        right: width - PAD_X,
        bottom: HEADER_HEIGHT,
    };
    FillRect(mem_dc, &div_rect, div_brush);
    DeleteObject(div_brush);

    if vm.about_open {
        paint_about_body(mem_dc, vm, font_bold, font_ui, font_small);
    } else {
        paint_controls_body(mem_dc, vm, font_bold, font_ui, font_small);
    }

    SelectObject(mem_dc, old_font);
    DeleteObject(font_title);
    DeleteObject(font_ui);
    DeleteObject(font_bold);
    DeleteObject(font_small);

    BitBlt(hdc_win, 0, 0, width, height, mem_dc, 0, 0, SRCCOPY);
    SelectObject(mem_dc, old_bmp);
    DeleteObject(mem_bmp);
    DeleteDC(mem_dc);
}

unsafe fn paint_controls_body(
    hdc: Hdc,
    vm: &FlyoutViewModel<'_>,
    font_bold: Hfont,
    font_ui: Hfont,
    font_small: Hfont,
) {
    // 1. Sync pill switch row
    SelectObject(hdc, font_ui);
    draw_toggle_switch(hdc, sync_row_rect(), vm.sync_all, sync_label(vm.lang));

    // 2. Monitor slider cards (unified Frosted Desktop Glass style)
    let start_y = cards_start_y();
    for (idx, card) in vm.cards.iter().enumerate() {
        let top = start_y + (idx as i32) * (CARD_HEIGHT + CARD_GAP);
        let card_r = (PAD_X, top, FLYOUT_WIDTH - PAD_X, top + CARD_HEIGHT);
        let border = if card.is_active {
            COL_CARD_ACTIVE_BORDER
        } else {
            COL_CARD_BORDER
        };
        draw_round_box(hdc, card_r, 12, COL_CARD_BG, border);

        let label_left = if card.is_active {
            draw_dot(hdc, PAD_X + 16, top + 18, 3, COL_EMERALD);
            PAD_X + 26
        } else {
            PAD_X + 12
        };

        SelectObject(hdc, font_ui);
        draw_text(
            hdc,
            &card.label,
            (label_left, top + 8, FLYOUT_WIDTH - PAD_X - 58, top + 28),
            COL_TEXT,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
        );

        SelectObject(hdc, font_bold);
        let pct_str = format!("{}%", card.brightness);
        draw_text(
            hdc,
            &pct_str,
            (FLYOUT_WIDTH - PAD_X - 56, top + 8, FLYOUT_WIDTH - PAD_X - 12, top + 28),
            if card.is_active { COL_TITLE } else { COL_SECONDARY },
            DT_RIGHT | DT_VCENTER | DT_SINGLELINE,
        );

        // Slider track
        let track_y = top + 46;
        draw_round_box(
            hdc,
            (SLIDER_LEFT, track_y - 3, SLIDER_RIGHT, track_y + 3),
            6,
            COL_TRACK_BG,
            COL_TRACK_BG,
        );

        // Filled active track
        let thumb_x = brightness_to_x(card.brightness);
        if thumb_x > SLIDER_LEFT {
            draw_round_box(
                hdc,
                (SLIDER_LEFT, track_y - 3, thumb_x, track_y + 3),
                6,
                COL_ACCENT,
                COL_ACCENT,
            );
        }

        // Thumb circle
        let thumb_brush = CreateSolidBrush(COL_TITLE);
        let thumb_pen = CreatePen(0, 1, COL_ACCENT);
        let old_b = SelectObject(hdc, thumb_brush);
        let old_p = SelectObject(hdc, thumb_pen);
        Ellipse(hdc, thumb_x - 7, track_y - 7, thumb_x + 7, track_y + 7);
        SelectObject(hdc, old_b);
        SelectObject(hdc, old_p);
        DeleteObject(thumb_brush);
        DeleteObject(thumb_pen);
    }

    // 3. Night-mode level stepper row (− 40% +)
    let (night_row, night_minus, night_val, night_plus) =
        night_row_rects(vm.monitor_count, vm.sync_all);
    SelectObject(hdc, font_small);
    draw_text(
        hdc,
        night_level_label(vm.lang),
        (night_row.0 + 2, night_row.1, night_minus.0 - 8, night_row.3),
        COL_MUTED,
        DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
    );
    let stepper_box = (night_minus.0, night_minus.1, night_plus.2, night_plus.3);
    draw_round_box(hdc, stepper_box, 10, COL_CARD_BG, COL_CARD_BORDER);
    draw_round_box(hdc, night_minus, 8, COL_BTN_BG, COL_BTN_BORDER);
    draw_round_box(hdc, night_plus, 8, COL_BTN_BG, COL_BTN_BORDER);
    SelectObject(hdc, font_bold);
    draw_text(
        hdc,
        "−",
        night_minus,
        COL_TEXT,
        DT_CENTER | DT_VCENTER | DT_SINGLELINE,
    );
    let night_pct = format!("{}%", vm.night_brightness);
    draw_text(
        hdc,
        &night_pct,
        night_val,
        COL_TITLE,
        DT_CENTER | DT_VCENTER | DT_SINGLELINE,
    );
    draw_text(
        hdc,
        "+",
        night_plus,
        COL_TEXT,
        DT_CENTER | DT_VCENTER | DT_SINGLELINE,
    );

    // 4. Settings row: Autostart toggle switch + Update pill
    let (auto_r, upd_r) = settings_row_rects(vm.monitor_count, vm.sync_all);
    SelectObject(hdc, font_small);
    draw_toggle_switch(hdc, auto_r, vm.autostart, autostart_label(vm.lang));

    let (upd_text, upd_fill, upd_border, upd_col) = match vm.update_state {
        UpdateState::Idle => (update_check_label(vm.lang).to_string(), COL_BTN_BG, COL_BTN_BORDER, COL_SECONDARY),
        UpdateState::Checking => {
            (update_checking_label(vm.lang).to_string(), COL_BTN_BG, COL_ACCENT, COL_ACCENT)
        }
        UpdateState::UpToDate => {
            (update_uptodate_label(vm.lang).to_string(), COL_BTN_BG, COL_EMERALD, COL_EMERALD)
        }
        UpdateState::Available { version, .. } => (
            update_available_label(vm.lang, version),
            COL_PILL_LIGHT,
            COL_PILL_LIGHT,
            COL_DARK_TEXT,
        ),
        UpdateState::Downloading => {
            (update_downloading_label(vm.lang).to_string(), COL_BTN_BG, COL_ACCENT, COL_ACCENT)
        }
        UpdateState::Error => (
            update_error_label(vm.lang).to_string(),
            COL_BTN_EXIT_BG,
            COL_BTN_EXIT_BORDER,
            COL_ERROR,
        ),
    };
    draw_round_box(hdc, upd_r, 10, upd_fill, upd_border);
    draw_text(
        hdc,
        &upd_text,
        upd_r,
        upd_col,
        DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
    );

    // 5. Footer buttons (neutral smoked glass rim hierarchy, zero neon clutter)
    SelectObject(hdc, font_ui);
    let night_btn_text = btn_night(vm.lang, vm.night_brightness);
    for (action, r) in footer_button_rects(vm.monitor_count, vm.sync_all) {
        let (label, fill, border, text_col) = match action {
            FooterAction::NightMode => (night_btn_text.as_str(), COL_BTN_BG, COL_BTN_BORDER, COL_TEXT),
            FooterAction::ResetAll => (btn_reset(vm.lang), COL_BTN_BG, COL_BTN_BORDER, COL_TEXT),
            FooterAction::RefreshMonitors => {
                (btn_refresh(vm.lang), COL_BTN_BG, COL_CARD_BORDER, COL_SECONDARY)
            }
            FooterAction::About => (btn_about(vm.lang), COL_BTN_BG, COL_CARD_BORDER, COL_SECONDARY),
            FooterAction::Exit => (btn_exit(vm.lang), COL_BTN_EXIT_BG, COL_BTN_EXIT_BORDER, COL_BTN_EXIT_TEXT),
        };
        draw_round_box(hdc, r, 10, fill, border);
        draw_text(
            hdc,
            label,
            r,
            text_col,
            DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
        );
    }
}

unsafe fn paint_about_body(
    hdc: Hdc,
    vm: &FlyoutViewModel<'_>,
    font_bold: Hfont,
    font_ui: Hfont,
    font_small: Hfont,
) {
    // Info card
    let info_r = (PAD_X, HEADER_HEIGHT + 10, FLYOUT_WIDTH - PAD_X, HEADER_HEIGHT + 176);
    draw_round_box(hdc, info_r, 12, COL_CARD_BG, COL_CARD_BORDER);

    SelectObject(hdc, font_bold);
    let ver_line = format!("Multi-Monitor Tray Dimmer v{}", current_version());
    draw_text(
        hdc,
        &ver_line,
        (PAD_X + 12, info_r.1 + 10, info_r.2 - 12, info_r.1 + 30),
        COL_TITLE,
        DT_LEFT | DT_VCENTER | DT_SINGLELINE,
    );

    SelectObject(hdc, font_small);
    let features = about_features(vm.lang, vm.night_brightness);
    draw_text(
        hdc,
        &features,
        (PAD_X + 12, info_r.1 + 34, info_r.2 - 12, info_r.3 - 8),
        COL_SECONDARY,
        DT_LEFT | DT_WORDBREAK,
    );

    // Buttons: GitHub, Back
    let (github_r, back_r) = about_button_rects();
    SelectObject(hdc, font_bold);
    draw_round_box(hdc, github_r, 10, COL_PILL_LIGHT, COL_PILL_LIGHT);
    draw_text(
        hdc,
        btn_github(vm.lang),
        github_r,
        COL_DARK_TEXT,
        DT_CENTER | DT_VCENTER | DT_SINGLELINE,
    );

    SelectObject(hdc, font_ui);
    draw_round_box(hdc, back_r, 10, COL_BTN_BG, COL_CARD_BORDER);
    draw_text(
        hdc,
        btn_back(vm.lang),
        back_r,
        COL_SECONDARY,
        DT_CENTER | DT_VCENTER | DT_SINGLELINE,
    );
}

#[cfg(test)]
mod preview_tests {
    use super::*;
    use std::path::Path;

    #[repr(C)]
    struct BitmapInfoHeader {
        bi_size: u32,
        bi_width: i32,
        bi_height: i32,
        bi_planes: u16,
        bi_bit_count: u16,
        bi_compression: u32,
        bi_size_image: u32,
        bi_x_pels_per_meter: i32,
        bi_y_pels_per_meter: i32,
        bi_clr_used: u32,
        bi_clr_important: u32,
    }

    #[link(name = "user32")]
    extern "system" {
        fn GetDC(hwnd: Hwnd) -> Hdc;
        fn ReleaseDC(hwnd: Hwnd, hdc: Hdc) -> i32;
    }

    #[link(name = "gdi32")]
    extern "system" {
        fn CreateDIBSection(
            hdc: Hdc,
            pbmi: *const BitmapInfoHeader,
            usage: u32,
            ppv_bits: *mut *mut c_void,
            h_section: *mut c_void,
            offset: u32,
        ) -> Hbitmap;
    }

    unsafe fn render_to_bmp(vm: &FlyoutViewModel<'_>, out_path: &Path) {
        let w = FLYOUT_WIDTH;
        let h = compute_flyout_height(vm.monitor_count, vm.sync_all, vm.about_open);

        let screen_dc = GetDC(std::ptr::null_mut());
        let mem_dc = CreateCompatibleDC(screen_dc);
        let bmi = BitmapInfoHeader {
            bi_size: std::mem::size_of::<BitmapInfoHeader>() as u32,
            bi_width: w,
            bi_height: -h, // top-down DIB
            bi_planes: 1,
            bi_bit_count: 32,
            bi_compression: 0,
            bi_size_image: 0,
            bi_x_pels_per_meter: 0,
            bi_y_pels_per_meter: 0,
            bi_clr_used: 0,
            bi_clr_important: 0,
        };
        let mut bits: *mut c_void = std::ptr::null_mut();
        let dib = CreateDIBSection(mem_dc, &bmi, 0, &mut bits, std::ptr::null_mut(), 0);
        let old = SelectObject(mem_dc, dib);

        paint_flyout(mem_dc, vm);

        let row_stride_24 = ((w * 3 + 3) / 4) * 4;
        let pixel_bytes = (row_stride_24 * h) as usize;
        let file_size = 54 + pixel_bytes;
        let mut bmp = Vec::with_capacity(file_size);
        // BMP file header (14 bytes)
        bmp.extend_from_slice(b"BM");
        bmp.extend_from_slice(&(file_size as u32).to_le_bytes());
        bmp.extend_from_slice(&0u32.to_le_bytes());
        bmp.extend_from_slice(&54u32.to_le_bytes());
        // DIB header (40 bytes) — bottom-up standard 24-bit BMP
        bmp.extend_from_slice(&40u32.to_le_bytes());
        bmp.extend_from_slice(&w.to_le_bytes());
        bmp.extend_from_slice(&h.to_le_bytes());
        bmp.extend_from_slice(&1u16.to_le_bytes());
        bmp.extend_from_slice(&24u16.to_le_bytes());
        bmp.extend_from_slice(&0u32.to_le_bytes());
        bmp.extend_from_slice(&(pixel_bytes as u32).to_le_bytes());
        bmp.extend_from_slice(&0i32.to_le_bytes());
        bmp.extend_from_slice(&0i32.to_le_bytes());
        bmp.extend_from_slice(&0u32.to_le_bytes());
        bmp.extend_from_slice(&0u32.to_le_bytes());

        let src = std::slice::from_raw_parts(bits as *const u8, (w * h * 4) as usize);
        for y in (0..h).rev() {
            let row_off = (y * w * 4) as usize;
            for x in 0..w as usize {
                let p = row_off + x * 4;
                bmp.push(src[p]);     // B
                bmp.push(src[p + 1]); // G
                bmp.push(src[p + 2]); // R
            }
            while (bmp.len() - 54) % (row_stride_24 as usize) != 0 {
                bmp.push(0);
            }
        }

        std::fs::write(out_path, &bmp).expect("Failed to write preview BMP");

        SelectObject(mem_dc, old);
        DeleteObject(dib);
        DeleteDC(mem_dc);
        ReleaseDC(std::ptr::null_mut(), screen_dc);
    }

    #[test]
    #[ignore]
    fn render_readme_screenshots() {
        let preview_dir = Path::new("target/previews");
        std::fs::create_dir_all(preview_dir).unwrap();
        let upd = UpdateState::Idle;

        let make_cards = |lang: Lang| {
            let m1 = match lang {
                Lang::Ru => "Монитор 1 (Основной)",
                Lang::En => "Monitor 1 (Primary)",
            };
            let prefix = match lang {
                Lang::Ru => "Монитор",
                Lang::En => "Monitor",
            };
            vec![
                SliderCardItem { label: m1.into(), brightness: 80, accent_amber: true, is_active: true },
                SliderCardItem { label: format!("{prefix} 2"), brightness: 80, accent_amber: false, is_active: false },
                SliderCardItem { label: format!("{prefix} 3"), brightness: 80, accent_amber: false, is_active: false },
                SliderCardItem { label: format!("{prefix} 4"), brightness: 80, accent_amber: false, is_active: false },
            ]
        };

        for (lang, about, name) in [
            (Lang::Ru, false, "flyout-ru.bmp"),
            (Lang::En, false, "flyout-en.bmp"),
            (Lang::Ru, true, "about-ru.bmp"),
            (Lang::En, true, "about-en.bmp"),
        ] {
            let vm = FlyoutViewModel {
                lang,
                sync_all: false,
                night_brightness: 40,
                autostart: true,
                about_open: about,
                monitor_count: 4,
                cards: make_cards(lang),
                update_state: &upd,
            };
            unsafe {
                render_to_bmp(&vm, &preview_dir.join(name));
            }
        }
    }
}
