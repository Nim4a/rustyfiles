//! The on-screen keyboard, toggled by the dock's own keyboard button, as Windows' taskbar's keyboard button does.
//!
//! WHY THE TOUCH KEYBOARD FIRST: the button in Windows 11's taskbar opens the touch keyboard (the panel `TextInputHost` shows),
//! through the hidden `ITipInvocation` COM class the shell itself makes (`{4CE576FA-83DC-4F88-951C-9D0782B4E376}`: one method,
//! `Toggle(HWND)`); a click shows it, the next click puts it away. Where that class cannot be made (an install without the touch
//! keyboard) the classic On-Screen Keyboard (`osk.exe`) is started instead, so the button never does nothing.
//!
//! The toggle is called on the island's own thread, which is the UI thread: no window has to be made, and the window the keys
//! type into stays the one in front.

use windows::core::{GUID, IUnknown, Interface};
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx};

/// The shell's own touch-keyboard invoker (`ITipInvocation`).
const CLSID_TIP_INVOCATION: GUID = GUID::from_u128(0x4ce576fa_83dc_4f88_951c_9d0782b4e376);

/// A click on the button: the on-screen keyboard comes up, or goes away when it is up.
pub fn toggle() {
    if !touch_keyboard() {
        // (no touch keyboard here: the classic one, started as its own window)
        let _ = std::process::Command::new("osk.exe").spawn();
    }
}

/// The touch keyboard's toggle through `ITipInvocation`. False when the class could not be made (or the call failed), so the
/// caller falls back to `osk.exe`.
///
/// The interface's vtable is taken by hand (`IUnknown`'s three entries, then `Toggle`): its IDL has no type library in the
/// `windows` crate to name it from, and a one-method COM class does not need one.
fn touch_keyboard() -> bool {
    unsafe {
        // (the thread may already be initialised, in this or another mode: either way the call below is the one that matters)
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let Ok(invoker) = CoCreateInstance::<_, IUnknown>(&CLSID_TIP_INVOCATION, None, CLSCTX_INPROC_SERVER) else { return false };
        let this = invoker.as_raw();
        let vtable = *(this as *const *const usize);
        if vtable.is_null() {
            return false;
        }
        // vtable[0..3] are QueryInterface, AddRef and Release; Toggle(HWND) is the first of its own
        let toggle: extern "system" fn(*mut core::ffi::c_void, isize) -> i32 = core::mem::transmute(*vtable.add(3));
        // (no owner window: the keyboard is the shell's own, placed by the shell as it does for the taskbar's button)
        toggle(this, 0) >= 0
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_class_id_is_the_touch_keyboards() {
        // (a wrong id would make every click fall back to osk.exe, which is hard to notice by eye)
        assert_eq!(super::CLSID_TIP_INVOCATION.to_u128(), 0x4ce576fa_83dc_4f88_951c_9d0782b4e376);
    }
}
