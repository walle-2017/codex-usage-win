//! Native editor child layout, font measurement and focus-safe visibility.
//! Preserve Win32 focus notification order and release STATE before child calls.

use super::*;

pub(super) unsafe fn create_settings_ui_font(hwnd: HWND, language: LanguageId) -> HFONT {
    let face = native_interop::wide_str(fonts::face(fonts::FontRole::Ui, Some(language)));
    CreateFontW(
        -scale(hwnd, 14),
        0, 0, 0, FW_NORMAL.0 as i32, 0, 0, 0,
        DEFAULT_CHARSET.0 as u32,
        OUT_TT_PRECIS.0 as u32,
        CLIP_DEFAULT_PRECIS.0 as u32,
        CLEARTYPE_QUALITY.0 as u32,
        (DEFAULT_PITCH.0 | FF_DONTCARE.0) as u32,
        PCWSTR::from_raw(face.as_ptr()),
    )
}

// WM_DPICHANGED must recreate the shared UI font before measuring the EDIT
// children. Do not hold STATE during synchronous WM_SETFONT messages.
pub(super) unsafe fn refresh_settings_ui_font(hwnd: HWND) {
    let Some(language) = ({
        let state = STATE.lock().unwrap_or_else(|e| e.into_inner());
        state.as_ref().map(|s| s.snapshot.language)
    }) else {
        return;
    };
    let font = create_settings_ui_font(hwnd, language);
    if font.0.is_null() {
        return;
    }
    let controls = {
        let mut state = STATE.lock().unwrap_or_else(|e| e.into_inner());
        state.as_mut().map(|s| {
            let old = std::mem::replace(&mut s.font, font.0 as isize);
            (old, s.numeric_edits, s.blur_edit, s.corner_edit, s.hex_edits)
        })
    };
    let Some((old, rgba, blur, corner, hex)) = controls else {
        let _ = DeleteObject(font);
        return;
    };
    for child in rgba.into_iter().chain([blur, corner]).chain(hex) {
        let _ = SendMessageW(child.to_hwnd(), WM_SETFONT, WPARAM(font.0 as usize), LPARAM(0));
    }
    if old != 0 {
        let _ = DeleteObject(HGDIOBJ(old as *mut _));
    }
}

// The parent owns the rounded frame; a native EDIT owns only its inset
// rectangle. Explicitly constrain its visible region after Win32 sizing,
// even if EDIT internally expands to its minimum font-dependent height.
unsafe fn set_rgba_edit_bounds(edit: HWND, bounds: RECT) {
    let width = bounds.right - bounds.left;
    let height = bounds.bottom - bounds.top;
    if width <= 0 || height <= 0 {
        return;
    }
    if SetWindowPos(edit, HWND::default(), bounds.left, bounds.top, width, height,
        SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOCOPYBITS).is_err() {
        return;
    }
    let region = CreateRectRgn(0, 0, width, height);
    // Keep the exact same region but batch its redraw with the parent
    // geometry frame instead of invalidating each RGBA child synchronously.
    let redraw = !settings_geometry_update_active();
    if !region.0.is_null() && SetWindowRgn(edit, region, redraw) == 0 {
        // On success Win32 owns the region; on failure we still own it.
        let _ = DeleteObject(region);
    }
}

// Read the edit's actual selected font, not an assumed 96-DPI line height.
// This also handles a popup moved between monitors with different DPI and
// Windows font metrics without relying on EM_SETRECT (multiline-only).
pub(super) unsafe fn single_line_edit_font_height(edit: HWND, fallback: i32) -> i32 {
    let dc = GetDC(edit);
    if dc.0.is_null() {
        return fallback.max(1);
    }
    let selected = SendMessageW(edit, WM_GETFONT, WPARAM(0), LPARAM(0));
    let old_font = if selected.0 != 0 {
        Some(SelectObject(dc, HGDIOBJ(selected.0 as *mut _)))
    } else {
        None
    };
    let mut metrics = TEXTMETRICW::default();
    let measured = GetTextMetricsW(dc, &mut metrics).as_bool();
    if let Some(old_font) = old_font {
        let _ = SelectObject(dc, old_font);
    }
    let _ = ReleaseDC(edit, dc);
    if measured && metrics.tmHeight > 0 {
        metrics.tmHeight.saturating_add(metrics.tmExternalLeading.max(0))
    } else {
        fallback.max(1)
    }
}

#[allow(clippy::type_complexity)]
pub(super) fn editor_layout_snapshot(
) -> Option<([SendHwnd; 4], SendHwnd, SendHwnd, Section, bool, bool, bool)> {
    let state = STATE.lock().unwrap_or_else(|e| e.into_inner());
    let s = state.as_ref()?;
    Some((
        s.numeric_edits,
        s.blur_edit,
        s.corner_edit,
        s.section,
        matches!(
            s.section,
            Section::Panel | Section::Tooltip | Section::Text | Section::Progress | Section::Interaction
        ) && matches!(s.editor, EditorSelection::Color(_)),
        matches!(s.section, Section::Panel | Section::Tooltip),
        matches!(s.section, Section::Panel | Section::Tooltip | Section::Progress),
    ))
}

pub(super) fn release_editor_focus_before_layout(
    hwnd: HWND,
    numeric_edits: &[SendHwnd; 4],
    blur_edit: SendHwnd,
    corner_edit: SendHwnd,
    show_color: bool,
    show_blur: bool,
    show_corner: bool,
) {
    unsafe {
        let focused = GetFocus();
        let hiding_focused_color =
            !show_color && numeric_edits.iter().any(|edit| edit.to_hwnd() == focused);
        let hiding_focused_blur = !show_blur && blur_edit.to_hwnd() == focused;
        let hiding_focused_corner = !show_corner && corner_edit.to_hwnd() == focused;

        if hiding_focused_color || hiding_focused_blur || hiding_focused_corner {
            // SetFocus synchronously sends EN_KILLFOCUS to the old EDIT control.
            // This must run with STATE unlocked or WM_COMMAND would re-enter
            // STATE.lock() on the same UI thread and deadlock.
            let _ = SetFocus(hwnd);
        }
    }
}

pub(super) fn layout_numeric_edits(hwnd: HWND) {
    // Copy every HWND and visibility decision while STATE is locked, then release
    // the mutex before calling Win32. ShowWindow/SetFocus can synchronously send
    // WM_COMMAND focus notifications back into this window procedure.
    let Some((numeric_edits, blur_edit, corner_edit, section, show_color, show_blur, show_corner)) =
        editor_layout_snapshot()
    else {
        return;
    };

    release_editor_focus_before_layout(
        hwnd,
        &numeric_edits,
        blur_edit,
        corner_edit,
        show_color,
        show_blur,
        show_corner,
    );

    unsafe {
        // All numeric/blur/corner children use the same UI font. Measure once
        // per relayout, then center each native single-line EDIT in its frame.
        let font_height = single_line_edit_font_height(numeric_edits[0].to_hwnd(), scale(hwnd, 14));
        let text_padding = scale(hwnd, 4);
        for (index, edit) in numeric_edits.iter().enumerate() {
            let r = centered_single_line_edit_rect(
                numeric_edit_rect(hwnd, section, index), font_height, text_padding,
            );
            set_rgba_edit_bounds(edit.to_hwnd(), r);
            let _ = ShowWindow(
                edit.to_hwnd(),
                if show_color { SW_SHOW } else { SW_HIDE },
            );
        }

        let blur_rect = centered_single_line_edit_rect(
            blur_edit_rect(hwnd, section), font_height, text_padding,
        );
        let _ = SetWindowPos(
            blur_edit.to_hwnd(),
            HWND::default(),
            blur_rect.left,
            blur_rect.top,
            blur_rect.right - blur_rect.left,
            blur_rect.bottom - blur_rect.top,
            SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOCOPYBITS,
        );
        let _ = ShowWindow(
            blur_edit.to_hwnd(),
            if show_blur { SW_SHOW } else { SW_HIDE },
        );

        let corner_rect = centered_single_line_edit_rect(
            corner_edit_rect(hwnd), font_height, text_padding,
        );
        let _ = SetWindowPos(
            corner_edit.to_hwnd(),
            HWND::default(),
            corner_rect.left,
            corner_rect.top,
            corner_rect.right - corner_rect.left,
            corner_rect.bottom - corner_rect.top,
            SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOCOPYBITS,
        );
        let _ = ShowWindow(
            corner_edit.to_hwnd(),
            if show_corner { SW_SHOW } else { SW_HIDE },
        );
    }
}

pub(super) fn hex_layout_snapshot() -> Option<([SendHwnd; HEX_EDIT_COUNT], Section, Option<StyleColorTarget>)> {
    let state = STATE.lock().unwrap_or_else(|e| e.into_inner());
    let s = state.as_ref()?;
    Some((s.hex_edits, s.section, s.focused_hex_edit))
}

pub(super) fn layout_hex_edits(hwnd: HWND) {
    let Some((hex_edits, section, focused_target)) = hex_layout_snapshot() else {
        return;
    };

    unsafe {
        let font_height = single_line_edit_font_height(hex_edits[0].to_hwnd(), scale(hwnd, 14));
        let text_padding = scale(hwnd, 4);
        if let Some(target) = focused_target {
            if color_row_index(section, target).is_none() {
                let index = encode_color_target(target);
                if hex_edits[index].to_hwnd() == GetFocus() {
                    let _ = SetFocus(hwnd);
                }
            }
        }
        for (index, target) in COLOR_TARGETS.iter().copied().enumerate() {
            let edit = hex_edits[index].to_hwnd();
            if let Some(row_index) = color_row_index(section, target) {
                let r = centered_single_line_edit_rect(
                    hex_edit_rect(hwnd, row_index), font_height, text_padding,
                );
                let _ = SetWindowPos(
                    edit,
                    HWND::default(),
                    r.left,
                    r.top,
                    r.right - r.left,
                    r.bottom - r.top,
                    SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOCOPYBITS,
                );
                let _ = ShowWindow(edit, SW_SHOW);
            } else {
                let _ = ShowWindow(edit, SW_HIDE);
            }
        }
    }
}
