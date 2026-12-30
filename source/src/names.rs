//! "Names": while Lucia plays as Mandy, the game's loaded texts say Mandy where they say Lucia.
//!
//! No code is hooked for this and no pointer is changed (VISE checks both): the five letters are
//! overwritten in the text's own memory, which has room as both names have five. The hook this
//! runs from comes only about once a second, so a thread of the mod's looks for the texts (it only
//! reads, and its reads fail instead of faulting), walking the tables as the game's own lookup
//! does; the hook, on the game's thread and under the lock the lookup takes, checks each text found
//! again and changes it. Nothing on disk changes: the texts are the game's again at the next start.

use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::sync::Mutex;
use std::time::Duration;

use windows_sys::Win32::System::Memory::{
    VirtualQuery, MEMORY_BASIC_INFORMATION, MEM_COMMIT, PAGE_EXECUTE_READWRITE, PAGE_READWRITE,
};

use crate::{hook, mem, settings};

const TEXT_LOCK: usize = 0x0ab4_44b8;
const LOCK: usize = 0x0000_4b40;
const UNLOCK: usize = 0x04d9_dab0;
/// "Does this label exist": names the lock and calls both routines, so it tells whether they are
/// where this build of the game has them.
const EXISTS: usize = 0x01cd_5270;
const EXISTS_START: [u8; 19] = [0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x30, 0x48, 0x8D, 0x3D, 0x3A, 0xF2, 0xE6, 0x08, 0x89, 0xCE, 0x48, 0x89, 0xF9];
/// A text entry: this vtable, then the pointer to its words.
const ENTRY_VTABLE: usize = 0x0650_1a20;
const GET_WORDS: usize = 0x0375_6770;

const TABLES: usize = 0x0ab4_4480;
const ORDER_COUNT: usize = 0x0ab4_449c;
const ORDER: usize = 0x0ab4_44a0;
/// The pool the tables' blocks live in.
const POOL_FIRST: usize = 0x0ab4_4388;
const POOL_ITEMS: usize = 0x0ab4_43b8;
const POOL_STRIDE: usize = 0x0ab4_43c0;
const POOL_SIZE: usize = 0x0ab4_43c4;
const POOL_USED: usize = 0x0ab4_43e0;

/// A block's map: groups of 16 control bytes and 16 slots (hash, entry).
const GROUP: usize = 0x110;
const LONGEST: usize = 16 * 1024;

static READY: AtomicUsize = AtomicUsize::new(0); // 0 not checked, 1 yes, 2 no
static CHANGED: AtomicUsize = AtomicUsize::new(0);
/// Text entries that say the name, for the hook to change.
static FOUND: Mutex<Vec<usize>> = Mutex::new(Vec::new());

#[derive(Clone, Copy, PartialEq)]
struct Block {
    object: usize,
    groups: usize,
    count: usize,
}

/// Overwrites the name in one text; how many times. Left alone: a name inside a longer word or an
/// identifier, and anything in <...> or ~...~ (the game's formatting).
fn rename(text: &mut [u8]) -> usize {
    let word = |b: Option<&u8>| b.is_some_and(|b| b.is_ascii_alphanumeric() || *b == b'_' || *b >= 0x80);
    let (mut i, mut n) = (0, 0);
    while i < text.len() {
        let end = match text[i] {
            b'<' => Some(b'>'),
            b'~' => Some(b'~'),
            _ => None,
        };
        if let Some(end) = end {
            let close = text[i + 1..].iter().take(256).position(|b| *b == end || (end == b'~' && *b == b' '));
            if let Some(k) = close.filter(|k| text[i + 1 + k] == end) {
                i += k + 2;
                continue;
            }
        }
        let new: Option<&[u8; 5]> = match text.get(i..i + 5) {
            Some(b"Lucia") => Some(b"Mandy"),
            Some(b"LUCIA") => Some(b"MANDY"),
            _ => None,
        };
        if let Some(new) = new {
            if !(i > 0 && word(text.get(i - 1))) && !word(text.get(i + 5)) {
                text[i..i + 5].copy_from_slice(new);
                n += 1;
            }
            i += 5;
        } else {
            i += 1;
        }
    }
    n
}

pub fn writable(at: usize, len: usize) -> bool {
    let mut info: MEMORY_BASIC_INFORMATION = unsafe { std::mem::zeroed() };
    // SAFETY: a query of our own address space.
    let known = unsafe { VirtualQuery(at as _, &mut info, std::mem::size_of::<MEMORY_BASIC_INFORMATION>()) } != 0;
    known
        && info.State == MEM_COMMIT
        && matches!(info.Protect & 0xff, PAGE_READWRITE | PAGE_EXECUTE_READWRITE)
        && at + len <= info.BaseAddress as usize + info.RegionSize
}

fn ready(base: usize) -> bool {
    match READY.load(Relaxed) {
        1 => return true,
        2 => return false,
        _ => {}
    }
    let mut start = [0u8; 19];
    let call = |at: usize, to: usize| {
        let mut b = [0u8; 5];
        mem::bytes(base + at, &mut b) && hook::is_call_to(&b, base + at, base + to)
    };
    let ok = mem::bytes(base + EXISTS, &mut start)
        && start == EXISTS_START
        && call(EXISTS + 0x13, LOCK)
        && call(EXISTS + 0x3d, UNLOCK)
        && mem::u64(base + ENTRY_VTABLE + 8) == Some((base + GET_WORDS) as u64);
    READY.store(if ok { 1 } else { 2 }, Relaxed);
    if ok {
        std::thread::spawn(move || look(base));
    }
    crate::log(if ok { "names: on, texts that say Lucia will say Mandy" } else { "names: the game's texts are not as this build has them: left alone" });
    ok
}

fn ptr(at: usize) -> usize {
    mem::u64(at).unwrap_or(0) as usize
}

/// `n` items of 8 bytes, or none if they cannot be read.
fn pairs(at: usize, n: usize) -> Vec<[u8; 8]> {
    let mut b = vec![[0u8; 8]; if n <= 0x1_0000 { n } else { 0 }];
    if !mem::bytes(at, b.as_flattened_mut()) {
        b.clear();
    }
    b
}
fn second(pair: &[u8; 8]) -> u32 {
    u32::from_le_bytes([pair[4], pair[5], pair[6], pair[7]])
}

fn block(object: usize) -> Option<Block> {
    let map = ptr(object);
    let block = Block { object, groups: ptr(map + 8), count: mem::u32(map)? as usize };
    (block.groups != 0 && block.count.is_power_of_two() && block.count <= 0x10_0000).then_some(block)
}

/// The blocks of every loaded table, as the lookup finds them.
fn blocks(base: usize) -> Vec<Block> {
    let mut out: Vec<Block> = Vec::new();
    let number = |at: usize| mem::u32(base + at).unwrap_or(0);
    let (tables, items, used) = (ptr(base + TABLES), ptr(base + POOL_ITEMS), ptr(base + POOL_USED));
    let (first, stride, size) = (number(POOL_FIRST), number(POOL_STRIDE) as usize, number(POOL_SIZE) as usize);
    for o in pairs(ptr(base + ORDER), number(ORDER_COUNT) as usize) {
        let table = ptr(tables + 8 * second(&o) as usize);
        for id in pairs(ptr(table + 8), mem::u32(table + 4).unwrap_or(0) as usize) {
            let id = second(&id);
            let slot = (id.wrapping_sub(first) & 0x3f_ffff) as usize;
            if id & 0xfff_ffff == 0xfff_ffff || slot >= size || mem::u8(used + (slot >> 3)).unwrap_or(0) >> (slot & 7) & 1 == 0 {
                continue;
            }
            if let Some(b) = block(ptr(items + slot * stride)).filter(|b| !out.contains(b)) {
                out.push(b);
            }
        }
    }
    out
}

/// A text without its closing zero; none if unreadable, too long, or without a capital L.
fn words(at: usize) -> Option<Vec<u8>> {
    let mut text = Vec::new();
    while text.len() < LONGEST {
        let from = at + text.len();
        // Never over the end of a page: the next one may not be there.
        let mut part = [0u8; 256];
        let n = part.len().min(0x1000 - (from & 0xfff));
        if !mem::bytes(from, &mut part[..n]) {
            return None;
        }
        let end = part[..n].iter().position(|b| *b == 0);
        text.extend_from_slice(&part[..end.unwrap_or(n)]);
        if end.is_some() {
            return text.contains(&b'L').then_some(text);
        }
    }
    None
}

fn u64_in(b: &[u8], i: usize) -> usize {
    b[i..i + 8].iter().rev().fold(0, |v, x| v << 8 | *x as usize)
}

/// Where an entry's text is, the text with the name changed, and how many times; none if there
/// is nothing to change.
fn renamed(base: usize, entry: usize) -> Option<(usize, Vec<u8>, usize)> {
    let mut e = [0u8; 16];
    if !mem::bytes(entry, &mut e) || u64_in(&e, 0) != base + ENTRY_VTABLE {
        return None;
    }
    let at = u64_in(&e, 8);
    let mut text = words(at)?;
    let n = rename(&mut text);
    (n > 0 && writable(at, text.len())).then_some((at, text, n))
}

/// The entries of a block that say the name.
fn find(base: usize, block: &Block, out: &mut Vec<usize>) {
    for i in 0..block.count {
        let mut g = [0u8; GROUP];
        if !mem::bytes(block.groups + i * GROUP, &mut g) {
            return;
        }
        out.extend((0..16).filter(|j| g[*j] & 0x80 == 0).map(|j| u64_in(&g, 0x18 + 16 * j)).filter(|e| renamed(base, *e).is_some()));
    }
}

pub fn on() -> bool {
    settings::names() && !settings::restore() && settings::character(0).key != 0
}

/// The thread: new blocks every two seconds, all of them again every twenty (a block can be loaded
/// anew where it was).
fn look(base: usize) {
    let mut seen: Vec<Block> = Vec::new();
    for round in 0u32.. {
        if on() {
            let now = blocks(base);
            seen.retain(|b| round % 10 != 0 && now.contains(b));
            let mut found = Vec::new();
            for b in now {
                if !seen.contains(&b) {
                    find(base, &b, &mut found);
                    seen.push(b);
                }
            }
            if !found.is_empty() {
                if let Ok(mut f) = FOUND.lock() {
                    *f = found;
                }
            }
        }
        std::thread::sleep(Duration::from_secs(2));
    }
}

/// From the hook, on the game's own thread.
pub fn tick(base: usize) {
    if !on() || !ready(base) {
        return;
    }
    let Ok(mut found) = FOUND.try_lock() else { return };
    let found = std::mem::take(&mut *found);
    if found.is_empty() {
        return;
    }
    // SAFETY: the game's own lock around its tables, taken and given back as its lookup does.
    let (lock, unlock): (unsafe extern "C" fn(usize), unsafe extern "C" fn(usize)) =
        unsafe { (std::mem::transmute(base + LOCK), std::mem::transmute(base + UNLOCK)) };
    let mut changed = 0;
    unsafe { lock(base + TEXT_LOCK) };
    for entry in found {
        if let Some((at, text, n)) = renamed(base, entry) {
            // SAFETY: committed, writable, and the text of an entry of the game's, of this length.
            unsafe { std::ptr::copy_nonoverlapping(text.as_ptr(), at as *mut u8, text.len()) };
            changed += n;
        }
    }
    unsafe { unlock(base + TEXT_LOCK) };
    if changed > 0 {
        let total = CHANGED.fetch_add(changed, Relaxed) + changed;
        crate::log(&format!("names: {changed} changed, {total} so far"));
    }
}

#[cfg(test)]
mod tests {
    fn now(s: &str) -> String {
        let mut b = s.as_bytes().to_vec();
        super::rename(&mut b);
        String::from_utf8(b).unwrap()
    }

    #[test]
    fn names_change_and_codes_do_not() {
        assert_eq!(now("Lucia"), "Mandy");
        assert_eq!(now("LUCIA CAMINOS"), "MANDY CAMINOS");
        assert_eq!(now("Call Lucia's phone, Lucia."), "Call Mandy's phone, Mandy.");
        assert_eq!(now("~g~Lucia~s~ is here"), "~g~Mandy~s~ is here");
        assert_eq!(now("<b>Lucia</b>"), "<b>Mandy</b>");
        for same in ["<img src='Lucia'>Hi", "~Lucia~", "Lucia_01", "PLAYER_LUCIA", "Luciana", "SantaLucia", "lucia", "Luc", "~", "<Luc", ""] {
            assert_eq!(now(same), same);
        }
        assert_eq!(now("~1 minute, Lucia ~ ok"), "~1 minute, Mandy ~ ok");
        assert_eq!(now("5 < 6, Lucia"), "5 < 6, Mandy");
    }
}
