//! `Bg_Mizu_Water` (`ovl_Bg_Mizu_Water/z_bg_mizu_water.c`): the Water Temple's water
//! (`gObjectMizuObjectsWaterDL_004B20`), with the scene's water boxes it moves.
//!
//! - 0, the temple's own: at 765, 445 or -15 above its floors by switch flags 0x1E, 0x1D and 0x1C
//!   (one at a time: the new one set, by Zelda's Lullaby at a triforce, `En_Okarina_Tag`, the old one
//!   is cleared), its eight boxes with it, 5 a frame, one-point 3120 showing it. None set at
//!   init: it's full, and its first flag 0x1C is set. It tells the scene's draw how far it is between
//!   the floors (`roomCtx.drawParams[1]`).
//! - 2, 3 and 4, three rooms' own (boxes 6, 8 and 16): 85, 110 or 160 up while `switchFlag` is set, 1
//!   a frame.
//!
//! The whole overlay is ported but the rumble (`Rumble_Request`, BACKLOG #115).
//!
//! The original's: the Water Temple: 0xFF00 in rooms 0, 1, 3, 4, 10, 17, 18 and 20; 0x1A02 in room
//! 3, 0x3103 in room 6, 0x1804 in room 14.
//!
//! Params: `type` bits 0 to 7; `switchFlag` bits 8 to 15 (types 2 to 4).
//! Flags: type 0 reads, sets and clears switch flags 0x1C, 0x1D and 0x1E; types 2 to 4 read
//! `switchFlag`.

use eng_gfx::{DrawCmd, DrawParams, MeshKey, SegmentValues};
use eng_math::step_to_f;
use glam::Vec3;
use oot_game::actor::{ACTOR_FLAG_DRAW_CULLING_DISABLED, ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor};
use oot_game::actor_ctx::{ACTORCAT_BG, ActorImpl, ActorProfile};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind};
use oot_game::audio::sfx::SFX_FLAG;
use oot_game::camera::CAM_ID_MAIN;
use oot_game::pack::{BakeBody, BakeSegment, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use oot_game::scene_table::gfx_two_tex_scroll;

use crate::bg_mizu::*;
use crate::bg_mori::actor_base;

/// `ACTOR_BG_MIZU_WATER` (`actor_table.h`: 0x0065).
pub const ACTOR_BG_MIZU_WATER: i16 = 0x0065;
pub const ONEPOINT_WATER_LEVEL: i16 = 3120;

/// `Bg_Mizu_Water_Profile`.
pub const PROFILE: ActorProfile = ActorProfile {
    id: ACTOR_BG_MIZU_WATER,
    name: "Bg_Mizu_Water",
    category: ACTORCAT_BG,
    flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED | ACTOR_FLAG_DRAW_CULLING_DISABLED,
    object: OBJECT,
    schema: &SCHEMA,
};

pub const TYPE: Field = Field::params(
    "type",
    0,
    8,
    Kind::Named(&[(0, "the temple's own, at three levels"), (1, "still"), (2, "85 up by its flag"), (3, "110 up by its flag"), (4, "160 up by its flag")]),
    "which water",
);
pub const SWITCH_FLAG: Field = Field::params("switchFlag", 8, 8, Kind::SwitchFlag, "raises it").when("type", &[2, 3, 4]);

pub const UNUSED: Field = Field::params("unused", 8, 8, Kind::Unused, "0xFF in the data; read by nothing").when("type", &[0, 1]);

/// Bg_Mizu_Water's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[TYPE, SWITCH_FLAG, UNUSED],
    flags: &[
        FlagUse::new(Flag::Switch("0x1C")).reads().sets().clears().note("type 0: the first floor's level (set at init with none set)"),
        FlagUse::new(Flag::Switch("0x1D")).reads().sets().clears().note("type 0: the second floor's level"),
        FlagUse::new(Flag::Switch("0x1E")).reads().sets().clears().note("type 0: the third floor's level"),
        FlagUse::new(Flag::Switch("switchFlag")).reads().note("types 2 to 4: up while it's set"),
    ],
    todo: false,
    objects: &[],
    texts: &[],
};

/// `sWaterLevels`: the switch flag and the height from the third floor's.
pub const WATER_LEVELS: [(i32, f32); 4] = [
    (0x00, 0.0),
    (WATER_TEMPLE_WATER_F3_FLAG, 0.0),
    (WATER_TEMPLE_WATER_F2_FLAG, WATER_TEMPLE_WATER_F2_Y - WATER_TEMPLE_WATER_F3_Y),
    (WATER_TEMPLE_WATER_F1_FLAG, WATER_TEMPLE_WATER_F1_Y - WATER_TEMPLE_WATER_F3_Y),
];
/// `sWaterBoxIndices`.
pub const WATER_BOX_INDICES: [usize; 8] = [2, 3, 5, 7, 12, 20, 21, 22];

const BAKE: &str = "Bg_Mizu_Water/water";
const SEG_SCROLL: u8 = 0x0C;
const SEG_COLORS: u8 = 0x0E;

/// The draw's scroll at `gameplayFrames`.
fn water_scroll(f: u32) -> Vec<(u32, u32)> {
    let n = f.wrapping_neg();
    gfx_two_tex_scroll(0, n, f, 32, 32, 1, 0, n, 32, 32)
}

/// The water: `gDPSetEnvColor(255, 255, 255, 128)`, `gDPSetPrimColor(0, 0, 255, 255, 255, 102)`.
pub fn bakes() -> Vec<MeshBake> {
    vec![MeshBake {
        name: BAKE.into(),
        object: OBJECT.into(),
        segments: vec![
            (SEG_SCROLL, BakeSegment::Dynamic(water_scroll(0))),
            (SEG_COLORS, BakeSegment::Commands(vec![(0xFB00_0000, 0xFFFF_FF80), (0xFA00_0000, 0xFFFF_FF66), (0xDF00_0000, 0)])),
        ],
        prelude: vec![SEG_COLORS],
        body: BakeBody::DLists(vec![(OBJECT.into(), "gObjectMizuObjectsWaterDL_004B20".into())]),
    }]
}

pub struct BgMizuWater {
    pub actor: Actor,
    /// `actionFunc`: `BgMizuWater_ChangeWaterLevel`, or `BgMizuWater_WaitForAction`.
    pub changing: bool,
    pub ty: i16,
    /// `actor.params` past the init: the flag of the level it's at (type 0).
    pub level_flag: i32,
    pub target_y: f32,
    pub base_y: f32,
    pub switch_flag: i32,
}

/// `BgMizuWater_GetWaterLevelActionIndex`: the level asked for by a flag other than `switch_flag`.
fn get_water_level_action_index(switch_flag: i32, play: &PlayState) -> usize {
    let asked = |f: i32| play.flags.get_switch(f) && switch_flag != f;
    if asked(WATER_TEMPLE_WATER_F1_FLAG) {
        3
    } else if asked(WATER_TEMPLE_WATER_F2_FLAG) {
        2
    } else if asked(WATER_TEMPLE_WATER_F3_FLAG) {
        1
    } else {
        0
    }
}

impl BgMizuWater {
    /// The box of types 2 to 4, and how far up its flag takes it.
    fn own_box(&self) -> Option<(usize, f32)> {
        match self.ty {
            2 => Some((6, 85.0)),
            3 => Some((8, 110.0)),
            4 => Some((16, 160.0)),
            _ => None,
        }
    }

    /// The water boxes at the water's height (`BgMizuWater_SetWaterBoxesHeight`, or the room's).
    fn set_boxes(&self, play: &mut PlayState) {
        let y = self.actor.world_pos.y as i32 as i16;
        let own = self.own_box().map(|(i, _)| [i]);
        let boxes: &[usize] = match &own {
            Some(b) => b,
            None if self.ty == 0 => &WATER_BOX_INDICES,
            None => &[],
        };
        for &i in boxes {
            if !play.col.set_water_box_surface(i, y) {
                log::error!("Bg_Mizu_Water: the scene has no waterBoxes[{i}]");
            }
        }
    }

    /// `BgMizuWater_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        let (ty, switch_flag) = (TYPE.get(actor.params), SWITCH_FLAG.value(actor.params));
        actor.scale = Vec3::ONE;
        let base_y = actor.world_pos.y;
        let mut this = BgMizuWater { actor, changing: false, ty, level_flag: 0, target_y: base_y, base_y, switch_flag };
        if ty == 0 {
            let (flag, y_diff) = WATER_LEVELS[get_water_level_action_index(-1, play)];
            this.actor.world_pos.y = y_diff + base_y;
            this.level_flag = flag;
            for f in [WATER_TEMPLE_WATER_F1_FLAG, WATER_TEMPLE_WATER_F2_FLAG, WATER_TEMPLE_WATER_F3_FLAG] {
                play.flags.unset_switch(f);
            }
            play.flags.set_switch(if flag == 0 { WATER_TEMPLE_WATER_F1_FLAG } else { flag });
            this.target_y = this.actor.world_pos.y;
        } else if let Some((_, up)) = this.own_box()
            && play.flags.get_switch(switch_flag)
        {
            this.actor.world_pos.y = base_y + up;
            // Type 2's targetY stays at its foot: its first update sees the flag and sets it.
            if ty != 2 {
                this.target_y = this.actor.world_pos.y;
            }
        }
        this.set_boxes(play);
        Box::new(this)
    }

    /// Type 0's flags: a new level asked for takes over, the old one's flag cleared. Whether it did.
    fn follow_flags(&mut self, play: &mut PlayState) -> Option<usize> {
        let prev = self.level_flag;
        let i = get_water_level_action_index(prev, play);
        let (flag, y_diff) = WATER_LEVELS[i];
        let new = i != 0 && prev != flag;
        if new {
            self.level_flag = flag;
            self.target_y = y_diff + self.base_y;
            if prev != 0 {
                play.flags.unset_switch(prev);
            }
        }
        new.then_some(i)
    }

    /// Types 2 to 4: up by the flag or down.
    fn follow_switch(&mut self, play: &PlayState) {
        if let Some((_, up)) = self.own_box() {
            self.target_y = if play.flags.get_switch(self.switch_flag) { self.base_y + up } else { self.base_y };
        }
    }

    /// `BgMizuWater_WaitForAction`.
    fn wait_for_action(&mut self, play: &mut PlayState) {
        if self.ty == 0 {
            if let Some(i) = self.follow_flags(play) {
                play.onepoint_cutscene_init(ONEPOINT_WATER_LEVEL, -100 - i as i16, None, CAM_ID_MAIN);
            }
        } else {
            self.follow_switch(play);
        }
        self.changing = self.target_y != self.actor.world_pos.y;
    }

    /// `BgMizuWater_ChangeWaterLevel`.
    fn change_water_level(&mut self, play: &mut PlayState) {
        let step = if self.ty == 0 { 5.0 } else { 1.0 };
        if self.ty == 0 {
            self.follow_flags(play);
        } else {
            self.follow_switch(play);
        }
        if self.ty == 0 || self.own_box().is_some() {
            if step_to_f(&mut self.actor.world_pos.y, self.target_y, step) {
                if let Some(s) = play.scene.as_mut() {
                    s.draw.room_draw_params[0] = 0;
                }
                self.changing = false;
                if self.ty == 0 {
                    // Message_CloseTextbox.
                    let PlayState { msg_ctx, audio, .. } = play;
                    msg_ctx.close_textbox(audio);
                }
            }
            self.set_boxes(play);
        }
        if self.target_y != self.actor.world_pos.y {
            // not ported: Rumble_Request(0.0f, 120, 20, 10).
            self.actor.play_sfx_flagged_centered2(NA_SE_EV_WATER_LEVEL_DOWN - SFX_FLAG);
        }
    }

    /// `roomCtx.drawParams[1]`: the floor under the water in its high byte, how far it's between in
    /// its low, for `Scene_DrawConfigWaterTemple`.
    pub fn draw_param(pos_y: i32) -> i16 {
        let y = pos_y as f32;
        let fade = |low: f32, high: f32| 255 - ((y - low) / (high - low) * (255 - 160) as f32) as i32;
        let (unk0, unk1) = if y < WATER_TEMPLE_WATER_F1_Y {
            (0, ((y - WATER_TEMPLE_WATER_B1_Y) / (WATER_TEMPLE_WATER_F1_Y - WATER_TEMPLE_WATER_B1_Y) * 200.0) as i32)
        } else if y < WATER_TEMPLE_WATER_F2_Y {
            (1, fade(WATER_TEMPLE_WATER_F1_Y, WATER_TEMPLE_WATER_F2_Y))
        } else if y <= WATER_TEMPLE_WATER_F3_Y {
            (2, fade(WATER_TEMPLE_WATER_F2_Y, WATER_TEMPLE_WATER_F3_Y))
        } else {
            (0, 0)
        };
        ((unk0 << 8) | (unk1 & 0xFF)) as i16
    }
}

impl ActorImpl for BgMizuWater {
    actor_base!();

    /// `BgMizuWater_Update`.
    fn update(&mut self, play: &mut PlayState) {
        if self.ty == 0
            && let Some(s) = play.scene.as_mut()
        {
            s.draw.room_draw_params[1] = Self::draw_param(self.actor.world_pos.y as i32);
        }
        if self.changing { self.change_water_level(play) } else { self.wait_for_action(play) }
    }

    /// `BgMizuWater_Draw`.
    fn draw(&self, rs: &RenderState, play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let mut sv = SegmentValues::default();
        sv.read(SEG_SCROLL, &water_scroll(play.gameplay_frames));
        out.xlu.push(DrawCmd { mesh: MeshKey::named(keys::bake(BAKE)), transform: actor_draw_matrix(rs), bones: Vec::new(), params: DrawParams { segments: Some(sv), ..Default::default() } });
    }
}
