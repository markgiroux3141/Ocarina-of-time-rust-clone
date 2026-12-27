//! `En_Holl` (`ovl_En_Holl/z_en_holl.c`): an opening between two of a place's rooms, where the next
//! room comes in and the one behind goes as Link nears it. Some hide that: a black plane that clears
//! as he comes, or the whole screen going dark.
//!
//! In the original what kind it is, how wide, and the switch one waits for are numbers of its own, and
//! which rooms it's between is its scene's to say; here they're settings, and the thing's `rooms`.

use std::sync::Arc;

use eng_gfx::{DrawCmd, DrawParams, MeshKey, SegmentValues};
use glam::{Mat4, Vec3};
use kit_project::{Kind, Prefab, Setting};
use kit_world::actor::{ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor};
use kit_world::actor_ctx::{ACTORCAT_DOOR, ActorImpl};
use kit_world::pack::keys;
use kit_world::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use kit_world::things::{Thing, ThingKind};

pub const ACTOR_EN_HOLL: i16 = 0x0023;

const fn kind(name: &'static str, about: &'static str, settings: &'static [Setting], look: usize) -> ThingKind {
    ThingKind {
        prefab: Prefab { name, about, settings, facts: &[], acts: &[] },
        id: ACTOR_EN_HOLL,
        category: ACTORCAT_DOOR,
        flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED,
        object: "gameplay_keep",
        needs: &[],
        look,
        init: EnHoll::init,
    }
}

const WIDE: &str = "how wide it is, across the way through";

/// The looks are `LOOKS`' numbers.
pub static KINDS: [ThingKind; 6] = [
    kind("passages/open", "an opening between two rooms with nothing to see in it", &[Setting::new("width", Kind::Number(20.0, 4000.0, Some(400.0)), WIDE)], 0),
    kind(
        "passages/dark",
        "an opening between two rooms, black until Link comes near",
        &[Setting::new("close", Kind::YesNo(false), "it clears only when he's twice as near, for a small room")],
        1,
    ),
    kind(
        "passages/blackout",
        "an opening between two rooms where the screen goes dark as Link goes through",
        &[Setting::new("width", Kind::Number(20.0, 4000.0, Some(400.0)), WIDE), Setting::new("works_when", Kind::When, "it works only while this holds (left out: always)")],
        2,
    ),
    kind("passages/shaft", "a hole down to another room, with nothing to see in it", &[], 3),
    kind("passages/shaft_dark", "a hole down to another room, where the screen goes dark", &[], 4),
    kind("passages/pit", "a wide pit down to another room, where the screen goes dark from far off and Link is drawn to its middle", &[], 5),
];

/// `EnHoll_ChooseAction`'s.
const LOOKS: [Action; 6] = [Action::HorizontalSimple, Action::Horizontal, Action::HorizontalSwitch, Action::VerticalBg, Action::Vertical, Action::VerticalDown];

/// `ENHOLL_H_Y_MIN`, `ENHOLL_H_Y_MAX`.
const ENHOLL_H_Y_MIN: f32 = -50.0;
const ENHOLL_H_Y_MAX: f32 = 200.0;

/// `sHorizontalVisibleNarrowTriggerDists`: [0] load this side, [1] load the other side, [2]..[3] the fade.
const HORIZ_TRIGGER_DISTS: [[f32; 4]; 2] = [[200.0, 150.0, 100.0, 50.0], [100.0, 75.0, 50.0, 25.0]];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Action {
    /// `EnHoll_HorizontalVisibleNarrow`.
    Horizontal,
    /// `EnHoll_VerticalDownBgCoverLarge`.
    VerticalDown,
    /// `EnHoll_VerticalInvisible`.
    VerticalBg,
    /// `EnHoll_HorizontalBgCoverSwitchFlag`.
    HorizontalSwitch,
    /// `EnHoll_HorizontalInvisible`.
    HorizontalSimple,
    /// `EnHoll_VerticalBgCover`.
    Vertical,
    /// `EnHoll_WaitRoomLoaded`.
    Next,
}

pub struct EnHoll {
    pub actor: Actor,
    pub plane_alpha: i16,
    pub side: u8,
    pub reset_bg_cover_alpha: u8,
    action: Action,
    thing: Arc<Thing>,
}

impl EnHoll {
    /// `EnHoll_Init`: `sInitChain` (the culling volume), then the type's action.
    pub fn init(mut actor: Actor, _play: &mut PlayState, thing: Arc<Thing>) -> Box<dyn ActorImpl> {
        // sInitChain: cullingVolumeDistance 4000, cullingVolumeScale 400, cullingVolumeDownward 400.
        actor.culling_volume_distance = 4000.0;
        actor.culling_volume_scale = 400.0;
        actor.culling_volume_downward = 400.0;
        let mut h = EnHoll { actor, plane_alpha: 0, side: 0, reset_bg_cover_alpha: 0, action: Action::Horizontal, thing };
        h.choose_action();
        Box::new(h)
    }

    /// `EnHoll_ChooseAction`.
    fn choose_action(&mut self) {
        self.action = LOOKS[self.thing.kind.look];
        if self.action == Action::Horizontal {
            self.plane_alpha = 255;
        }
    }

    /// `Actor_WorldToActorCoords`: `pos` in the actor's frame (x across, z through the plane).
    fn local(&self, pos: Vec3) -> Vec3 {
        let (c, s) = (eng_math::cos_s(self.actor.shape_rot.y), eng_math::sin_s(self.actor.shape_rot.y));
        let d = pos - self.actor.world_pos;
        Vec3::new(d.x * c - d.z * s, d.y, d.x * s + d.z * c)
    }

    /// The room behind it (0) or before it (1). In a place of one room, that one.
    fn side_room(&self, side: usize) -> i8 {
        self.thing.between().map_or(self.actor.room, |r| r[side])
    }

    /// Half as wide as it is.
    fn half(&self) -> f32 {
        self.thing.settings.number("width").unwrap_or(200.0) / 2.0
    }

    fn player_pos(play: &PlayState) -> Option<Vec3> {
        play.player.and_then(|h| play.actors.actor(h)).map(|a| a.world_pos)
    }

    /// `EnHoll_HorizontalVisibleNarrow`.
    fn horizontal(&mut self, play: &mut PlayState) {
        let Some(pp) = Self::player_pos(play) else { return };
        let k = usize::from(self.thing.settings.yes("close"));
        let v = self.local(pp);
        self.side = if v.z < 0.0 { 0 } else { 1 };
        let abs_z = v.z.abs();
        if v.y > ENHOLL_H_Y_MIN && v.y < ENHOLL_H_Y_MAX && v.x.abs() < self.half() && abs_z < HORIZ_TRIGGER_DISTS[k][0] {
            if abs_z > HORIZ_TRIGGER_DISTS[k][1] {
                if play.room_ctx.prev.num >= 0 && play.room_ctx.status == 0 {
                    self.actor.room = self.side_room(self.side as usize);
                    play.room_ctx.swap();
                    play.room_change_done();
                }
            } else {
                self.actor.room = self.side_room(self.side as usize ^ 1);
                if play.room_ctx.prev.num < 0 {
                    play.room_request(self.actor.room);
                } else {
                    let d = &HORIZ_TRIGGER_DISTS[k];
                    let a = (255.0 / (d[2] - d[3])) * (abs_z - d[3]);
                    self.plane_alpha = (a as i16).clamp(0, 255);
                    if play.room_ctx.cur.num != self.actor.room {
                        play.room_ctx.swap();
                    }
                }
            }
        }
    }

    /// `EnHoll_HorizontalInvisible`: Player's position, or in a cutscene the view's eye (`useViewEye`: the
    /// camera flying through loads the rooms it sees; the debug camera isn't ported).
    fn horizontal_simple(&mut self, play: &mut PlayState) {
        let use_view_eye = play.cs_ctx.state != kit_world::cutscene::CS_STATE_IDLE;
        let Some(pp) = (if use_view_eye { Some(play.view.eye) } else { Self::player_pos(play) }) else { return };
        let v = self.local(pp);
        let abs_z = v.z.abs();
        if ENHOLL_H_Y_MIN < v.y && v.y < ENHOLL_H_Y_MAX && v.x.abs() < self.half() && 100.0 > abs_z && abs_z > 50.0 {
            let side = if v.z < 0.0 { 0 } else { 1 };
            self.actor.room = self.side_room(side);
            if self.actor.room != play.room_ctx.cur.num && play.room_request(self.actor.room) {
                self.action = Action::Next;
            }
        }
    }

    /// `EnHoll_VerticalDownBgCoverLarge`.
    fn vertical_down(&mut self, play: &mut PlayState) {
        let abs_y = self.actor.y_dist_to_player.abs();
        if self.actor.xz_dist_to_player < 500.0 && abs_y < 700.0 {
            play.bg_cover_alpha = if abs_y < 95.0 {
                0xFF
            } else if abs_y > 605.0 {
                0
            } else {
                (((605.0 - abs_y) as i16) as f32 * 0.5) as i16
            };
            if abs_y < 95.0 {
                self.actor.room = self.side_room(1);
                let (tx, tz) = (self.actor.world_pos.x, self.actor.world_pos.z);
                if let Some(p) = play.player.and_then(|h| play.actors.actor_mut(h)) {
                    eng_math::smooth_step_to_f(&mut p.world_pos.x, tx, 1.0, 50.0, 10.0);
                    eng_math::smooth_step_to_f(&mut p.world_pos.z, tz, 1.0, 50.0, 10.0);
                }
                if self.actor.room != play.room_ctx.cur.num && play.room_request(self.actor.room) {
                    self.action = Action::Next;
                    self.reset_bg_cover_alpha = 1;
                    if let Some(p) = play.player.and_then(|h| play.actors.actor_mut(h)) {
                        p.speed_xz = 0.0;
                    }
                }
            }
        } else if self.reset_bg_cover_alpha != 0 {
            play.bg_cover_alpha = 0;
            self.reset_bg_cover_alpha = 0;
        }
    }

    /// `EnHoll_VerticalBgCover`.
    fn vertical(&mut self, play: &mut PlayState) {
        let abs_y = self.actor.y_dist_to_player.abs();
        if self.actor.xz_dist_to_player < 120.0 && abs_y < 200.0 {
            play.bg_cover_alpha = if abs_y < 50.0 { 0xFF } else { ((200.0 - abs_y) * 1.7) as i16 };
            if abs_y > 50.0 {
                let side = if 0.0 < self.actor.y_dist_to_player { 0 } else { 1 };
                self.actor.room = self.side_room(side);
                if self.actor.room != play.room_ctx.cur.num && play.room_request(self.actor.room) {
                    self.action = Action::Next;
                    self.reset_bg_cover_alpha = 1;
                }
            }
        } else if self.reset_bg_cover_alpha != 0 {
            self.reset_bg_cover_alpha = 0;
            play.bg_cover_alpha = 0;
        }
    }

    /// `EnHoll_VerticalInvisible`.
    fn vertical_bg(&mut self, play: &mut PlayState) {
        if self.actor.xz_dist_to_player < 120.0 {
            let abs_y = self.actor.y_dist_to_player.abs();
            if abs_y < 200.0 && abs_y > 50.0 {
                let side = if 0.0 < self.actor.y_dist_to_player { 0 } else { 1 };
                self.actor.room = self.side_room(side);
                if self.actor.room != play.room_ctx.cur.num && play.room_request(self.actor.room) {
                    self.action = Action::Next;
                }
            }
        }
    }

    /// `EnHoll_HorizontalBgCoverSwitchFlag`.
    fn horizontal_switch(&mut self, play: &mut PlayState) {
        if self.thing.settings.when("works_when").is_some_and(|c| !play.holds(Some(c))) {
            if self.reset_bg_cover_alpha != 0 {
                play.bg_cover_alpha = 0;
                self.reset_bg_cover_alpha = 0;
            }
            return;
        }
        let Some(pp) = Self::player_pos(play) else { return };
        let v = self.local(pp);
        let abs_z = v.z.abs();
        if ENHOLL_H_Y_MIN < v.y && v.y < ENHOLL_H_Y_MAX && v.x.abs() < self.half() && abs_z < 100.0 {
            self.reset_bg_cover_alpha = 1;
            play.bg_cover_alpha = (0xFF - ((abs_z - 50.0) * 5.9) as i32).clamp(0, 0xFF) as i16;
            if abs_z < 50.0 {
                let side = if v.z < 0.0 { 0 } else { 1 };
                self.actor.room = self.side_room(side);
                if self.actor.room != play.room_ctx.cur.num && play.room_request(self.actor.room) {
                    self.action = Action::Next;
                }
            }
        } else if self.reset_bg_cover_alpha != 0 {
            play.bg_cover_alpha = 0;
            self.reset_bg_cover_alpha = 0;
        }
    }

    /// `EnHoll_WaitRoomLoaded`: once the room is in, the old one goes.
    fn next(&mut self, play: &mut PlayState) {
        if play.room_ctx.status == 0 {
            play.room_change_done();
            if play.bg_cover_alpha == 0 {
                self.reset_bg_cover_alpha = 0;
            }
            self.choose_action();
        }
    }
}

/// The plane's bakes: opaque and translucent, its prim colour dynamic.
const BAKE_PLANE: [&str; 2] = ["EnHoll/plane_opa", "EnHoll/plane_xlu"];
const SEG_COLOR: u8 = 0x0E;

impl ActorImpl for EnHoll {
    fn name(&self) -> &'static str {
        self.thing.kind.prefab.name
    }
    fn base(&self) -> &Actor {
        &self.actor
    }
    fn base_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }
    /// `EnHoll_Update`.
    fn update(&mut self, play: &mut PlayState) {
        match self.action {
            Action::Horizontal => self.horizontal(play),
            Action::VerticalDown => self.vertical_down(play),
            Action::VerticalBg => self.vertical_bg(play),
            Action::HorizontalSwitch => self.horizontal_switch(play),
            Action::HorizontalSimple => self.horizontal_simple(play),
            Action::Vertical => self.vertical(play),
            Action::Next => self.next(play),
        }
    }
    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        rs.switches = vec![self.plane_alpha as u32, self.side as u32];
        rs
    }
    /// `EnHoll_Draw`: the plane unless `planeAlpha` is 0: opaque (`SETUPDL_37`) at 255, else
    /// translucent (`SETUPDL_0`); turned half round (`Matrix_RotateY(M_PI)`) on side 0; prim
    /// (0, 0, 0, `planeAlpha`).
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let &[alpha, side] = rs.switches.as_slice() else { return };
        if alpha == 0 {
            return;
        }
        let mut m = actor_draw_matrix(rs);
        if side == 0 {
            m *= Mat4::from_rotation_y(std::f32::consts::PI);
        }
        let mut sv = SegmentValues::default();
        sv.prim[SEG_COLOR as usize] = Some([0, 0, 0, alpha as u8]);
        let opaque = alpha == 255;
        let cmd = DrawCmd { mesh: MeshKey::named(keys::bake(BAKE_PLANE[usize::from(!opaque)])), transform: m, bones: Vec::new(), params: DrawParams { segments: Some(sv), ..Default::default() } };
        if opaque { out.opa.push(cmd) } else { out.xlu.push(cmd) }
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}
