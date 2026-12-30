# Mandy Love for Larp More Better

Play as Mandy in place of Lucia on **Larp More Better 0.9.x**, in gameplay, missions and cutscenes.

This is an unofficial fork of [Mandy Love](https://github.com/Cosatal/Mandy-love) by Cosatal, which is itself built from the [Protagonist Swap Mod](https://github.com/Sweet-Victory/protagonist-swap-mod) by Sweet-Victory. Please report problems with this version here, not to them.

## Why this version exists

Larp More Better 0.9.x builds the game into a larger program than other runners do. The original mod checks that size, does not recognise it, and stays off. Its log ends with `game NOT found within five minutes`. This version accepts the larger size.

## What you need

- The Xbox version of the game, **1.0.2.1**. No game files are included.
- **Larp More Better 0.9.x**. Played on 0.9.1 with an NVIDIA RTX 4070, using an earlier build of this same source. The file in `mod` is a clean rebuild that has passed a load and hook test but has not been played yet.
- **[VISE](https://github.com/letilav0/VISE)** installed in it. Tested with VISE 1.2.2.

## Install

1. Back up your saves: copy `data\<your id>\saves` from the Larp More Better folder.
2. Close the game and the launcher.
3. Copy `mod\mandy-love.asi` into the `plugins` folder next to `larp.exe`. Replace the original Mandy Love if it is there.
4. Start the game and load your save. Lucia is now Mandy.
5. Save to a new slot, then load that save once. The wardrobe, shops and barber then work on her.

If you use a mod manager, skip its updates for Mandy Love. They would put the original back.

Do not use this together with the full Protagonist Swap Mod, The Vicky Mod or Menyoo's "Wear Appearance Mode". They change the same things.

## In the game

- **`=`** switches to the next of Mandy's nine outfits.
- Clothes from the wardrobe and shops go on Mandy, and so do the outfits the story gives Lucia.

## Settings

The mod writes `protagonist-swap.ini` next to its own file and rereads it every second.

| Line | What it does |
|---|---|
| `mod = on` | `off` turns Lucia back into herself |
| `lucia_look = 0` | Mandy's own outfit, `0` to `8` |
| `wardrobe = on` | `off` keeps her in the outfit above |
| `lucia_clothes = on` | `off` uses Mandy's outfit in place of Lucia's story outfits |
| `swap_places = on` | `off` can show Mandy twice in her own scenes |

## Removing it

A save made as Mandy keeps her clothes on Lucia, so do this before deleting the file:

1. Set `mod = off` in `protagonist-swap.ini`.
2. Save, then load that save once.
3. Play as Lucia and as Jason once each, save again and quit.
4. Delete `mandy-love.asi` and `protagonist-swap.ini`.

## Changes from the original

- Accepts the Larp More Better 0.9.x image size (`0x0B545000`).
- `=` switches outfits. The undress switch and the base skin look are removed.
- Built as a VISE plugin only, not as `winmm.dll`.

## If it does not work

Open an issue and attach `plugins\protagonist-swap.log`. A good start says `game found at ...` and `5 hooks placed`.

## Build

```
cd source
cargo build --release
```

Rename `target\release\protagonist_swap.dll` to `mandy-love.asi`. The released file was built with the `x86_64-pc-windows-gnu` toolchain, which also needs `as.exe` and `dlltool.exe` from binutils on the PATH.

## Credits and licence

GPL-3.0-or-later, see `LICENSE`. The complete source is in `source`.

- [Mandy Love](https://github.com/Cosatal/Mandy-love) by Cosatal and its contributors.
- [Protagonist Swap Mod](https://github.com/Sweet-Victory/protagonist-swap-mod) by Sweet-Victory.
- Hook mechanism from Darner, by TrustNo1 and Darner's contributors.
- Model keys from Menyoo DX12's names.json (MIT).
- Item tables from KLVS and Z-ROX, see `source\NOTICE-Z-ROX.md`.
- Clothing method from the [Modmee Character Editor](https://github.com/Modmee/modmee-character-editor) (GPL-3.0).

The Larp More Better changes were made with help from Claude.
