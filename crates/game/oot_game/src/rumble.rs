//! The Rumble Pak (`z_rumble.c`, `sys_rumble.c`): actors and Player ask for a rumble of a strength that
//! falls off with distance; the manager plays the strongest request every retrace.
//!
//! The console's pak is only on or off, so a strength is how often it's on: each retrace adds the
//! strength to an accumulator (a `u8`), and the motor runs on the retraces where that overflows. A
//! pad with a motor of varying strength can take [`RumbleMgr::strength`] instead, which is the same
//! on average.
//!
//! The C updates it on the pad manager's thread; here [`RumbleMgr::update`] runs three times at the
//! end of each game frame (`R_UPDATE_RATE` 3).

pub const RUMBLE_MAX_REQUESTS: usize = 0x40;

/// `RumbleState`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum State {
    #[default]
    Reset,
    Running,
    Clear,
}

/// `RumbleMgr`, for controller 1 (the only one the C rumbles).
#[derive(Debug, Clone, PartialEq)]
pub struct RumbleMgr {
    /// `rumbleEnable[0]`: the motor, for the last retrace.
    pub rumble_enable: bool,
    pub req_accumulators: [u8; RUMBLE_MAX_REQUESTS],
    pub req_decrease_rates: [u8; RUMBLE_MAX_REQUESTS],
    pub req_durations: [u8; RUMBLE_MAX_REQUESTS],
    pub req_strengths: [u8; RUMBLE_MAX_REQUESTS],
    /// `updateEnabled`: off while the game is paused.
    pub update_enabled: bool,
    pub state: State,
    pub on_timer: u16,
    pub off_timer: u16,
    pub override_strength: u8,
    pub override_duration: u8,
    pub override_decrease_rate: u8,
    pub override_accumulator: u8,
    /// `gPadMgr.pakType[0] == CONT_PAK_RUMBLE`: the pad in use has a motor (the host sets it).
    pub has_pak: bool,
    /// The strength playing after the last retrace, for a motor of varying strength.
    strength: u8,
}

impl Default for RumbleMgr {
    /// `RumbleMgr_Init`.
    fn default() -> Self {
        RumbleMgr {
            rumble_enable: false,
            req_accumulators: [0; RUMBLE_MAX_REQUESTS],
            req_decrease_rates: [0; RUMBLE_MAX_REQUESTS],
            req_durations: [0; RUMBLE_MAX_REQUESTS],
            req_strengths: [0; RUMBLE_MAX_REQUESTS],
            update_enabled: true,
            state: State::Reset,
            on_timer: 0,
            off_timer: 0,
            override_strength: 0,
            override_duration: 0,
            override_decrease_rate: 0,
            override_accumulator: 0,
            has_pak: false,
            strength: 0,
        }
    }
}

/// The strength at the player: a linear fall to 0 at 1000 (less for a weaker source). `None` when the
/// C drops the request before it looks for a slot.
fn strength_at(dist_sq: f32, source_strength: u8, decrease_rate: u8) -> Option<i32> {
    let dist = if dist_sq > 1000.0 * 1000.0 { 1000 } else { dist_sq.sqrt() as i32 };
    (dist < 1000 && source_strength != 0 && decrease_rate != 0).then(|| source_strength as i32 - (dist * 255) / 1000)
}

impl RumbleMgr {
    /// `Rumble_Request`: `source_strength` at no distance, held for `duration` retraces, then less by
    /// `decrease_rate` every retrace. With no slot free it's dropped.
    pub fn request(&mut self, dist_sq: f32, source_strength: u8, duration: u8, decrease_rate: u8) {
        let Some(strength) = strength_at(dist_sq, source_strength, decrease_rate) else { return };
        if let Some(i) = self.req_strengths.iter().position(|&s| s == 0)
            && strength > 0
        {
            self.req_strengths[i] = strength as u8;
            self.req_durations[i] = duration;
            self.req_decrease_rates[i] = decrease_rate;
        }
    }

    /// `Rumble_Override`: played over every request.
    pub fn set_override(&mut self, dist_sq: f32, source_strength: u8, duration: u8, decrease_rate: u8) {
        if let Some(strength) = strength_at(dist_sq, source_strength, decrease_rate).filter(|&s| s > 0) {
            self.override_strength = strength as u8;
            self.override_duration = duration;
            self.override_decrease_rate = decrease_rate;
        }
    }

    /// `Rumble_Reset`.
    pub fn reset(&mut self) {
        self.state = State::Reset;
    }

    /// `Rumble_ClearRequests`: nothing rumbles until the next reset.
    pub fn clear_requests(&mut self) {
        self.state = State::Clear;
    }

    /// The strength playing, 0 to 255.
    pub fn strength(&self) -> u8 {
        self.strength
    }

    fn clear(&mut self) {
        self.req_accumulators.fill(0);
        self.req_decrease_rates.fill(0);
        self.req_durations.fill(0);
        self.req_strengths.fill(0);
        self.on_timer = 0;
        self.off_timer = 0;
        self.override_strength = 0;
        self.override_duration = 0;
        self.override_decrease_rate = 0;
        self.override_accumulator = 0;
    }

    /// `RumbleMgr_Update`: one retrace.
    pub fn update(&mut self) {
        self.rumble_enable = false;
        self.strength = 0;
        if !self.update_enabled {
            return;
        }
        if self.state == State::Reset {
            self.clear();
            self.state = State::Running;
        }
        if self.state == State::Clear {
            self.clear();
            return;
        }
        let mut strongest: Option<usize> = None;
        for i in 0..RUMBLE_MAX_REQUESTS {
            if self.req_strengths[i] == 0 {
                continue;
            }
            if self.req_durations[i] > 0 {
                self.req_durations[i] -= 1;
            } else {
                self.req_strengths[i] = self.req_strengths[i].saturating_sub(self.req_decrease_rates[i]);
            }
            let (sum, overflow) = self.req_accumulators[i].overflowing_add(self.req_strengths[i]);
            self.req_accumulators[i] = sum;
            if strongest.is_none_or(|s| self.req_strengths[i] > self.req_strengths[s]) {
                strongest = Some(i);
                self.rumble_enable = overflow;
            }
        }
        if self.override_strength != 0 {
            if self.override_duration > 0 {
                self.override_duration -= 1;
            } else {
                self.override_strength = self.override_strength.saturating_sub(self.override_decrease_rate);
            }
            let (sum, overflow) = self.override_accumulator.overflowing_add(self.override_strength);
            self.override_accumulator = sum;
            self.rumble_enable = overflow;
        }
        self.strength = if self.override_strength != 0 { self.override_strength } else { strongest.map_or(0, |i| self.req_strengths[i]) };
        if self.strength == 0 {
            self.off_timer += 1;
            if self.off_timer > 5 {
                self.on_timer = 0;
                self.off_timer = 5;
            }
        } else {
            self.off_timer = 0;
            self.on_timer += 1;
            // Two minutes of it without a break: off.
            if self.on_timer > 7200 {
                self.state = State::Clear;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_request_weakens_with_distance_and_then_fades() {
        let mut r = RumbleMgr::default();
        r.update();
        // 500 away: 255 - 500 * 255 / 1000 = 128.
        r.request(500.0 * 500.0, 255, 2, 100);
        assert_eq!(r.req_strengths[0], 128);
        let mut seen = Vec::new();
        for _ in 0..5 {
            r.update();
            seen.push((r.strength(), r.rumble_enable));
        }
        // Held for two retraces, on when 128 + 128 overflows; then 28 and 0.
        assert_eq!(seen, [(128, false), (128, true), (28, false), (0, false), (0, false)]);
        // 1000 and more, or too weak for the distance: nothing.
        r.request(1000.0 * 1000.0, 255, 20, 10);
        r.request(500.0 * 500.0, 120, 20, 10);
        assert_eq!(r.req_strengths, [0; RUMBLE_MAX_REQUESTS]);
    }

    #[test]
    fn an_override_plays_over_the_strongest() {
        let mut r = RumbleMgr::default();
        r.update();
        r.request(0.0, 255, 20, 10);
        r.set_override(0.0, 100, 1, 100);
        r.update();
        assert_eq!(r.strength(), 100);
        r.update();
        assert_eq!(r.strength(), 255);
        r.update_enabled = false;
        r.update();
        assert_eq!((r.strength(), r.rumble_enable), (0, false));
        r.update_enabled = true;
        r.clear_requests();
        r.update();
        assert_eq!((r.strength(), r.state), (0, State::Clear));
    }
}
