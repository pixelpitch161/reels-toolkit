//! What the app asks of Windows itself for the autopilot (UR3): how long the PC has been idle, and keeping it from
//! sleeping while a run works. Nothing else in the app calls the system for these.
//!
//! On Windows: `GetLastInputInfo` against `GetTickCount` for the idle time, `SetThreadExecutionState` for staying
//! awake (system sleep only: the screen may still turn off). Elsewhere the PC never says when it is idle and is
//! never kept awake.

/// Seconds since the last mouse or key anywhere on the PC (any session input, not only this app's); `None` when
/// the PC does not say.
#[cfg(windows)]
pub fn idle_seconds() -> Option<u64> {
    use windows_sys::Win32::System::SystemInformation::GetTickCount;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};

    let mut info = LASTINPUTINFO {
        cbSize: size_of::<LASTINPUTINFO>() as u32,
        dwTime: 0,
    };
    // SAFETY: `info` is a live, writable LASTINPUTINFO with `cbSize` set to its own size, as the call requires; the
    // call only writes `dwTime` within it.
    let ok = unsafe { GetLastInputInfo(&mut info) };
    if ok == 0 {
        return None;
    }
    // SAFETY: takes no arguments and touches no memory of ours.
    let now = unsafe { GetTickCount() };
    // Both are milliseconds since the PC started, wrapping every 49.7 days: the wrapping difference is the time
    // between them.
    Some(u64::from(now.wrapping_sub(info.dwTime)) / 1000)
}

/// Seconds since the last mouse or key anywhere on the PC; `None` when the PC does not say.
#[cfg(not(windows))]
pub fn idle_seconds() -> Option<u64> {
    None
}

/// Keeps the PC from sleeping (true) or lets it sleep again (false). The screen may still turn off. Called on the
/// interface thread, which lives as long as the app, so the setting holds until it is changed or the app ends.
#[cfg(windows)]
pub fn keep_awake(on: bool) {
    use windows_sys::Win32::System::Power::{ES_CONTINUOUS, ES_SYSTEM_REQUIRED, SetThreadExecutionState};

    let flags = if on {
        ES_CONTINUOUS | ES_SYSTEM_REQUIRED
    } else {
        ES_CONTINUOUS
    };
    // SAFETY: takes flags by value and touches no memory of ours; its answer (the earlier state, or 0 when refused)
    // is not needed: a refused call leaves the PC's own sleep settings, which is all that can be done.
    unsafe {
        SetThreadExecutionState(flags);
    }
}

/// Keeps the PC from sleeping (true) or lets it sleep again (false). Nothing here off Windows.
#[cfg(not(windows))]
pub fn keep_awake(_on: bool) {}
