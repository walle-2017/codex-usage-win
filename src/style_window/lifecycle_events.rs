//! Settings window size, DPI, close and destroy message handling.
//!
//! Keep WM_DPICHANGED sizing before child layout, and preserve the JSON
//! discard confirmation, timer shutdown and resource-release ordering.
//! Never hold STATE while calling synchronous native window destruction.

use super::*;

thread_local! {
    static SETTINGS_GEOMETRY_UPDATING: Cell<bool> = const { Cell::new(false) };
    static SETTINGS_IN_SIZE_MOVE: Cell<bool> = const { Cell::new(false) };
}

// SetWindowPos in WM_DPICHANGED can synchronously deliver WM_SIZE.
// A scoped guard prevents nested layout and synchronous painting, including
// the initial hidden-window placement before STATE exists.
struct GeometryUpdateGuard(bool);

impl GeometryUpdateGuard {
    fn begin() -> Self {
        Self(SETTINGS_GEOMETRY_UPDATING.with(|active| active.replace(true)))
    }
}

impl Drop for GeometryUpdateGuard {
    fn drop(&mut self) {
        SETTINGS_GEOMETRY_UPDATING.with(|active| active.set(self.0));
    }
}

pub(super) fn settings_geometry_update_active() -> bool {
    SETTINGS_GEOMETRY_UPDATING.with(Cell::get)
}

pub(super) fn settings_defer_expensive_paint() -> bool {
    settings_geometry_update_active() || SETTINGS_IN_SIZE_MOVE.with(Cell::get)
}

// Layout changes need a complete new parent/child frame, but not a
// synchronous RDW_UPDATENOW inside the native move/size message.
fn invalidate_settings_geometry(hwnd: HWND) {
    unsafe {
        let _ = RedrawWindow(hwnd, None, HRGN::default(),
            RDW_INVALIDATE | RDW_ERASE | RDW_ALLCHILDREN);
    }
}

pub(super) fn is_settings_lifecycle_message(msg: u32) -> bool {
    matches!(
        msg,
        WM_DPICHANGED | WM_SIZE | WM_ENTERSIZEMOVE | WM_EXITSIZEMOVE
            | WM_GETMINMAXINFO | WM_CLOSE | WM_DESTROY
    )
}

pub(super) unsafe fn handle_settings_lifecycle_message(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_ENTERSIZEMOVE => {
            SETTINGS_IN_SIZE_MOVE.with(|active| active.set(true));
            LRESULT(0)
        }
        WM_EXITSIZEMOVE => {
            SETTINGS_IN_SIZE_MOVE.with(|active| active.set(false));
            // One normal final frame also resumes deferred cache warmup.
            invalidate_settings_geometry(hwnd);
            LRESULT(0)
        }
        WM_DPICHANGED => {
            let _geometry = GeometryUpdateGuard::begin();
            let suggested = &*(lparam.0 as *const RECT);
            let _ = SetWindowPos(
                hwnd,
                HWND::default(),
                suggested.left,
                suggested.top,
                suggested.right - suggested.left,
                suggested.bottom - suggested.top,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
            refresh_settings_ui_font(hwnd);
            layout_numeric_edits(hwnd);
            layout_hex_edits(hwnd);
            layout_settings_children(hwnd);
            invalidate_settings_geometry(hwnd);
            LRESULT(0)
        }
        WM_SIZE => {
            // The outer DPI handler will lay out children at the final size.
            if !settings_geometry_update_active() {
                let _geometry = GeometryUpdateGuard::begin();
                layout_settings_children(hwnd);
                invalidate_settings_geometry(hwnd);
            }
            LRESULT(0)
        }
        WM_GETMINMAXINFO => {
            let info = &mut *(lparam.0 as *mut MINMAXINFO);
            info.ptMinTrackSize.x = scale(hwnd, WINDOW_MIN_WIDTH);
            info.ptMinTrackSize.y = scale(hwnd, WINDOW_MIN_HEIGHT);
            LRESULT(0)
        }
        WM_CLOSE => {
            let (dirty, pending) = {
                let state = STATE.lock().unwrap_or_else(|e| e.into_inner());
                state
                    .as_ref()
                    .map(|s| (json_has_pending_changes(s.json_dirty, s.json_import_pending_apply), s.pending_discard_action.is_some()))
                    .unwrap_or((false, false))
            };
            if pending {
                return LRESULT(0);
            }
            if dirty {
                request_discard_confirmation(hwnd, PendingDiscardAction::Close);
                return LRESULT(0);
            }
            send_parent(WM_STYLE_SAVE, 0, 0);
            let _ = DestroyWindow(hwnd);
            LRESULT(0)
        },
        WM_DESTROY => {
            SETTINGS_IN_SIZE_MOVE.with(|active| active.set(false));
            invalidate_json_scroll_layout_cache();
            end_submenu_frame_clock(hwnd);
            PRESET_GALLERY_FRAMES.with(|cell| *cell.borrow_mut() = None);
            SETTINGS_GALLERY_REFRESH.with(|cell| cell.set(false));
            SETTINGS_GALLERY_WARM_REQUESTED.with(|cell| cell.set(false));
            SUBMENU_CARD_FRAMES.with(|cell| *cell.borrow_mut() = None);
            SETTINGS_PAINT_BUFFER.with(|cell| *cell.borrow_mut() = None);
            JSON_SCROLLBAR_PAINT_BUFFER.with(|cell| *cell.borrow_mut() = None);
            reset_json_scroll_frame_clock();
            let _ = KillTimer(hwnd, JSON_SCROLL_DRAG_FRAME_TIMER_ID);
            let _ = KillTimer(hwnd, JSON_ACTION_TIMER_ID);
            let _ = KillTimer(hwnd, JSON_SCROLLBAR_TIMER_ID);
            let _ = KillTimer(hwnd, JSON_VALIDATION_TIMER_ID);
            let _ = KillTimer(hwnd, JSON_ERROR_SHAKE_TIMER_ID);
            let resources = {
                let mut state = STATE.lock().unwrap_or_else(|e| e.into_inner());
                state.take().map(|s| (s.font, s.json_font, s.edit_brush, s.json_save_mask))
            };
            if let Some((font, json_font, edit_brush, json_save_mask)) = resources {
                if font != 0 {
                    let _ = DeleteObject(HGDIOBJ(font as *mut _));
                }
                if json_font != 0 {
                    let _ = DeleteObject(HGDIOBJ(json_font as *mut _));
                }
                if edit_brush != 0 {
                    let _ = DeleteObject(HGDIOBJ(edit_brush as *mut _));
                }
                let mask = json_save_mask.to_hwnd();
                if !mask.0.is_null() {
                    let _ = DestroyWindow(mask);
                }
            }
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

#[cfg(test)]
mod geometry_update_tests {
    use super::*;

    #[test]
    fn geometry_update_guard_suppresses_nested_size_layout() {
        assert!(!settings_geometry_update_active());
        {
            let _outer = GeometryUpdateGuard::begin();
            assert!(settings_geometry_update_active());
            assert!(settings_defer_expensive_paint());
            {
                let _inner = GeometryUpdateGuard::begin();
                assert!(settings_geometry_update_active());
            }
            assert!(settings_geometry_update_active());
        }
        assert!(!settings_geometry_update_active());
        assert!(!settings_defer_expensive_paint());
    }

    #[test]
    fn move_loop_defers_cache_warmup_until_exit() {
        SETTINGS_IN_SIZE_MOVE.with(|active| active.set(true));
        let during = settings_defer_expensive_paint();
        SETTINGS_IN_SIZE_MOVE.with(|active| active.set(false));
        assert!(during);
        assert!(!settings_defer_expensive_paint());
    }
}
