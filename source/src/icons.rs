//! The phone's Scooter Bros app takes the "L" of Lucia's vehicles straight from the game's
//! dictionary of map icons, past the lookup that scripts can swap. While Lucia plays as Mandy, that
//! entry of the dictionary points to the "M" that scripts/mandy_icons.luau has VISE load. The
//! game's own picture goes back when the mod is turned off or VISE lets go of the "M" (which it
//! destroys only 30 frames later). Without the script, nothing is changed.

use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering::Relaxed};
use std::sync::Mutex;

use crate::{mem, names};

/// The game's store of texture dictionaries, its table, and how many places that has.
const STORE: usize = 0x0ab4_2e88;
const STORE_VTABLE: usize = 0x061c_f7c0;
const SLOTS: usize = STORE + 0x38;
const SLOT_COUNT: usize = STORE + 0x10;

const fn joaat(name: &[u8]) -> u32 {
    let (mut h, mut i) = (0u32, 0);
    while i < name.len() {
        h = h.wrapping_add(name[i] as u32);
        h = h.wrapping_add(h << 10);
        h ^= h >> 6;
        i += 1;
    }
    h = h.wrapping_add(h << 3);
    h ^= h >> 11;
    h.wrapping_add(h << 15)
}

/// The game's icon, and the picture the script loads for it.
const ICONS: [(u32, u32); 2] = [
    (joaat(b"blip_overlay_mission_l"), joaat(b"mandy_phone_m")),
    (joaat(b"blip_overlay_mission_j_or_l"), joaat(b"mandy_phone_j_or_m")),
];

#[derive(Clone, Copy)]
struct Swap {
    /// The dictionary's pointer to the picture, what it was, and what it is now.
    cell: usize,
    stock: usize,
    ours: usize,
    /// The place in the store of the dictionary with our picture, that dictionary, and its pointer.
    slot: usize,
    dict: usize,
    from: usize,
}

static SWAPS: Mutex<[Option<Swap>; 2]> = Mutex::new([None; 2]);
static ROUND: AtomicU64 = AtomicU64::new(0);

fn ptr(at: usize) -> usize {
    mem::u64(at).unwrap_or(0) as usize
}

/// A dictionary's (names, pictures, count).
fn dictionary(at: usize) -> Option<(usize, usize, usize)> {
    let mut d = [0u8; 0x40];
    if at & 7 != 0 || !mem::bytes(at, &mut d) {
        return None;
    }
    let long = |i: usize| u64::from_le_bytes(d[i..i + 8].try_into().unwrap()) as usize;
    let short = |i: usize| u16::from_le_bytes([d[i], d[i + 1]]) as usize;
    (short(0x28) == short(0x38) && short(0x28) > 0).then(|| (long(0x20), long(0x30), short(0x28)))
}

/// Where the dictionary points to the picture of this name.
fn cell(dict: (usize, usize, usize), name: u32) -> Option<usize> {
    let mut names = vec![0u8; dict.2 * 4];
    if !mem::bytes(dict.0, &mut names) {
        return None;
    }
    let i = names.chunks_exact(4).position(|n| n == name.to_le_bytes())?;
    Some(dict.1 + 8 * i)
}

fn put(cell: usize, old: usize, new: usize) -> bool {
    // SAFETY: an aligned pointer in committed, writable memory (just checked), changed only if it
    // still is what was read.
    names::writable(cell, 8)
        && unsafe { AtomicUsize::from_ptr(cell as *mut usize) }.compare_exchange(old, new, std::sync::atomic::Ordering::AcqRel, Relaxed).is_ok()
}

/// From the settings thread, every 30 ms: puts back at once, looks every two seconds.
pub fn tick(base: usize) {
    let Ok(mut swaps) = SWAPS.lock() else { return };
    let on = base != 0 && names::on();
    for s in swaps.iter_mut() {
        if let Some(w) = *s {
            if !on || ptr(w.slot) != w.dict || ptr(w.from) != w.ours || ptr(w.cell) != w.ours {
                let back = put(w.cell, w.ours, w.stock);
                *s = None;
                crate::log(if back { "icons: the game's own L is back" } else { "icons: the game's icons have changed" });
            }
        }
    }
    if !on || swaps.iter().all(Option::is_some) || ROUND.fetch_add(1, Relaxed) % 66 != 0 {
        return;
    }
    if ptr(base + STORE) != base + STORE_VTABLE {
        return;
    }
    let (slots, count) = (ptr(base + SLOTS), mem::u32(base + SLOT_COUNT).unwrap_or(0) as usize);
    let mut table = vec![0u8; if count <= 0x1_0000 { count * 8 } else { 0 }];
    if !mem::bytes(slots, &mut table) {
        return;
    }
    let mut blips = None;
    let mut ours = [None; 2];
    for (i, p) in table.chunks_exact(8).enumerate() {
        let at = u64::from_le_bytes(p.try_into().unwrap()) as usize;
        let Some(dict) = dictionary(at) else { continue };
        if dict.2 == 1 {
            let name = mem::u32(dict.0);
            for (o, (_, n)) in ours.iter_mut().zip(ICONS) {
                if name == Some(n) {
                    *o = Some((slots + 8 * i, at, dict.1));
                }
            }
        } else if dict.2 > 1000 && blips.is_none() && ICONS.iter().all(|(n, _)| cell(dict, *n).is_some()) {
            blips = Some(dict);
        }
    }
    let Some(blips) = blips else { return };
    for ((s, o), (name, _)) in swaps.iter_mut().zip(ours).zip(ICONS) {
        let (None, Some((slot, dict, from)), Some(cell)) = (*s, o, cell(blips, name)) else { continue };
        let (stock, picture) = (ptr(cell), ptr(from));
        if stock != 0 && picture != 0 && stock != picture && put(cell, stock, picture) {
            *s = Some(Swap { cell, stock, ours: picture, slot, dict, from });
            crate::log("icons: an L in the phone is now an M");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows_sys::Win32::System::Memory::{VirtualAlloc, MEM_COMMIT, MEM_RESERVE, PAGE_READWRITE};

    fn dict(names: Vec<u32>, pictures: Vec<usize>) -> (usize, usize) {
        let n = names.len() as u64 * 0x1_0001;
        let pictures = pictures.leak();
        let cells = pictures.as_mut_ptr() as usize;
        let d: &'static mut [u64] = vec![0, 0, 0, 1, names.leak().as_ptr() as u64, n, cells as u64, n].leak();
        (d.as_ptr() as usize, cells)
    }

    #[test]
    fn the_l_changes_and_goes_back() {
        assert_eq!(joaat(b"BLIP_AMBIENT_LUCIA".to_ascii_lowercase().as_slice()), 0xd5c8_a0cc);
        // SAFETY: memory of the test's own, laid out as the game's image has the store.
        let set = |at: usize, v: usize| unsafe { *(at as *mut usize) = v };
        let base = unsafe { VirtualAlloc(std::ptr::null(), 0x0ab4_4000, MEM_RESERVE | MEM_COMMIT, PAGE_READWRITE) } as usize;
        assert_ne!(base, 0);
        let mut names: Vec<u32> = (1..1200).collect();
        names[700] = ICONS[0].0;
        names[800] = ICONS[1].0;
        let (blips, cells) = dict(names, (0..1199).map(|i| 0x1000 + i).collect());
        let (m, from) = dict(vec![ICONS[0].1], vec![0xAAAA]);
        let slots = vec![0usize, 0x1_2345, blips, m, 0].leak();
        set(base + STORE, base + STORE_VTABLE);
        set(base + SLOTS, slots.as_ptr() as usize);
        set(base + SLOT_COUNT, 5);
        let l = || ptr(cells + 8 * 700);
        let turns = || (0..70).for_each(|_| tick(base));
        crate::settings::set_for_test(true);
        turns();
        assert_eq!(l(), 0xAAAA);
        assert_eq!(ptr(cells + 8 * 800), 0x1000 + 800); // no picture for this one: left alone
        assert_eq!(ptr(cells + 8 * 699), 0x1000 + 699);
        // VISE uploads the picture anew
        set(from, 0xBBBB);
        tick(base);
        assert_ne!(l(), 0xAAAA);
        turns();
        assert_eq!(l(), 0xBBBB);
        // VISE lets go of it
        set(slots.as_ptr() as usize + 24, 0);
        tick(base);
        assert_eq!(l(), 0x1000 + 700);
        turns();
        assert_eq!(l(), 0x1000 + 700);
        // back, then the mod is turned off
        set(slots.as_ptr() as usize + 24, m);
        turns();
        assert_eq!(l(), 0xBBBB);
        crate::settings::set_for_test(false);
        tick(base);
        assert_eq!(l(), 0x1000 + 700);
        // another game's layout
        crate::settings::set_for_test(true);
        set(base + STORE, 1);
        turns();
        assert_eq!(l(), 0x1000 + 700);
    }
}
