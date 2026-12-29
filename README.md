# nintendo-s-ppu

The Super Nintendo's picture processor pair, S-PPU1 (5C77) and S-PPU2
(5C78), as a Rust crate you can use on its own.

| Crate | Registry |
|---|---|
| [`emu198x-nintendo-s-ppu`](https://github.com/emu198x/nintendo-s-ppu/tree/main/crates/emu198x-nintendo-s-ppu) | [crates.io](https://crates.io/crates/emu198x-nintendo-s-ppu) |

Part of [Emu198x](https://emu198x.github.io/), a family of cycle-accurate
retro-computing emulators. The SNES machine uses it.

## What it models

The crate models the two chips as one, because the console never separates
them.

- **Backgrounds:** Modes 0 to 7, with offset-per-tile and the Mode 7 matrix
  maths.
- **Sprites:** 128 objects, with per-line evaluation and tile fetch.
- **Windows and colour math:** the two windows, and colour math between the
  main and sub screens.
- **Counters:** the H and V counters, with their latches and the external
  latch pin.
- **Memory:** VRAM, OAM and CGRAM, with accesses landing where the hardware
  would place them.
- **Output:** a 512 by 480 ARGB framebuffer, and the same pixels as the
  chip's own output word. Both NTSC and PAL, interlace and hi-res are
  covered.

The host calls `tick()` once per dot, which is four master clocks, or
`run(dots)` for many dots at once when it has nothing to do to the chip between
them. `run` draws faster and leaves the chip in the same state. Each tick
does the work the hardware does at that point in the line, so a register
written between ticks splits the line where it was written. The chip owns no
bus and makes no callbacks. The machine forwards the register reads and
writes and reads the counter and blanking outputs the 5A22 needs.

The status registers report PPU1 as version 1 and PPU2 as version 3. The
source does not say whether other revisions of either chip behave differently,
and I have not checked.

## Using it

```rust
use emu198x_nintendo_s_ppu::{Region, SPpu};

let mut ppu = SPpu::new(Region::Ntsc);
ppu.write(0x00, 0x0F); // INIDISP: screen on, full brightness

for _ in 0..341 {
    ppu.tick(); // one dot, four master clocks
}

let pixels: &[u32] = ppu.framebuffer();
```

The [API documentation](https://docs.rs/emu198x-nintendo-s-ppu) is on
docs.rs.

## How it is checked

The main check is a differential test against the accurate PPU in
[ares](https://github.com/ares-emulator/ares), an implementation and not a
measurement of hardware. The harness in
[`tests/oracle/`](https://github.com/emu198x/nintendo-s-ppu/tree/main/crates/emu198x-nintendo-s-ppu/tests/oracle)
compiles ares's own PPU source and runs scripted cases. Each case sets memory
and makes register accesses at given dots. The test compares every scripted
read, a hash of each frame, and a hash of each non-blank row of the last
frame. The ares output is stored in the repository.

| Area | Checked against |
|---|---|
| Modes 0 to 7, direct colour, mosaic, sprites and their sizes, interlace, windows and colour math, brightness, force blank, frame length and register ports | ares's accurate PPU, in 70 scripted cases. NTSC and PAL |
| Pins, ARGB output, direct accessors and snapshots | Unit tests in `src/tests.rs`, which name no source. The ares cases do not reach them |

No test here compares the crate with a recording from a real SNES.

## Known accuracy bugs

Every Emu198x chip shares one issue tracker, in the
[emulator's repository](https://github.com/emu198x/emu198x/issues?q=is%3Aissue%20is%3Aopen%20label%3Achip%3Anintendo-s-ppu),
where this chip's issues carry the `chip:nintendo-s-ppu` label. This list was
last checked against it on 10 December 2026.

No accuracy bugs are open against this chip.

## Uncertainties

These are places where I don't know that the crate is right.

- **Mode 4 offset-per-tile.** ares and bsnes disagree. A vertical entry adds
  the BG3 word in bsnes. ares adds the unfetched vertical word, which is
  always zero. The crate follows bsnes. The test harness patches its copy of
  ares to match. I have no measurement from real hardware to say which is
  right.
- **A sprite fetch cut short by force blank.** Toggling force blank partway
  through the fetch makes ares skip the next line, because each skipped
  sprite costs 8 clocks in its model. The source says the hardware fetches in
  fixed slots and cannot overrun like that. The crate ends the fetch at the
  line's end and sets the overflow flags as a finished fetch would. This is
  the one place the source says it knowingly parts from ares.
- **Brightness 0 in the ARGB output.** The conversion is linear, except that
  brightness 0 is about a quarter of brightness 1 rather than black. The
  source says that is what ares measures.

## Not modelled

- **Random power-on contents.** Real hardware powers on with VRAM, CGRAM and
  most registers holding whatever the cells settled to. The crate starts
  them at zero, with the display force-blanked. The source says software
  that initialises the PPU, as every game does, cannot tell.
- **A gamma curve.** The ARGB conversion applies none.

## Reporting a difference from real hardware

Open an issue on
[emu198x/emu198x](https://github.com/emu198x/emu198x/issues/new/choose),
whether you use this crate on its own or inside the emulator. This
repository takes pull requests but not issues, so that every report is in
one place and nobody has to know which chip is at fault before filing.

The most useful reports name the console model and revision, include the
program or register sequence, and say what real hardware does and how you
know: a manual page, a recording, or a test ROM.

## Contributing

See the [contributing guide](https://github.com/emu198x/.github/blob/main/CONTRIBUTING.md).
A fix should cite the hardware source it follows and come with a test that
fails without it.

## Releases and licence

The crate is versioned on its own and bumps only when it changes; see the
[changelog](https://github.com/emu198x/nintendo-s-ppu/blob/main/crates/emu198x-nintendo-s-ppu/CHANGELOG.md).
Releases go through release-plz: merging its release pull request tags the
crate and publishes it.

Licensed GPL-2.0-or-later. The model follows the accurate PPU in ares, which
is ISC-licensed, by Near and the ares team.
