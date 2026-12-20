fn is_interactive_desktop(station: &str, desktop: &str, visible: bool) -> bool {
    visible && station.eq_ignore_ascii_case("WinSta0") && desktop.eq_ignore_ascii_case("Default")
}

#[cfg(windows)]
mod windows_desktop {
    use super::is_interactive_desktop;
    use std::{mem::size_of, ptr::null_mut};
    use windows_sys::Win32::{
        Foundation::HANDLE,
        System::{StationsAndDesktops::*, Threading::GetCurrentThreadId},
    };

    const WSF_VISIBLE: u32 = 1;

    unsafe fn object_name(object: HANDLE) -> Option<String> {
        let mut bytes = 0;
        GetUserObjectInformationW(object, UOI_NAME, null_mut(), 0, &mut bytes);
        if bytes < 2 { return None; }
        let mut name = vec![0u16; bytes as usize / 2];
        if GetUserObjectInformationW(object, UOI_NAME, name.as_mut_ptr().cast(), bytes, &mut bytes) == 0 { return None; }
        String::from_utf16(name.split(|c| *c == 0).next()?).ok()
    }

    pub(super) fn on_interactive_desktop() -> bool {
        unsafe {
            let station = GetProcessWindowStation();
            let desktop = GetThreadDesktop(GetCurrentThreadId());
            if station.is_null() || desktop.is_null() { return false; }

            let mut flags = USEROBJECTFLAGS::default();
            let mut bytes = 0;
            if GetUserObjectInformationW(station, UOI_FLAGS, (&mut flags as *mut USEROBJECTFLAGS).cast(), size_of::<USEROBJECTFLAGS>() as u32, &mut bytes) == 0 {
                return false;
            }
            let input = OpenInputDesktop(0, 0, DESKTOP_READOBJECTS);
            if input.is_null() { return false; }
            let names = (object_name(station), object_name(desktop), object_name(input));
            CloseDesktop(input);
            match names {
                (Some(station), Some(desktop), Some(input)) => is_interactive_desktop(&station, &desktop, flags.dwFlags & WSF_VISIBLE != 0)
                    && desktop.eq_ignore_ascii_case(&input),
                _ => false,
            }
        }
    }
}

pub(crate) fn skip_if_no_interactive_desktop(test: &str) -> bool {
    #[cfg(windows)]
    {
        if windows_desktop::on_interactive_desktop() { return false; }
        eprintln!("SKIP {test}: nécessite WinSta0\\Default visible (bureau interactif; SSH/service non pris en charge)");
    }
    #[cfg(not(windows))]
    eprintln!("SKIP {test}: tests GUI Win32 indisponibles hors Windows");
    true
}

#[cfg(test)]
mod tests {
    use super::is_interactive_desktop;

    #[test]
    fn accepts_only_the_visible_default_desktop_on_winsta0() {
        assert!(is_interactive_desktop("WinSta0", "Default", true));
        assert!(is_interactive_desktop("winsta0", "default", true));
        assert!(!is_interactive_desktop("Service-0x0-3e7$", "Default", true));
        assert!(!is_interactive_desktop("WinSta0", "Winlogon", true));
        assert!(!is_interactive_desktop("WinSta0", "Default", false));
    }
}
