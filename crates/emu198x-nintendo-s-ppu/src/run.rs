//! Many dots at a time, for a host that lets the PPU fall behind.
//!
//! No register can change while a run is under way, so each background can be
//! drawn a tile at a time instead of taking its turn at every dot. A run
//! leaves the chip exactly as the same number of ticks would.

use crate::background::{BgMode, Output, Pixel, TILES};
use crate::{DOT_CLOCKS, SPpu};

/// The most dots drawn at once.
const RUN: usize = 32;
/// The master clocks of a line's first pixel, and of the end of its last.
const FIRST_PIXEL: u32 = 56;
const LAST_PIXEL_END: u32 = 1080;

impl SPpu {
    /// Advance `dots` dots, as that many calls to [`Self::tick`] would.
    pub fn run(&mut self, dots: u32) {
        let mut left = dots;
        while left > 0 {
            left -= if let Some(idle) = self.idle_dots() {
                let dots = left.min(idle);
                self.counter.hcounter += (dots - 1) * DOT_CLOCKS;
                self.counter.tick(self.region, self.state.interlace);
                dots
            } else if self.can_draw_together() {
                let to_end = (LAST_PIXEL_END - self.counter.hcounter) / DOT_CLOCKS;
                let dots = left.min(to_end).min(RUN as u32);
                self.draw_dots(dots);
                dots
            } else {
                self.tick();
                1
            };
        }
    }

    /// Dots to the end of the line, if only the counters move until then.
    fn idle_dots(&self) -> Option<u32> {
        let h = self.counter.hcounter;
        let fetched = h > LAST_PIXEL_END && !self.fetch.active && self.fetch.wait == 0;
        (h > 0 && (self.counter.vcounter > 240 || fetched))
            .then(|| (self.counter.hperiod - h) / DOT_CLOCKS)
    }

    /// Whether the next dot can be drawn along with those after it.
    ///
    /// In hi-res each half of a dot has a pixel of its own. Otherwise, every
    /// background has to be no further along than this dot would normally
    /// put it. The tiles it reaches in the run are then fetched before they
    /// are drawn, so doing a run's fetches first changes nothing. Leaving
    /// hi-res mid-line can put a background further along.
    fn can_draw_together(&self) -> bool {
        let h = self.counter.hcounter;
        (1..=240).contains(&self.counter.vcounter)
            && (FIRST_PIXEL..LAST_PIXEL_END).contains(&h)
            && !self.hires()
            && self.bg.iter().all(|bg| {
                u32::from(bg.rendering_index) * 8 + u32::from(bg.pixel_counter)
                    <= (h - FIRST_PIXEL) / DOT_CLOCKS + 7
            })
    }

    /// Draw up to [`RUN`] dots of one line, none of them hi-res.
    fn draw_dots(&mut self, dots: u32) {
        let start = self.counter.hcounter;
        if start == FIRST_PIXEL {
            for id in 0..4 {
                self.bg_begin(id);
            }
        }
        for dot in 0..dots {
            let h = start + dot * DOT_CLOCKS;
            self.counter.hcounter = h;
            self.fetch_dot(h);
        }

        let mut layers = [[Output::default(); RUN]; 4];
        let mut shown = [false; 4];
        for id in 0..4 {
            let bg = &mut self.bg[id];
            bg.output.above.priority = 0;
            bg.output.below.priority = 0;
            shown[id] = bg.io.above_enable || bg.io.below_enable;
            let out = &mut layers[id][..dots as usize];
            // A mosaic of one dot starts a new block at every dot.
            let plain = self.mosaic.size == 1 && (start == FIRST_PIXEL || bg.mosaic.hcounter == 1);
            if plain && bg.io.mode != BgMode::Mode7 {
                bg.draw_tiles(out, shown[id]);
            } else {
                for (dot, out) in out.iter_mut().enumerate() {
                    self.counter.hcounter = start + dot as u32 * DOT_CLOCKS;
                    self.bg[id].output.above.priority = 0;
                    self.bg[id].output.below.priority = 0;
                    self.bg_run(id, false, false);
                    *out = self.bg[id].output;
                }
            }
        }

        let effects = self.window.io.effects();
        for dot in 0..dots as usize {
            for ((bg, layer), shown) in self.bg.iter_mut().zip(&layers).zip(shown) {
                if shown {
                    bg.output = layer[dot];
                }
            }
            self.obj_run();
            self.window_run(&effects);
            self.dac_run();
        }
        // Short of the line's end, so there is no line to step.
        self.counter.hcounter = start + dots * DOT_CLOCKS;
    }
}

impl crate::background::Background {
    /// Draw the next `out.len()` dots, outside hi-res and Mode 7 and with a
    /// mosaic of one dot. A layer on neither screen moves on without drawing.
    fn draw_tiles(&mut self, out: &mut [Output], shown: bool) {
        let mask = self.io.mode.color_mask();
        let mut output = self.output;
        let mut done = 0;
        while done < out.len() {
            let tile = &mut self.tiles[usize::from(self.rendering_index) % TILES];
            let dots = usize::from(8 - self.pixel_counter).min(out.len() - done);
            let planes = tile.data;
            let pixel = |dot: usize| {
                let bits = |plane: usize| (planes[plane] >> (2 * dot) & 3) << (2 * plane);
                let color = (bits(0) | bits(1) | bits(2) | bits(3)) as u8 & mask;
                Pixel {
                    priority: tile.priority,
                    palette: if color != 0 {
                        tile.palette.wrapping_add(color)
                    } else {
                        0
                    },
                    palette_group: tile.palette_group,
                }
            };
            if shown {
                for (dot, out) in out[done..done + dots].iter_mut().enumerate() {
                    let pixel = pixel(dot);
                    output.above.priority = 0;
                    output.below.priority = 0;
                    if pixel.palette != 0 {
                        if self.io.above_enable {
                            output.above = pixel;
                        }
                        if self.io.below_enable {
                            output.below = pixel;
                        }
                    }
                    *out = output;
                }
            }
            self.mosaic.pixel = pixel(dots - 1);
            tile.data = planes.map(|plane| (u32::from(plane) >> (2 * dots)) as u16);
            self.pixel_counter = (self.pixel_counter + dots as u8) & 7;
            if self.pixel_counter == 0 {
                self.rendering_index = (self.rendering_index + 1) & 127;
            }
            done += dots;
        }
        self.mosaic.hcounter = 1;
    }
}
