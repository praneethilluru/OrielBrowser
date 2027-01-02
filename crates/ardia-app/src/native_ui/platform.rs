pub fn file_icon_png(_: &str, _: f64) -> Option<Vec<u8>> {
    None
}

pub type MenuArt = ();

pub fn prepare_menu_art(
    _: &[ardia_ui::NativeMenuItem],
) -> Option<Box<dyn FnOnce() -> MenuArt + Send>> {
    None
}

pub fn with_menu_art<R>(_: Option<MenuArt>, build: impl FnOnce() -> R) -> R {
    build()
}

pub fn haptic_alignment() {}

pub fn start_dictation() {
    #[cfg(target_os = "windows")]
    {
        use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
            INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, SendInput, VK_H, VK_LWIN,
        };
        let make = |vk: u16, flags: u32| INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: vk,
                    wScan: 0,
                    dwFlags: flags,
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        };
        let inputs = [
            make(VK_LWIN, 0),
            make(VK_H, 0),
            make(VK_H, KEYEVENTF_KEYUP),
            make(VK_LWIN, KEYEVENTF_KEYUP),
        ];
        unsafe {
            SendInput(
                inputs.len() as u32,
                inputs.as_ptr(),
                std::mem::size_of::<INPUT>() as i32,
            );
        }
    }
}
