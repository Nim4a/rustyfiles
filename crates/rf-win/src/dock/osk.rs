//! The on-screen keyboard (`osk.exe`), toggled by the dock's own keyboard button, as Windows' taskbar's keyboard button toggles
//! its own: a click brings the keyboard up, the next click puts it away.
//!
//! WHY `osk.exe` AND NOT WINDOWS 11'S TOUCH KEYBOARD: the taskbar's keyboard button calls the shell's hidden `ITipInvocation`
//! COM class (`{4CE576FA-83DC-4F88-951C-9D0782B4E376}`: one method, `Toggle(HWND)`). That class was tried on this desktop PC
//! (2026-12-31): `Toggle` answered S_OK and showed nothing, because a PC without a touch screen has no touch keyboard to show —
//! the same click on the taskbar there leaves no keyboard either. The classic On-Screen Keyboard is the one that opens, by its
//! own main window (`OSKMainClass`): up closes it, not up starts it.

use windows::core::{PCWSTR, w};
use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{FindWindowW, PostMessageW, WM_CLOSE};

/// The On-Screen Keyboard's main window class.
const OSK_CLASS: PCWSTR = w!("OSKMainClass");

/// A click on the button: the keyboard comes up, or goes away when it is up.
pub fn toggle() {
    unsafe {
        // (its main window: `osk.exe` has one, and it is the same keyboard the screen's own shortcut opens)
        if let Ok(hwnd) = FindWindowW(OSK_CLASS, PCWSTR::null())
            && !hwnd.is_invalid()
        {
            let _ = PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0));
            return;
        }
        let _ = std::process::Command::new("osk.exe").spawn();
    }
}

/// Whether the keyboard is up now.
pub fn is_up() -> bool {
    unsafe { FindWindowW(OSK_CLASS, PCWSTR::null()).is_ok_and(|hwnd| !hwnd.is_invalid()) }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_window_class_is_the_on_screen_keyboards() {
        // (a wrong class name would make every click start another keyboard instead of putting the open one away)
        assert_eq!(super::OSK_CLASS.to_string().unwrap(), "OSKMainClass");
    }
}
