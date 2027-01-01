# Mandy Love for Larp More Better

Play as Mandy in place of Lucia on **Larp More Better 0.9.x**, in gameplay, missions and cutscenes. The phone, the map and other game texts call her Mandy too.

This is an unofficial fork of [Mandy Love](https://github.com/Cosatal/Mandy-love) by Cosatal, which is itself built from the [Protagonist Swap Mod](https://github.com/Sweet-Victory/protagonist-swap-mod) by Sweet-Victory. Please report problems with this version here, not to them.

## Why this version exists

Larp More Better 0.9.x builds the game into a larger program than other runners do. The original mod checks that size, does not recognise it, and stays off. Its log ends with `game NOT found within five minutes`. This version accepts the larger size.

## What you need

- The Xbox version of the game, **1.0.2.1**. No game files are included.
- **Larp More Better 0.9.x**. Played on 0.9.1 with an NVIDIA RTX 4070, using the files in this repository.
- **[VISE](https://github.com/letilav0/VISE)** installed in it. Tested with VISE 1.2.2.

## Install

1. Back up your saves: copy `data\<your id>\saves` from the Larp More Better folder.
2. Close the game and the launcher.
3. Copy `mod\mandy-love.asi` into the `plugins` folder next to `larp.exe`. Replace the original Mandy Love if it is there.
4. For the "M" icons, copy `mandy_icons.luau` and the `mandy_icons` folder from `icons` into the `scripts` folder next to `larp.exe`.
5. For the phone avatar (optional), copy `optional-avatar\mandy_avatar.dgtex` into `mods\textures` next to `larp.exe`. Create the folder if it is not there.
6. Start the game and load your save. Lucia is now Mandy.
7. Save to a new slot, then load that save once. The wardrobe, shops and barber then work on her.

If you use a mod manager, skip its updates for Mandy Love. They would put the original back.

Do not use this together with the full Protagonist Swap Mod, The Vicky Mod or Menyoo's "Wear Appearance Mode". They change the same things.

## Tequila (test version 3)

Use `tequila-test\mandy-love.asi` on the [Tequila](https://github.com/recompdev/tequila) runner, not the file in `mod`: that one may refuse to start there. It takes any image size from `0x0B06D000` up and then checks the game's code itself.

**Nobody has confirmed the whole mod on Tequila yet.** On Tequila 1.1.0 Native, one player's test 2 loaded but never started. Test 3 also starts when another mod has changed the same game code first, and if it cannot start, its log says why after 15 seconds. Back up your saves first.

1. Install [VISE 1.2.5 or newer](https://github.com/letilav0/VISE/releases). With 1.2.2, which the switch in Tequila's launcher may install, the "M" icons do not work on Native ([reason](https://github.com/letilav0/VISE/issues/670)).
2. Close the game and the launcher. Delete every other copy of Mandy Love, and the Protagonist Swap Mod, from `mods`, `plugins`, `native\mods` and `native\plugins`.
3. Do this in the folder with `tequila.exe` **and again in its `native` folder**. Create folders that are missing.
   - `tequila-test\mandy-love.asi` goes into `plugins`.
   - `mandy_icons.luau` and the `mandy_icons` folder, from `icons`, go into `scripts`.
   - `optional-avatar\mandy_avatar.dgtex` goes into `mods\textures`.
4. Start the game and load your save. `protagonist-swap.log` says `5 hooks placed` once the mod runs.

VISE can run from either folder, and it only loads the plugins and scripts beside the copy that runs. Two copies do no harm: only one of them starts.

To say how it went, open an issue with your Tequila and VISE versions, Native or Classic, and these files from the folder with `tequila.exe` and from `native`:

- `plugins\protagonist-swap.log`. If neither folder has one, VISE did not load the mod.
- `vise.log`.

## In the game

- **`=`** switches to the next of Mandy's nine outfits.
- Texts that say Lucia say Mandy. Her social media handle stays as it is.
- With the icons installed, the "L" on her vehicles and markers is an "M", on the map and in the Scooter Bros app. They change a few seconds after a save loads.
- With the avatar installed, her cartoon picture in the phone is Mandy's.
- Clothes from the wardrobe and shops go on Mandy, and so do the outfits the story gives Lucia.

## Settings

The mod writes `protagonist-swap.ini` next to its own file and rereads it every second.

| Line | What it does |
|---|---|
| `mod = on` | `off` turns Lucia back into herself |
| `lucia_look = 0` | Mandy's own outfit, `0` to `8` |
| `wardrobe = on` | `off` keeps her in the outfit above |
| `lucia_clothes = on` | `off` uses Mandy's outfit in place of Lucia's story outfits |
| `names = on` | `off` keeps the name Lucia and the "L" icons, from the next start of the game |
| `swap_places = on` | `off` can show Mandy twice in her own scenes |

The avatar does not follow these settings. Delete `mandy_avatar.dgtex` and restart the game to get Lucia's back.

## Removing it

A save made as Mandy keeps her clothes on Lucia, so do this before deleting the file:

1. Set `mod = off` in `protagonist-swap.ini`.
2. Save, then load that save once.
3. Play as Lucia and as Jason once each, save again and quit.
4. Delete `mandy-love.asi` and `protagonist-swap.ini` from `plugins`, `mandy_icons.luau` and the `mandy_icons` folder from `scripts`, and `mandy_avatar.dgtex` from `mods\textures`.

## Changes from the original

- Accepts the Larp More Better 0.9.x image size (`0x0B545000`).
- `=` switches outfits. The undress switch and the base skin look are removed.
- The game's texts say Mandy in place of Lucia. They are changed in memory only.
- "M" icons in place of "L", through a VISE script. No game file is changed.
- An optional phone avatar.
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

The code is GPL-3.0-or-later, see `LICENSE`. The complete source is in `source`.

The icons and the avatar are edited from or modelled on Rockstar Games' own art. They are not covered by that licence, and the rights to the original art stay with Rockstar Games. This is a fan project, not affiliated with or endorsed by Rockstar Games or Take-Two.

- [Mandy Love](https://github.com/Cosatal/Mandy-love) by Cosatal and its contributors.
- [Protagonist Swap Mod](https://github.com/Sweet-Victory/protagonist-swap-mod) by Sweet-Victory.
- Hook mechanism from Darner, by TrustNo1 and Darner's contributors.
- Model keys from Menyoo DX12's names.json (MIT).
- Item tables from KLVS and Z-ROX, see `source\NOTICE-Z-ROX.md`.
- Clothing method from the [Modmee Character Editor](https://github.com/Modmee/modmee-character-editor) (GPL-3.0).

The Larp More Better changes were made with help from Claude.
