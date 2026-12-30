//! A storm over one part of a place: the nearer Link comes, the greyer and darker the picture, until the
//! sky turns, it rains and it thunders. The original's `En_Weather_Tag` (Lake Hylia's rain, the
//! graveyard's thunder) turns the sky, the light, the rain and the sound at a distance; this does that
//! the same way, and lets it come on by degrees. The loss of colour is the original's monochrome tint
//! (`gVisMonoColor`, `VisMono_Draw`), which it only has in cutscenes.

use std::sync::Arc;

use kit_project::{Kind, Prefab, Setting};
use kit_world::actor::{ACTOR_FLAG_DRAW_CULLING_DISABLED, ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor};
use kit_world::actor_ctx::{ACTORCAT_BG, ActorImpl};
use kit_world::env::{
    CHANGE_SKYBOX_REQUESTED, LIGHT_MODE_TIME, LIGHTNING_LAST, LIGHTNING_ON, PRECIP_RAIN_MAX, STORM_REQUEST_NONE, WEATHER_MODE_CLEAR, WEATHER_MODE_RAIN,
};
use kit_world::play::PlayState;
use kit_world::things::{Thing, ThingKind};

/// No actor of the original's.
const ID: i16 = 0x7E04;
/// How strong it is as the sky turns, and as it turns back: apart, so nobody at the edge has it flicker.
const TURNS: f32 = 0.45;
const TURNS_BACK: f32 = 0.30;
/// How fast it follows Link, an update.
const FOLLOWS: f32 = 0.025;
/// `EnWeatherTag`'s changes: over so many updates.
const CHANGE: u16 = 100;

pub static KINDS: [ThingKind; 1] = [ThingKind {
    prefab: Prefab {
        name: "air/storm",
        about: "a storm over what's round it: colour drains from the picture as Link comes nearer, the sky turns, and it rains",
        settings: &[
            Setting::new("reach", Kind::Number(0.0, 30000.0, Some(1000.0)), "how near he has to be for all of it"),
            Setting::new("fades", Kind::Number(1.0, 30000.0, Some(1500.0)), "how much further off it begins"),
            Setting::new("rain", Kind::Number(0.0, 100.0, Some(30.0)), "how many drops: the original has 25 at Lake Hylia. 0: none"),
            Setting::new("thunder", Kind::YesNo(true), "with lightning"),
            Setting::new("greys", Kind::Number(0.0, 1.0, Some(0.6)), "how much of the colour goes: 1 is all"),
            Setting::new("tint", Kind::Color([150, 165, 190]), "what it goes to: darker is darker"),
        ],
        facts: &[],
        acts: &[],
    },
    id: ID,
    category: ACTORCAT_BG,
    flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED | ACTOR_FLAG_DRAW_CULLING_DISABLED,
    object: "gameplay_keep",
    needs: &[],
    look: 0,
    init: Storm::init,
}];

pub struct Storm {
    actor: Actor,
    reach: f32,
    fades: f32,
    rain: f32,
    thunder: bool,
    greys: f32,
    tint: [u8; 3],
    /// How much of it there is now: 0 to 1; none before its first update.
    strength: Option<f32>,
    /// The sky has turned.
    on: bool,
}

/// How much of it there is so far from its middle.
fn wanted(distance: f32, reach: f32, fades: f32) -> f32 {
    let x = 1.0 - ((distance - reach) / fades).clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

impl Storm {
    pub fn init(actor: Actor, _play: &mut PlayState, thing: Arc<Thing>) -> Box<dyn ActorImpl> {
        let s = &thing.settings;
        let n = |name: &str, or: f32| s.number(name).unwrap_or(or);
        Box::new(Storm {
            actor,
            reach: n("reach", 1000.0),
            fades: n("fades", 1500.0),
            rain: n("rain", 30.0),
            thunder: s.yes("thunder"),
            greys: n("greys", 0.6),
            tint: s.color("tint"),
            strength: None,
            on: false,
        })
    }

    /// `WeatherTag_CheckEnableWeatherEffect`'s and `_CheckRestoreWeather`'s tests, and the change they ask
    /// for: the sky between clear (0) and cloudy (1), the lights between the day's (0) and the storm's (2).
    /// `over`: in how many updates.
    fn turn_sky(play: &mut PlayState, on: bool, over: u16) -> bool {
        let timed = play.env_ctx.light_mode == LIGHT_MODE_TIME;
        if timed && play.env_statics.skybox_is_changing || play.env_ctx.storm_request != STORM_REQUEST_NONE || timed && play.env_ctx.change_light_enabled {
            return false;
        }
        play.env_statics.weather_mode = if on { WEATHER_MODE_RAIN } else { WEATHER_MODE_CLEAR };
        let (sky, light) = if on { ((0, 1), (0, 2)) } else { ((1, 0), (2, 0)) };
        let e = &mut play.env_ctx;
        e.change_skybox_state = CHANGE_SKYBOX_REQUESTED;
        (e.skybox_config, e.change_skybox_next_config) = sky;
        e.change_skybox_timer = over;
        e.change_light_enabled = true;
        (e.light_config, e.change_light_next_config) = light;
        play.env_statics.light_config_after_underwater = light.1 as u8;
        e.change_duration = over;
        e.change_light_timer = over;
        true
    }
}

impl ActorImpl for Storm {
    fn name(&self) -> &'static str {
        KINDS[0].prefab.name
    }
    fn base(&self) -> &Actor {
        &self.actor
    }
    fn base_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
    fn destroy(&mut self, play: &mut PlayState) {
        play.vis_mono_color[3] = 0;
    }
    fn update(&mut self, play: &mut PlayState) {
        let Some(at) = play.player.and_then(|h| play.actors.actor(h)).map(|a| a.world_pos) else { return };
        let off = at - self.actor.world_pos;
        let wanted = wanted((off.x * off.x + off.z * off.z).sqrt(), self.reach, self.fades);
        // Whoever comes in at a door in the middle of it finds it as it is.
        let over = if self.strength.is_none() { 1 } else { CHANGE };
        let before = self.strength.unwrap_or(wanted);
        let s = before + (wanted - before).clamp(-FOLLOWS, FOLLOWS);
        self.strength = Some(s);
        if s > 0.0 || before > 0.0 {
            let [r, g, b] = self.tint;
            play.vis_mono_color = [r, g, b, (self.greys * s * 255.0) as u8];
        }
        if !self.on && s > TURNS && Self::turn_sky(play, true, over) {
            self.on = true;
            play.environment_play_storm_nature_ambience();
            if self.thunder {
                play.env_ctx.lightning_state = LIGHTNING_ON;
            }
        } else if self.on && s < TURNS_BACK && Self::turn_sky(play, false, over) {
            self.on = false;
            play.environment_stop_storm_nature_ambience();
            if self.thunder {
                play.env_ctx.lightning_state = LIGHTNING_LAST;
            }
        }
        // `Environment_UpdateRain` goes there by twos, so an odd number would never be reached.
        let drops = if self.on { ((s - TURNS_BACK) / (1.0 - TURNS_BACK)).clamp(0.0, 1.0) * self.rain } else { 0.0 };
        play.env_ctx.precipitation[PRECIP_RAIN_MAX] = (drops / 2.0).round() as u8 * 2;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn comes_on_by_degrees() {
        assert_eq!([0.0, 1000.0, 1500.0, 2000.0, 9000.0].map(|d| wanted(d, 1000.0, 1000.0)), [1.0, 1.0, 0.5, 0.0, 0.0]);
    }
}
