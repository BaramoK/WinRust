//! Pure state and geometry for topbar-managed virtual desktops.
//! Kept free of Windows dependencies so the rules can be host-tested.

const FORMAT: &str = "WINRUST-DESKS\t1";

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Desk {
    pub(crate) name: String,
    windows: Vec<isize>,
}

impl Desk {
    fn empty() -> Self { Self { name: String::new(), windows: Vec::new() } }
    pub(crate) fn windows(&self) -> &[isize] { &self.windows }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Desks {
    desks: Vec<Desk>,
    current: usize,
    previous: usize,
}

impl Default for Desks {
    fn default() -> Self { Self { desks: vec![Desk::empty()], current: 0, previous: 0 } }
}

impl Desks {
    pub(crate) fn len(&self) -> usize { self.desks.len() }
    pub(crate) fn current(&self) -> usize { self.current }
    pub(crate) fn previous(&self) -> usize { self.previous }
    pub(crate) fn get(&self, index: usize) -> Option<&Desk> { self.desks.get(index) }

    pub(crate) fn add(&mut self) -> usize {
        self.desks.push(Desk::empty());
        self.desks.len() - 1
    }

    /// Removes a desk and merges its windows into its left neighbor (or next desk if first).
    /// The final remaining desk cannot be removed.
    pub(crate) fn close(&mut self, index: usize) -> bool {
        if self.desks.len() <= 1 || index >= self.desks.len() { return false; }
        let target = if index > 0 { index - 1 } else { 0 };
        let removed = self.desks.remove(index);
        self.desks[target].windows.extend(removed.windows);
        if self.current == index { self.current = target; }
        else if self.current > index { self.current -= 1; }
        self.previous = if self.previous == index { self.current }
            else if self.previous > index { self.previous - 1 }
            else { self.previous };
        if self.previous == self.current { self.previous = self.neighbor(self.current); }
        true
    }

    pub(crate) fn jump(&mut self, index: usize) -> bool {
        if index >= self.desks.len() || index == self.current { return false; }
        self.previous = self.current;
        self.current = index;
        true
    }

    pub(crate) fn step(&mut self, by: isize) -> bool {
        if self.desks.len() <= 1 || by == 0 { return false; }
        let n = self.desks.len() as isize;
        self.jump((self.current as isize + by.rem_euclid(n)).rem_euclid(n) as usize)
    }

    pub(crate) fn prev(&mut self) -> bool { self.jump(self.previous) }

    pub(crate) fn assign(&mut self, hwnd: isize, desk: usize) -> bool {
        if desk >= self.desks.len() { return false; }
        for d in &mut self.desks { d.windows.retain(|&w| w != hwnd); }
        self.desks[desk].windows.push(hwnd);
        true
    }

    /// Drops a window's assignment wherever it sits (it died: its handle is gone for good).
    pub(crate) fn remove(&mut self, hwnd: isize) -> bool {
        let Some(i) = self.desks.iter().position(|d| d.windows.contains(&hwnd)) else { return false };
        self.desks[i].windows.retain(|&w| w != hwnd);
        true
    }

    pub(crate) fn desk_of(&self, hwnd: isize) -> Option<usize> {
        self.desks.iter().position(|d| d.windows.contains(&hwnd))
    }

    pub(crate) fn visible_on(&self, desk: usize) -> &[isize] {
        self.desks.get(desk).map_or(&[], |d| d.windows())
    }

    pub(crate) fn set_name(&mut self, desk: usize, name: String) -> bool {
        let Some(d) = self.desks.get_mut(desk) else { return false };
        d.name = name;
        true
    }

    fn neighbor(&self, index: usize) -> usize {
        if index > 0 { index - 1 } else { usize::from(self.desks.len() > 1) }
    }


    /// Persist stable desk state only; HWND values are process-lifetime handles and must never survive a restart.
    /// Names are UTF-8 hex encoded so tabs and newlines round-trip within line records.
    pub(crate) fn serialize(&self) -> String {
        let mut out = format!("{FORMAT}\ncurrent\t{}\nprevious\t{}\n", self.current, self.previous);
        for (i, d) in self.desks.iter().enumerate() {
            out.push_str(&format!("desk\t{i}\t{}\n", hex_encode(d.name.as_bytes())));
        }
        out
    }

    /// A bad header resets state; malformed lines are ignored independently.
    pub(crate) fn parse(text: &str) -> Self {
        let mut lines = text.lines();
        if lines.next() != Some(FORMAT) { return Self::default(); }
        let (mut desks, mut current, mut previous) = (Vec::new(), 0usize, 0usize);
        for line in lines {
            let mut fields = line.split('\t');
            match (fields.next(), fields.next(), fields.next(), fields.next()) {
                (Some("current"), Some(i), None, None) => if let Ok(i) = i.parse::<usize>() { current = i; },
                (Some("previous"), Some(i), None, None) => if let Ok(i) = i.parse::<usize>() { previous = i; },
                (Some("desk"), Some(i), Some(name), None) => {
                    if let (Ok(i), Some(bytes)) = (i.parse::<usize>(), hex_decode(name)) {
                        if let (true, Ok(name)) = (i < 100_000, String::from_utf8(bytes)) {
                            if desks.len() <= i { desks.resize_with(i + 1, Desk::empty); }
                            desks[i].name = name;
                        }
                    }
                }
                _ => {}
            }
        }
        if desks.is_empty() { desks.push(Desk::empty()); }
        current = current.min(desks.len() - 1);
        previous = previous.min(desks.len() - 1);
        Self { desks, current, previous }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Rect { pub(crate) left: i32, pub(crate) top: i32, pub(crate) right: i32, pub(crate) bottom: i32 }

/// Cards fit their requested width where possible; narrower slots shrink to one pixel.
pub(crate) fn strip_rects(n: usize, width: i32, card_w: i32, gap: i32) -> (Vec<Rect>, i32) {
    if n == 0 || width <= 0 || n > i32::MAX as usize { return (Vec::new(), 0); }
    let slot = (width as usize / n).max(1) as i32;
    let gap = gap.max(0).min(slot - 1);
    let card_w = card_w.max(1).min(slot - gap);
    let total = n as i32 * card_w + n.saturating_sub(1) as i32 * gap;
    let rects = (0..n).map(|i| {
        let left = i as i32 * (card_w + gap);
        Rect { left, top: 0, right: left + card_w, bottom: 1 }
    }).collect();
    (rects, total)
}

fn hex_encode(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes { out.push(HEX[(b >> 4) as usize] as char); out.push(HEX[(b & 15) as usize] as char); }
    out
}

fn hex_decode(text: &str) -> Option<Vec<u8>> {
    if !text.len().is_multiple_of(2) { return None; }
    text.as_bytes().chunks_exact(2).map(|pair| {
        let digit = |b: u8| match b { b'0'..=b'9' => Some(b - b'0'), b'a'..=b'f' => Some(b - b'a' + 10), b'A'..=b'F' => Some(b - b'A' + 10), _ => None };
        Some(digit(pair[0])? * 16 + digit(pair[1])?)
    }).collect()
}

/// Only visible, non-minimized windows with no existing DWM cloak owner can be claimed by WinRust.
pub(crate) fn should_cloak(visible: bool, minimized: bool, cloaked: u32) -> bool {
    visible && !minimized && cloaked == 0
}

/// DWM_CLOAKED_APP is bit 0; never clear a shell or inherited cloak, even on a marked window.
pub(crate) fn should_uncloak(owned: bool, cloaked: u32) -> bool {
    owned && cloaked == 1
}

#[cfg(test)]
mod tests {
    use super::{Desks, Rect, strip_rects};

    #[test]
    fn dwm_policy_never_claims_windows_already_cloaked_by_another_owner() {
        use super::{should_cloak, should_uncloak};
        const APP: u32 = 1;
        const SHELL: u32 = 2;
        const INHERITED: u32 = 4;
        assert!(should_cloak(true, false, 0));
        assert!(!should_cloak(false, false, 0));
        assert!(!should_cloak(true, true, 0));
        assert!(!should_cloak(true, false, APP));
        assert!(!should_cloak(true, false, SHELL));
        assert!(should_uncloak(true, APP));
        assert!(!should_uncloak(false, APP));
        assert!(!should_uncloak(true, SHELL));
        assert!(!should_uncloak(true, APP | SHELL));
        assert!(!should_uncloak(true, INHERITED));
    }

    #[test]
    fn starts_with_one_desk_and_bad_header_resets() {
        assert_eq!(Desks::default().len(), 1);
        assert_eq!(Desks::parse("broken"), Desks::default());
        assert_eq!(Desks::parse("WINRUST-DESKS\t1\nwindow\tbad\tnope\n"), Desks::default());
    }

    #[test]
    fn add_navigation_and_previous_work() {
        let mut d = Desks::default();
        assert_eq!(d.add(), 1);
        assert_eq!(d.add(), 2);
        assert!(d.jump(2));
        assert_eq!((d.current(), d.previous()), (2, 0));
        assert!(d.step(1));
        assert_eq!(d.current(), 0);
        assert!(d.prev());
        assert_eq!(d.current(), 2);
        assert!(!d.jump(99));
        assert!(!d.step(0));
    }

    #[test]
    fn assignment_is_unique_and_rejects_invalid_index() {
        let mut d = Desks::default();
        let second = d.add();
        assert!(d.assign(42, 0));
        assert!(d.assign(42, second));
        assert_eq!(d.desk_of(42), Some(second));
        assert_eq!(d.visible_on(0), &[]);
        assert_eq!(d.visible_on(second), &[42]);
        assert!(!d.assign(42, 4));
        assert_eq!(d.desk_of(42), Some(second));
    }

    #[test]
    fn removing_a_window_drops_the_assignment_wherever_it_sits() {
        let mut d = Desks::default();
        let second = d.add();
        d.assign(7, second);
        assert!(d.remove(7));
        assert_eq!(d.desk_of(7), None);
        assert!(!d.remove(7), "gone for good");
        assert!(!d.remove(99));
    }

    #[test]
    fn closing_merges_windows_into_neighbor_and_preserves_valid_indices() {
        let mut d = Desks::default();
        let b = d.add();
        let c = d.add();
        d.assign(1, b);
        d.assign(2, c);
        assert!(d.close(b));
        assert_eq!(d.desk_of(1), Some(0));
        assert_eq!(d.current(), 0);
        assert_eq!(d.desk_of(2), Some(1));
        assert!(d.close(0));
        assert_eq!(d.desk_of(1), Some(0));
        assert_eq!(d.len(), 1);
        assert!(!d.close(0));
        assert!(!d.close(9));
    }

    #[test]
    fn persistence_round_trips_names_windows_and_many_desks() {
        let mut d = Desks::default();
        d.set_name(0, "Travail avec espaces\n雪".into());
        for i in 1..12 { d.add(); d.set_name(i, format!("Bureau {i}")); d.assign(i as isize, i); }
        d.jump(11);
        let restored = Desks::parse(&d.serialize());
        assert_eq!(restored.current(), d.current());
        assert_eq!(restored.previous(), d.previous());
        assert_eq!(restored.get(0).unwrap().name, "Travail avec espaces\n雪");
        assert_eq!(restored.len(), 12);
        assert_eq!(restored.desk_of(1), None, "ephemeral HWNDs must never be persisted");
    }

    #[test]
    fn parser_skips_malformed_records_and_clamps_indices() {
        let d = Desks::parse("WINRUST-DESKS\t1\ncurrent\t900\ndesk\t0\t6f6b\nwindow\t0\t7\nwindow\t0\tbroken\nunknown\tx\n");
        assert_eq!(d.current(), 0);
        assert_eq!(d.get(0).unwrap().name, "ok");
        assert_eq!(d.visible_on(0), &[], "legacy or malformed HWND records are ignored");
    }

    #[test]
    fn strip_handles_empty_normal_and_tight_widths() {
        assert_eq!(strip_rects(0, 400, 80, 8), (vec![], 0));
        assert_eq!(strip_rects(3, 400, 80, 8), (vec![
            Rect { left: 0, top: 0, right: 80, bottom: 1 },
            Rect { left: 88, top: 0, right: 168, bottom: 1 },
            Rect { left: 176, top: 0, right: 256, bottom: 1 },
        ], 256));
        let (tiny, total) = strip_rects(12, 60, 80, 10);
        assert_eq!(tiny.len(), 12);
        assert!(total <= 60);
        assert!(tiny.iter().all(|r| r.right - r.left >= 1));
        assert_eq!(strip_rects(4, 0, 80, 8), (vec![], 0));
    }
}
