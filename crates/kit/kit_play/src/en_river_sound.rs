//! Sounds a place makes, and music near something: `En_River_Sound`
//! (`ovl_En_River_Sound/z_en_river_sound.c`).
//!
//! A river's sound follows Link along its path (the nearest point of the path's line,
//! `EnRiverSound_GetSfxPos`), higher the faster the current under it (the floor's conveyor speed).
//! The others sound where they stand, in the middle of the screen, or are music that's louder the
//! nearer Link is.
//!
//! The sounds are its draw's (`EnRiverSound_Draw`), made where `Actor_DrawAll` makes them
//! (`ActorImpl::draw_sfx`), and not on the first frame.

use std::sync::Arc;

use glam::Vec3;
use kit_project::{Kind, Prefab, Setting};
use kit_world::actor::{ACTOR_FLAG_UPDATE_CULLING_DISABLED, ACTOR_FLAG_DRAW_CULLING_DISABLED, Actor};
use kit_world::actor_ctx::{ACTORCAT_BG, ActorContext, ActorHandle, ActorImpl, audio_play_actor_sfx2};
use kit_world::audio::bgm::SariaPos;
use kit_world::audio::sfx::*;
use kit_world::audio::{NA_BGM_GREAT_FAIRY, NA_BGM_SARIA_THEME};
use kit_world::play::PlayState;
use kit_world::things::{Thing, ThingKind};
use kit_world::surface::SurfaceType;

/// `ACTOR_EN_RIVER_SOUND` (`actor_table.h`: 0x003B).
pub const ACTOR_EN_RIVER_SOUND: i16 = 0x003B;

const HERE: usize = 0;
const RIVER: usize = 1;
const EVERYWHERE: usize = 2;
const QUIETER: usize = 3;
const NEARBY: usize = 4;
const MELODY: usize = 5;

const fn kind(name: &'static str, about: &'static str, settings: &'static [Setting], look: usize) -> ThingKind {
    ThingKind {
        prefab: Prefab { name, about, settings, facts: &[], acts: &[] },
        id: ACTOR_EN_RIVER_SOUND,
        category: ACTORCAT_BG,
        flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED | ACTOR_FLAG_DRAW_CULLING_DISABLED,
        object: "gameplay_keep",
        needs: &[],
        look,
        init: EnRiverSound::init,
    }
}

pub static KINDS: [ThingKind; 6] = [
    kind(
        "sounds/here",
        "a sound that comes from where it stands",
        &[Setting::new(
            "what",
            Kind::Choice(&["waterfall", "large_waterfall", "fountain", "dripping", "bubbles", "torch", "crowd", "cow", "lava", "lava_middling", "lava_large"]),
            "what's heard",
        )],
        HERE,
    ),
    kind(
        "sounds/river",
        "a river's sound, from wherever on its path is nearest to Link",
        &[
            Setting::new("along", Kind::Path, "the path the river takes").needed().points(2),
            Setting::new("pitch", Kind::Choice(&["middling", "low", "high"]), "how high it sounds where the water has no current"),
        ],
        RIVER,
    ),
    kind("sounds/everywhere", "a sound that comes from everywhere", &[Setting::new("what", Kind::Choice(&["sandstorm", "hum", "deep_hum", "rumbling"]), "what's heard")], EVERYWHERE),
    kind("sounds/quieter_music", "the place's music is quieter while it's there", &[], QUIETER),
    kind("sounds/music_nearby", "music that takes over from the place's the nearer Link comes", &[Setting::new("plays", Kind::Choice(&["sarias_song", "great_fairy"]), "which")], NEARBY),
    kind("sounds/melody", "Saria's melody, clearer the nearer Link comes", &[], MELODY),
];

/// `CONVEYOR_SPEED_DISABLED`, `CONVEYOR_SPEED_MAX` (`bgcheck.h`).
const CONVEYOR_SPEED_DISABLED: u8 = 0;
const CONVEYOR_SPEED_MAX: u8 = 4;

/// `EnRiverSound_Draw`'s `soundEffects`: `sounds/here`'s.
const SOUND_EFFECTS: [u16; 11] = [
    NA_SE_EV_WATER_WALL - SFX_FLAG,
    NA_SE_EV_WATER_WALL_BIG - SFX_FLAG,
    NA_SE_EV_FOUNTAIN - SFX_FLAG,
    NA_SE_EV_WATERDROP - SFX_FLAG,
    NA_SE_EV_WATER_BUBBLE - SFX_FLAG,
    NA_SE_EV_TORCH - SFX_FLAG,
    NA_SE_EV_CROWD - SFX_FLAG,
    NA_SE_EV_COW_CRY_LV - SFX_FLAG,
    NA_SE_EV_MAGMA_LEVEL - SFX_FLAG,
    NA_SE_EV_MAGMA_LEVEL_M - SFX_FLAG,
    NA_SE_EV_MAGMA_LEVEL_L - SFX_FLAG,
];
/// `sounds/everywhere`'s.
const EVERYWHERE_EFFECTS: [u16; 4] = [NA_SE_EV_SAND_STORM - SFX_FLAG, NA_SE_EV_KENJA_ENVIROMENT_0 - SFX_FLAG, NA_SE_EV_KENJA_ENVIROMENT_1 - SFX_FLAG, NA_SE_EV_EARTHQUAKE - SFX_FLAG];

/// `EnRiverSound_Draw`'s `sfxFreqs`, by the current (`CONVEYOR_SPEED_SLOW` ... `_FAST`, less 1).
const SFX_FREQS: [f32; (CONVEYOR_SPEED_MAX - 1) as usize] = [0.7, 1.0, 1.4];

pub struct EnRiverSound {
    pub actor: Actor,
    thing: Arc<Thing>,
    /// `playSfx`: false until its first draw.
    pub play_sfx: bool,
    pub sfx_freq_index: u8,
    /// Its own handle, for the C's pointers into it (`&this->actor.projectedPos`,
    /// `&this->actor.home.pos`).
    me: Option<ActorHandle>,
}

impl EnRiverSound {
    /// `EnRiverSound_Init`.
    pub fn init(actor: Actor, _play: &mut PlayState, thing: Arc<Thing>) -> Box<dyn ActorImpl> {
        Box::new(EnRiverSound { actor, thing, play_sfx: false, sfx_freq_index: 0, me: None })
    }

    fn look(&self) -> usize {
        self.thing.kind.look
    }

    /// `NA_BGM_SARIA_THEME`'s or `NA_BGM_GREAT_FAIRY`'s, and how far off it's heard.
    fn music(&self) -> (u16, u16) {
        if self.thing.settings.choice("plays") == 0 { (NA_BGM_SARIA_THEME, 1000) } else { (NA_BGM_GREAT_FAIRY, 800) }
    }
}

/// `EnRiverSound_FindClosestPointOnLineSegment`: the point of the line through `a` and `b`
/// nearest `hear_pos`, if it lies between them.
fn find_closest_point_on_line_segment(a: Vec3, b: Vec3, hear_pos: Vec3) -> Option<Vec3> {
    let s0 = a - hear_pos;
    let s1 = b - hear_pos;
    let s2 = s1 - s0;
    let dot = |u: Vec3, v: Vec3| u.x * v.x + u.y * v.y + u.z * v.z;
    let mut temp = dot(s2, s0);
    if (dot(s2, s1) * temp) < 0.0 {
        temp = -temp / (s2.x * s2.x + s2.y * s2.y + s2.z * s2.z);
        return Some(Vec3::new((s2.x * temp) + a.x, (s2.y * temp) + a.y, (s2.z * temp) + a.z));
    }
    None
}

/// `EnRiverSound_GetSfxPos`: where along the path `points` the river sounds for `hear_pos`
/// (written to `sfx_pos`), unless every point is 10000 or more away.
fn get_sfx_pos(points: &[Vec3], hear_pos: Vec3, sfx_pos: &mut Vec3) -> bool {
    let mut closest_point_dist = 10000.0f32;
    let mut closest_point_idx = 0;
    for (i, &point) in points.iter().enumerate() {
        // Math_Vec3f_DistXYZ.
        let d = point - hear_pos;
        let dist = (d.x * d.x + d.y * d.y + d.z * d.z).sqrt();
        if dist < closest_point_dist {
            closest_point_dist = dist;
            closest_point_idx = i;
        }
    }
    if closest_point_dist >= 10000.0 {
        return false;
    }
    let closest = points[closest_point_idx];
    let prev = if closest_point_idx != 0 { find_closest_point_on_line_segment(points[closest_point_idx - 1], closest, hear_pos) } else { None };
    let next = if closest_point_idx + 1 != points.len() { find_closest_point_on_line_segment(closest, points[closest_point_idx + 1], hear_pos) } else { None };
    *sfx_pos = match (prev, next) {
        (Some(p), Some(n)) => find_closest_point_on_line_segment(p, n, hear_pos).unwrap_or(Vec3::new((p.x + n.x) * 0.5, (p.y + n.y) * 0.5, (p.z + n.z) * 0.5)),
        (Some(p), None) => p,
        (None, Some(n)) => n,
        (None, None) => closest,
    };
    true
}

/// What `sSariaBgmPtr` reads: the actor's `projectedPos` or `home.pos` (this actor's from `own`,
/// it being out of the arena while it runs).
fn read_saria(actors: &ActorContext, me: Option<ActorHandle>, own: (Vec3, Vec3)) -> impl Fn(SariaPos) -> Vec3 + '_ {
    move |p| match p {
        SariaPos::Projected(h) if Some(h) == me => own.0,
        SariaPos::Home(h) if Some(h) == me => own.1,
        SariaPos::Projected(h) => actors.actor(h).map(|a| a.projected_pos).unwrap_or_default(),
        SariaPos::Home(h) => actors.actor(h).map(|a| a.home_pos).unwrap_or_default(),
    }
}

impl ActorImpl for EnRiverSound {
    fn name(&self) -> &'static str {
        "En_River_Sound"
    }
    fn base(&self) -> &Actor {
        &self.actor
    }
    fn base_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }

    /// `EnRiverSound_Update`: a river finds where on its path it sounds, and the current there;
    /// the music makers keep Link's position relative to them in `home.pos`
    /// (`Actor_WorldToActorCoords`).
    fn update(&mut self, play: &mut PlayState) {
        self.me = play.cur_actor;
        let Some(player) = play.player.and_then(|h| play.actors.actor(h)) else { return };
        let player_pos = player.world_pos;
        if self.look() == RIVER {
            let points: Vec<Vec3> = match self.thing.paths.get("along").and_then(|&p| play.setup_path_list().get(p)) {
                Some(path) => (0..path.count()).map(|i| path.point(i)).collect(),
                None => return,
            };
            let mut pos = self.actor.world_pos;
            if get_sfx_pos(&points, player_pos, &mut pos) {
                self.actor.world_pos = pos;
                // BgCheck_EntityRaycastDown4.
                let (y, poly) = play.col.entity_raycast_down(pos);
                self.actor.floor_poly = poly;
                self.sfx_freq_index = match poly {
                    Some(p) if y != eng_collision::bgcheck::BGCHECK_Y_MIN => play.col.conveyor_speed(p) as u8,
                    _ => CONVEYOR_SPEED_DISABLED,
                };
                if self.sfx_freq_index == CONVEYOR_SPEED_DISABLED {
                    self.sfx_freq_index = [1, 0, 2][self.thing.settings.choice("pitch")];
                } else {
                    self.sfx_freq_index = self.sfx_freq_index.wrapping_sub(1).min(CONVEYOR_SPEED_MAX - 2);
                }
            }
        } else if self.look() == NEARBY {
            self.actor.home_pos = player.world_to_actor_coords(self.actor.world_pos);
        }
    }

    /// `EnRiverSound_Draw`: nothing the first time; then the kind's sound or music.
    fn draw_sfx(&mut self, play: &mut PlayState) {
        if self.actor.killed {
            return;
        }
        if !self.play_sfx {
            self.play_sfx = true;
            return;
        }
        self.me = play.cur_actor;
        let me = self.me;
        let own = (self.actor.projected_pos, self.actor.home_pos);
        match self.look() {
            RIVER => {
                let pos = me.map(SfxPos::Actor).unwrap_or(SfxPos::Default);
                play.audio.play_sfx_river(pos, SFX_FREQS[(self.sfx_freq_index as usize).min(SFX_FREQS.len() - 1)]);
            }
            QUIETER => play.audio.lower_main_bgm_volume(90),
            MELODY => {
                let Some(h) = me else { return };
                let read = read_saria(&play.actors, me, own);
                play.audio.func_800f4e30(SariaPos::Projected(h), self.actor.xz_dist_to_player, &read);
            }
            NEARBY => {
                let Some(h) = me else { return };
                let (seq_id, dist_max) = self.music();
                let read = read_saria(&play.actors, me, own);
                play.audio.play_saria_bgm(SariaPos::Home(h), seq_id, dist_max, &read);
            }
            EVERYWHERE => play.audio.play_sfx_centered2(EVERYWHERE_EFFECTS[self.thing.settings.choice("what")]),
            _ => audio_play_actor_sfx2(play, SOUND_EFFECTS[self.thing.settings.choice("what")]),
        }
    }

    /// `EnRiverSound_Destroy`: the music it played lets go of it.
    fn destroy(&mut self, play: &mut PlayState) {
        if self.look() == MELODY {
            if let Some(h) = self.me {
                play.audio.clear_saria_bgm_at_pos(SariaPos::Projected(h));
            }
        } else if self.look() == NEARBY && self.thing.settings.choice("plays") == 0 {
            play.audio.clear_saria_bgm2();
        }
    }

    fn unseen(&self) -> bool {
        true
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}
