//! topbar: virtual desktops over DWM cloaking — a window on another desk gets the APP cloak bit (DWM
//! attribute 14), a window on the current desk loses it. Only windows the bar lists can be cloaked, and only
//! a cloak bit 0 alone can carry is ever cleared: a shell or inherited cloak is Windows's and stays.
//! (split out of main.rs; shares its items through `super::*`.)

use super::*;
use deskmodel::{should_cloak, should_uncloak, Desks};

thread_local! {
    pub(super) static DESKS: RefCell<Desks> = RefCell::new(Desks::default());
    pub(super) static CLOAKED: RefCell<Vec<HWND>> = const { RefCell::new(Vec::new()) }; // the windows we cloaked this lifetime; the un-cloak step consults it, so a crashed bar never leaves one behind
}

/// Desktops belong to topbar only while Explorer is not the shell: with it, Windows keeps its own desks and cloaks.
pub(super) fn enabled() -> bool { !SHELL_EXPLORER.load(Relaxed) }

pub(super) fn len() -> usize { DESKS.with(|d| d.borrow().len()) }
pub(super) fn current() -> usize { DESKS.with(|d| d.borrow().current()) }
pub(super) fn previous() -> usize { DESKS.with(|d| d.borrow().previous()) }
pub(super) fn desk_of(hwnd: HWND) -> Option<usize> { DESKS.with(|d| d.borrow().desk_of(hwnd as isize)) }
pub(super) fn visible_on(desk: usize) -> Vec<isize> { DESKS.with(|d| d.borrow().visible_on(desk).to_vec()) }
pub(super) fn name_of(desk: usize) -> Option<String> { DESKS.with(|d| d.borrow().get(desk).map(|d| d.name.clone())) }

/// The desks' names and order live in `%APPDATA%\topbar-desks.txt`; window handles never persist (they die with the process).
pub(super) fn load() {
    let Ok(text) = std::fs::read_to_string(appdata_file("topbar-desks.txt")) else { return };
    DESKS.with(|d| d.replace(Desks::parse(&text)));
}

pub(super) fn save() {
    DESKS.with(|d| { let text = d.borrow().serialize(); std::fs::write(appdata_file("topbar-desks.txt"), text).ok(); });
}

/// At startup: the saved desks, a sweep for cloaks a killed or crashed previous bar left behind, then the
/// desks applied to the windows that exist now.
pub(super) unsafe fn init() {
    load();
    sweep_cloaked();
    apply();
}

/// Re-apply the desks to every listed window: one on another desk gets the APP cloak bit, one on the current
/// desk loses a cloak only bit 0 can carry. Bits are written only when they change, so the cloak events DWM
/// raises settle instead of looping.
pub(super) unsafe fn apply() {
    if !enabled() { return; }
    let mut wins: Vec<(HWND, u32)> = Vec::new();
    EnumWindows(Some(desk_collect), &mut wins as *mut _ as LPARAM);
    let cur = current();
    for &(w, cloak) in &wins {
        let on_other = desk_of(w).is_some_and(|d| d != cur);
        if on_other && should_cloak(IsWindowVisible(w) != 0, IsIconic(w) != 0, cloak) {
            set_cloak(w, 1);
            CLOAKED.with(|c| c.borrow_mut().push(w));
            continue;
        }
        // un-cloak: bit 0 alone — ours this lifetime (CLOAKED) or left behind by a previous run (cloak == 1)
        let owned = CLOAKED.with(|c| c.borrow().contains(&w));
        if should_uncloak(owned || cloak == 1, cloak) {
            set_cloak(w, 0);
            CLOAKED.with(|c| c.borrow_mut().retain(|&x| x != w));
        }
    }
}

/// Un-cloak every window whose cloak is bit 0 alone: a leftover of a previous run (init) or of ours (shutdown).
/// Windows's own desk cloaks carry the shell or inherited bits and stay.
unsafe fn sweep_cloaked() {
    let mut wins: Vec<(HWND, u32)> = Vec::new();
    EnumWindows(Some(desk_collect), &mut wins as *mut _ as LPARAM);
    for &(w, cloak) in &wins {
        if cloak == 1 { set_cloak(w, 0); }
    }
    CLOAKED.with(|c| c.borrow_mut().clear());
}

/// Clean shutdown or `--restore`: nothing may stay hidden once the bar is gone.
pub(super) unsafe fn shutdown() { sweep_cloaked(); }

/// collect's rule, keeping windows that are already cloaked and their bits: a window the desks may act on.
unsafe extern "system" fn desk_collect(h: HWND, lp: LPARAM) -> i32 {
    if let Some(cloak) = cloak_bits(h) {
        (*(lp as *mut Vec<(HWND, u32)>)).push((h, cloak));
    }
    1
}

/// DWM attribute 14 carries the cloak bitmask (apps::cloak_bits reads it); set it to hide or un-hide a window.
unsafe fn set_cloak(w: HWND, value: u32) {
    DwmSetWindowAttribute(w, 14, &value as *const u32 as _, 4);
}

/// Desk commands: the model, then the windows re-cloaked, then the file. T3/T4 wire menus, wheel and `!taskview` here.
pub(super) fn jump(index: usize) -> bool {
    let changed = DESKS.with(|d| d.borrow_mut().jump(index));
    if changed { unsafe { apply(); } save(); }
    changed
}

pub(super) fn step(by: isize) -> bool {
    let changed = DESKS.with(|d| d.borrow_mut().step(by));
    if changed { unsafe { apply(); } save(); }
    changed
}

pub(super) fn prev() -> bool {
    let changed = DESKS.with(|d| d.borrow_mut().prev());
    if changed { unsafe { apply(); } save(); }
    changed
}

pub(super) fn add() -> usize {
    let index = DESKS.with(|d| d.borrow_mut().add());
    unsafe { apply(); }
    save();
    index
}

pub(super) fn close(index: usize) -> bool {
    let changed = DESKS.with(|d| d.borrow_mut().close(index));
    if changed { unsafe { apply(); } save(); }
    changed
}

pub(super) fn assign(hwnd: HWND, desk: usize) -> bool {
    let changed = DESKS.with(|d| d.borrow_mut().assign(hwnd as isize, desk));
    if changed { unsafe { apply(); } save(); }
    changed
}

/// A listed window joins the desk that is current when it first shows, and keeps it until something moves it.
/// Windows the desks do not list (our own, unlisted overlays) are left alone.
pub(super) unsafe fn ensure(hwnd: HWND) {
    if !enabled() || cloak_bits(hwnd).is_none() { return; }
    if desk_of(hwnd).is_none() { assign(hwnd, current()); }
}

/// A window died: its desk forgets it, and a handle reused later starts on the current desk again.
pub(super) fn forget(hwnd: HWND) {
    DESKS.with(|d| d.borrow_mut().remove(hwnd as isize));
}

/// The list rule: a window the desks may act on is only one on the current desk, or one they have not placed
/// yet. `collect` drops the rest, so the buttons, the dock, the Alt+Tab grid, the previews and the snap groups
/// all agree on what the current desk shows.
pub(super) fn on_current(hwnd: HWND) -> bool {
    desk_of(hwnd).is_none_or(|d| d == current())
}

/// Follows a window to its desk: brought to the front or given the focus while on another desk, the desks switch
/// to it first, so an activation never lands on a window the bar keeps hidden. true when the desk changed.
pub(super) fn follow(hwnd: HWND) -> bool {
    if !enabled() { return false; }
    let Some(d) = desk_of(hwnd) else { return false };
    d != current() && jump(d)
}

pub(super) fn set_name(desk: usize, name: String) -> bool {
    let changed = DESKS.with(|d| d.borrow_mut().set_name(desk, name));
    if changed { save(); }
    changed
}
