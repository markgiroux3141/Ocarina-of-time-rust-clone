//! `En_Gb` (`ovl_En_Gb/z_en_gb.c`): the poe collector, in the market's guard house with Link an adult.
//! He buys Poes shown in a bottle (10 Rupees) and Big Poes (50 Rupees and 100 points on
//! `HIGH_SCORE(HS_POE_POINTS)`); at 1,000 points exactly he gives an empty bottle
//! (`func_80A2FB40`), and past it the score stops at 1,100. Every 600 to 1,200 frames, his caged
//! souls all in, he swings his stick (`func_80A2F7C0`) and they shrink back.
//!
//! His stall is his collision (`gPoeSellerCol`), with a cylinder for him and three for his bottles;
//! his lantern a light flickering with the skeleton's env colour.
//!
//! Drawn as `EnGb_Draw` and `EnGb_DrawCagedSouls` do: the skeleton, and the four souls billboarded,
//! each in one of `sCagedSoulInfo`'s three faces, its flame scrolling.
//!
//! `@bug (game)`: shown a bottle of anything else, no case of `func_80A2F83C` takes the talk: he goes
//! on as if not talked to.
//!
//! Params: none read.
//! Flags: reads and sets INFTABLE_B6 (talked to him: his short greeting from then on).

use eng_gfx::{DrawCmd, DrawParams, MeshKey, SegmentValues};
use eng_math::{approach_f, cos_s, sin_s};
use glam::{Mat4, Vec3};
use oot_game::actor::*;
use oot_game::actor_ctx::*;
use oot_game::actor_schema::{ActorSchema, Field, FlagUse, Kind, TextLine};
use oot_game::audio::sfx::{NA_SE_EV_NALE_MAGIC, NA_SE_EV_WOOD_HIT};
use oot_game::collision_check::*;
use oot_game::get_item::{actor_has_parent, offer_get_item_range};
use oot_game::inf_table;
use oot_game::item::{ITEM_BOTTLE_EMPTY, rupees_change_by};
use oot_game::lights::{LightInfo, LightNode};
use oot_game::message::{HS_POE_POINTS, TEXT_STATE_DONE};
use oot_game::npc::{EXCH_ITEM_NONE, get_player_exchange_item_id, offer_talk_exchange, process_talk_request};
use oot_game::pack::{BakeBody, BakeSegment, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use oot_game::scene_table::gfx_two_tex_scroll;
use oot_game::skelanime_std::*;
use oot_game::sys_matrix::MtxF;

use crate::bg_mori::{actor_base, set_bg_actor};
use crate::npc_util::*;

/// `ACTOR_EN_GB` (`actor_table.h`: 0x01B8).
pub const ACTOR_EN_GB: i16 = 0x01B8;
pub const OBJECT: &str = "object_ps";

/// `En_Gb_Profile`.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_EN_GB, name: "En_Gb", category: ACTORCAT_NPC, flags: ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_FRIENDLY, object: OBJECT, schema: &SCHEMA };

/// `INFTABLE_B6` (`save.h`).
pub const INFTABLE_B6: u16 = 0xB6;

/// Read by nothing; placed as 0xFFFF.
pub const UNUSED: Field = Field::whole("params", Kind::Unused, "read by nothing");

/// En_Gb's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[UNUSED],
    flags: &[FlagUse::new(inf_table!(INFTABLE_B6)).reads().sets().note("talked to: his short greeting from then on")],
    todo: false,
    objects: &[],
    texts: &[
        TextLine::new(0x70F4).cond("before he's been talked to").note("the only Ghost Shop in Hyrule"),
        TextLine::new(0x70F5).cond("once he's been talked to").note("bring me a Poe; your card's points"),
        TextLine::new(0x70F6).cond("shown a Poe").note("a normal Poe: 10 Rupees"),
        TextLine::new(0x70F7).cond("shown a Big Poe").note("a Big Poe: 50 Rupees and 100 points"),
        TextLine::new(0x70F8).cond("at 1,000 points").note("a genuine Ghost Hunter! just take this"),
    ],
};

/// `EXCH_ITEM_BOTTLE_POE`, `EXCH_ITEM_BOTTLE_BIG_POE`, `GI_BOTTLE_EMPTY` (`item.h`).
pub const EXCH_ITEM_BOTTLE_POE: u8 = 0x1B;
pub const EXCH_ITEM_BOTTLE_BIG_POE: u8 = 0x1C;
pub const GI_BOTTLE_EMPTY: i16 = 0x0F;

/// `sCylinderInit`, `sBottlesCylindersInit` (`ColliderCylinderInitType1`).
const CYLINDER_INIT: ColliderCylinderInit = push_cylinder(40, 75, OC2_TYPE_1);
const BOTTLES_CYLINDERS_INIT: [ColliderCylinderInit; 3] = [push_cylinder(4, 20, OC2_TYPE_1), push_cylinder(4, 20, OC2_TYPE_1), push_cylinder(10, 20, OC2_TYPE_1)];

/// `sCagedSoulPositions`, `sBottlesPositions`.
const CAGED_SOUL_POSITIONS: [Vec3; 4] = [Vec3::new(-8.0, 112.0, -8.0), Vec3::new(-3.0, 112.0, 29.0), Vec3::new(31.0, 112.0, 29.0), Vec3::new(31.0, 112.0, -8.0)];
const BOTTLES_POSITIONS: [Vec3; 3] = [Vec3::new(-48.0, 0.0, 34.0), Vec3::new(-55.0, 0.0, 49.0), Vec3::new(-48.0, 0.0, 60.0)];

/// `sCagedSoulInfo`: prim, env, texture, `timerMultiplier`.
const CAGED_SOUL_INFO: [([u8; 4], [u8; 4], &str, i16); 3] = [
    ([255, 255, 170, 255], [255, 200, 0, 255], "gPoeSellerAngrySoulTex", -15),
    ([255, 255, 170, 255], [0, 150, 0, 255], "gPoeSellerHappySoulTex", -12),
    ([255, 170, 255, 255], [100, 0, 150, 255], "gPoeSellerSadSoulTex", -8),
];

const SKEL: &str = "gPoeSellerSkel";
const IDLE: &str = "gPoeSellerIdleAnim";
const SWING_STICK: &str = "gPoeSellerSwingStickAnim";

pub const BAKE: &str = "En_Gb/skel";
/// The bake's own segment for the env colour, set before the skeleton.
const SEG_ENV: u8 = 0x0B;
const SEG_SCROLL: u8 = 0x08;
const SEG_COLORS: u8 = 0x0B;

pub fn soul_bake(info: usize) -> String {
    format!("En_Gb/soul{info}")
}

/// `Gfx_TwoTexScroll(G_TX_RENDERTILE, 0, 0, 32, 64, 1, 0, (u32)(timerMultiplier * frameTimer) % 512, 32, 128)`.
fn soul_scroll(info: usize, frame_timer: i16) -> Vec<(u32, u32)> {
    let y = (CAGED_SOUL_INFO[info].3 as i32 * frame_timer as i32) as u32 % 512;
    gfx_two_tex_scroll(0, 0, 0, 32, 64, 1, 0, y, 32, 128)
}

/// The meshes `EnGb_Draw` draws: the skeleton in the lantern's env colour, and each caged soul.
pub fn bakes() -> Vec<MeshBake> {
    let mut v = vec![MeshBake {
        name: BAKE.into(),
        object: OBJECT.into(),
        segments: vec![(SEG_ENV, BakeSegment::DynamicColor { env: true, prim: false })],
        prelude: vec![SEG_ENV],
        body: BakeBody::Skeleton { file: OBJECT.into(), symbol: SKEL.into(), limbs: Vec::new() },
    }];
    v.extend(CAGED_SOUL_INFO.iter().enumerate().map(|(i, (prim, env, tex, _))| MeshBake {
        name: soul_bake(i),
        object: OBJECT.into(),
        segments: vec![
            (SEG_SCROLL, BakeSegment::Dynamic(soul_scroll(i, 0))),
            (0x09, BakeSegment::Texture { file: OBJECT.into(), symbol: (*tex).into() }),
            // gDPSetPrimColor(0x80, 0x80, ..), gDPSetEnvColor.
            (SEG_COLORS, BakeSegment::Commands(vec![(0xFA00_8080, u32::from_be_bytes(*prim)), (0xFB00_0000, u32::from_be_bytes(*env))])),
        ],
        prelude: vec![SEG_COLORS],
        body: BakeBody::DLists(vec![(OBJECT.into(), "gPoeSellerCagedSoulDL".into())]),
    }));
    v
}

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// `func_80A2F83C`.
    Idle,
    /// `func_80A2F94C`: his greeting.
    Greeting,
    /// `func_80A2F9C0`: a Poe's text.
    BuyingPoe,
    /// `func_80A2FA50`: a Big Poe's.
    BuyingBigPoe,
    /// `func_80A2FB40`: the 1,000 points' text.
    CardFull,
    /// `func_80A2FBB0`: the bottle offered.
    GivingBottle,
    /// `func_80A2FC0C`: the bottle's text.
    BottleGiven,
    /// `func_80A2FC70`: his stick.
    SwingingStick,
}

/// `EnGbCagedSoul`.
#[derive(Debug, Clone, Copy, Default)]
pub struct CagedSoul {
    pub info_idx: usize,
    /// `unk_1`: 0 coming out, 1 waiting (`unk_6` frames, then `unk_2`), 2 going in, 3 beaten back.
    pub state: u8,
    pub next_state: u8,
    /// `unk_3`: beaten back.
    pub hit: bool,
    pub rotate180: bool,
    pub timer: i16,
    pub translation: Vec3,
    /// `unk_14`: its place in the cage.
    pub base: Vec3,
    /// `unk_20`: how far out (of 60), `unk_24` its step, `unk_28` how far it comes.
    pub out: f32,
    pub step: f32,
    pub reach: f32,
}

pub struct EnGb {
    pub actor: Actor,
    pub bg: u16,
    pub skel: SkelAnimeStd,
    model: Model,
    pub action: Action,
    pub collider: ColliderCylinder,
    pub bottles_colliders: [ColliderCylinder; 3],
    light: Option<LightNode>,
    pub text_id: u16,
    pub frame_timer: i16,
    pub action_timer: i16,
    pub light_color: [u8; 4],
    pub caged_souls: [CagedSoul; 4],
}

impl EnGb {
    /// `EnGb_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        // sInitChain.
        actor.target_mode = ATTENTION_RANGE_6;
        actor.target_arrow_offset = 2200.0;
        let Some(model) = Model::load(play, PROFILE.name, (OBJECT, SKEL), &[IDLE, SWING_STICK].map(|a| (OBJECT, a))) else {
            actor.kill();
            return oot_game::spawn::Placeholder::init(actor, play);
        };
        let bg = set_bg_actor(play, &actor, OBJECT, "gPoeSellerCol", 0);
        let h = actor.home_pos;
        let light = play.light_ctx.insert_light(LightInfo::point_no_glow(h.x as i32 as i16, h.y as i32 as i16, h.z as i32 as i16, [255, 255, 255], 200));
        actor.shape_init(0.0, oot_game::shadow::ShadowDraw::Circle, 35.0);
        actor.scale = Vec3::splat(0.01);
        actor.col_chk_info.mass = MASS_IMMOVABLE;
        actor.speed_xz = 0.0;
        actor.velocity.y = 0.0;
        actor.gravity = -1.0;
        let action_timer = play.rand.zero_float(100.0) as i16 + 100;
        let mut caged_souls = [CagedSoul::default(); 4];
        for (s, pos) in caged_souls.iter_mut().zip(CAGED_SOUL_POSITIONS) {
            s.info_idx = (play.rand.zero_float(30.0) as i32 % 3) as usize;
            s.base = pos + actor.world_pos;
            s.translation = s.base;
            s.state = 1;
            s.timer = play.rand.zero_float(40.0) as i16;
            s.rotate180 = s.timer & 1 != 0;
            s.reach = 0.2;
        }
        let light_color = Self::flicker(play);
        actor.focus_pos = Self::world_matrix(&actor).mult_vec3f(Vec3::new(0.0, 0.0, 44.0)) + Vec3::Y * 62.5;
        let mut this = EnGb {
            actor,
            bg,
            skel: SkelAnimeStd::init_flex(model.skeleton.limbs.len(), Some(model.anim(IDLE))),
            model,
            action: Action::Idle,
            collider: ColliderCylinder::new(&CYLINDER_INIT),
            bottles_colliders: BOTTLES_CYLINDERS_INIT.map(|c| ColliderCylinder::new(&c)),
            light,
            text_id: 0,
            frame_timer: 0,
            action_timer,
            light_color,
            caged_souls,
        };
        this.set_text(play);
        Box::new(this)
    }

    /// `lightColor`: a random step between dim and bright, the green and blue through an s8.
    fn flicker(play: &mut PlayState) -> [u8; 4] {
        let rand = play.rand.zero_one();
        let c = |range: f32, base: i32| ((rand * range) as i32 as i8 as i32 + base) as u8;
        [c(30.0, 225), c(100.0, 155), c(160.0, 95), 200]
    }

    /// `Matrix_Translate(world.pos)`, `Matrix_RotateZYX(world.rot)`.
    fn world_matrix(a: &Actor) -> MtxF {
        let (p, r) = (a.world_pos, a.world_rot);
        let mut m = MtxF::IDENTITY;
        m.translate(p.x, p.y, p.z);
        m.rotate_zyx(r.x, r.y, r.z);
        m
    }

    /// `func_80A2F180`: his greeting.
    fn set_text(&mut self, play: &PlayState) {
        self.text_id = if play.save.get_inf_table(INFTABLE_B6) { 0x70F5 } else { 0x70F4 };
    }

    /// `func_80A2F608`: the cylinders' places.
    fn place_colliders(&mut self) {
        let m = Self::world_matrix(&self.actor);
        let at = |v: Vec3| {
            let p = m.mult_vec3f(v);
            [p.x as i32 as i16, p.y as i32 as i16, p.z as i32 as i16]
        };
        self.collider.dim.pos = at(Vec3::new(0.0, 0.0, 25.0));
        for (c, pos) in self.bottles_colliders.iter_mut().zip(BOTTLES_POSITIONS) {
            c.dim.pos = at(pos);
        }
    }

    /// `Animation_Change(&skelAnime, anim, 1, 0, last, mode, 0)`.
    fn change(&mut self, name: &str, mode: u8) {
        let anim = self.model.anim(name);
        let last = anim.last_frame();
        self.skel.change(anim, 1.0, 0.0, last, mode, 0.0);
    }

    /// `func_80A2F83C`.
    fn idle(&mut self, play: &mut PlayState) {
        // func_80A2F760: none beaten back.
        if !self.caged_souls.iter().any(|s| s.hit) {
            if self.action_timer != 0 {
                self.action_timer -= 1;
            } else {
                // func_80A2F7C0.
                self.change(SWING_STICK, ANIMMODE_ONCE);
                audio_play_actor_sfx2(play, NA_SE_EV_NALE_MAGIC);
                self.action = Action::SwingingStick;
                return;
            }
        }
        if process_talk_request(&mut self.actor) {
            match get_player_exchange_item_id(play) {
                EXCH_ITEM_NONE => {
                    self.set_text(play);
                    self.action = Action::Greeting;
                }
                EXCH_ITEM_BOTTLE_POE => {
                    set_player_text(play, 0x70F6);
                    self.action = Action::BuyingPoe;
                }
                EXCH_ITEM_BOTTLE_BIG_POE => {
                    set_player_text(play, 0x70F7);
                    self.action = Action::BuyingBigPoe;
                }
                // @bug (game): the module's doc.
                _ => {}
            }
        } else if self.actor.xz_dist_to_player < 100.0 {
            let a = self.actor.clone();
            offer_talk_exchange(play, &a, 100.0, EXCH_ITEM_BOTTLE_POE);
        }
    }

    /// A text of his read: talked to, and his greeting next. With `price`, the bottle emptied and paid.
    fn text_read(&mut self, play: &mut PlayState, price: Option<i16>) -> bool {
        if play.message_state() != TEXT_STATE_DONE || !play.message_should_advance() {
            return false;
        }
        play.save.set_inf_table(INFTABLE_B6);
        self.set_text(play);
        if let Some(price) = price {
            let ia_bottle = play.data.items.ap("BOTTLE");
            crate::player::player_update_bottle_held(play, ITEM_BOTTLE_EMPTY, ia_bottle);
            rupees_change_by(&mut play.save, price);
        }
        true
    }

    /// `func_80A2FA50`: a Big Poe sold, and its points.
    fn buying_big_poe(&mut self, play: &mut PlayState) {
        if !self.text_read(play, Some(50)) {
            return;
        }
        let points = &mut play.save.high_scores[HS_POE_POINTS as usize];
        *points += 100;
        if *points != 1000 {
            *points = (*points).min(1100);
            self.action = Action::Idle;
        } else {
            if let Some(p) = player_mut(play) {
                p.set_exchange_item_id(EXCH_ITEM_NONE);
            }
            self.text_id = 0x70F8;
            play.continue_textbox(self.text_id);
            self.action = Action::CardFull;
        }
    }

    fn offer_bottle(&self, play: &mut PlayState) {
        offer_get_item_range(play, &self.actor, GI_BOTTLE_EMPTY, 100.0, 10.0);
    }

    /// `func_80A2FC70`: the stick down at frame 18, and the souls back in; done, idle.
    fn swinging_stick(&mut self, play: &mut PlayState) {
        if self.skel.cur_frame == self.model.anims[SWING_STICK].last_frame() {
            self.change(IDLE, ANIMMODE_LOOP);
            self.action = Action::Idle;
        } else if self.skel.cur_frame == 18.0 {
            for s in &mut self.caged_souls {
                s.state = 3;
                s.hit = true;
            }
            self.action_timer = play.rand.zero_float(600.0) as i16 + 600;
            audio_play_actor_sfx2(play, NA_SE_EV_WOOD_HIT);
        }
    }

    /// `EnGb_UpdateCagedSouls`: each out of the cage a little further every time (0.2 more, to 1), and
    /// back; 60 up, or for the second and third to a side.
    fn update_caged_souls(&mut self, play: &mut PlayState) {
        let yaw = self.actor.world_rot.y;
        for (i, s) in self.caged_souls.iter_mut().enumerate() {
            match s.state {
                0 => {
                    approach_f(&mut s.out, 1.0, 0.02, s.step);
                    approach_f(&mut s.step, 1.0, 0.001, 1.0);
                    if s.reach - 0.01 <= s.out {
                        s.out = s.reach;
                        s.step = 0.0;
                        s.state = 1;
                        s.next_state = 2;
                        s.timer = 0;
                    }
                }
                1 => {
                    if s.timer != 0 {
                        s.timer -= 1;
                    } else {
                        s.hit = false;
                        s.step = 0.0;
                        s.state = s.next_state;
                    }
                }
                2 => {
                    approach_f(&mut s.out, 0.0, 0.02, s.step);
                    approach_f(&mut s.step, 1.0, 0.001, 1.0);
                    if s.out <= 0.01 {
                        s.reach = (s.reach + 0.2).min(1.0);
                        s.out = 0.0;
                        s.step = 0.0;
                        s.state = 1;
                        s.next_state = 0;
                        s.timer = 0;
                    }
                }
                _ => {
                    approach_f(&mut s.out, 0.0, 0.5, 1.0);
                    if s.out <= 0.01 {
                        s.reach = 0.2;
                        s.out = 0.0;
                        s.step = 0.0;
                        s.state = 1;
                        s.next_state = 0;
                        s.timer = play.rand.zero_float(60.0) as i16 + 60;
                    }
                }
            }
            let out = s.out * 60.0;
            s.translation = s.base
                + match i {
                    0 | 3 => Vec3::Y * out,
                    1 => Vec3::new(sin_s(yaw.wrapping_sub(0x4000)) * out, 0.0, cos_s(yaw.wrapping_sub(0x4000)) * out),
                    _ => Vec3::new(sin_s(yaw.wrapping_add(0x4000)) * out, 0.0, cos_s(yaw.wrapping_add(0x4000)) * out),
                };
        }
    }
}

impl ActorImpl for EnGb {
    actor_base!();

    /// `EnGb_Destroy`.
    fn destroy(&mut self, play: &mut PlayState) {
        play.light_ctx.remove_light(self.light.take());
        play.col.dyna.delete_bg_actor(self.bg);
    }
    fn dyna_bg_id(&self) -> Option<u16> {
        (self.bg != eng_collision::dyna::BG_ACTOR_MAX).then_some(self.bg)
    }

    /// `EnGb_Update`.
    fn update(&mut self, play: &mut PlayState) {
        self.frame_timer = self.frame_timer.wrapping_add(1);
        self.skel.update();
        match self.action {
            Action::Idle => self.idle(play),
            Action::Greeting => {
                if self.text_read(play, None) {
                    self.action = Action::Idle;
                }
            }
            Action::BuyingPoe => {
                if self.text_read(play, Some(10)) {
                    self.action = Action::Idle;
                }
            }
            Action::BuyingBigPoe => self.buying_big_poe(play),
            Action::CardFull => {
                if play.message_state() == TEXT_STATE_DONE && play.message_should_advance() {
                    self.offer_bottle(play);
                    self.action = Action::GivingBottle;
                }
            }
            Action::GivingBottle => {
                if actor_has_parent(&self.actor) {
                    self.actor.parent = None;
                    self.action = Action::BottleGiven;
                } else {
                    self.offer_bottle(play);
                }
            }
            Action::BottleGiven => {
                if play.message_state() == TEXT_STATE_DONE && play.message_should_advance() {
                    process_talk_request(&mut self.actor);
                    self.set_text(play);
                    self.action = Action::Idle;
                }
            }
            Action::SwingingStick => self.swinging_stick(play),
        }
        self.actor.text_id = self.text_id;
        self.place_colliders();
        play.collision_check_set_oc(&self.actor, 0, &mut self.collider);
        for (i, c) in self.bottles_colliders.iter_mut().enumerate() {
            play.collision_check_set_oc(&self.actor, i as u8 + 1, c);
        }
        self.light_color = Self::flicker(play);
        self.update_caged_souls(play);
    }

    /// `EnGb_Draw`'s light.
    fn draw_update(&mut self, play: &mut PlayState) {
        let (p, c) = (self.actor.world_pos, self.light_color);
        play.light_ctx.set_info(self.light, LightInfo::point_no_glow(p.x as i32 as i16, p.y as i32 as i16, p.z as i32 as i16, [c[0], c[1], c[2]], c[3] as i16));
    }

    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        rs.joints = Some(eng_anim::anim::JointTable { rot: self.skel.joint_table.clone(), face: 0 });
        rs.values = self.caged_souls.iter().flat_map(|s| s.translation.to_array()).collect();
        rs.switches = vec![u32::from_be_bytes(self.light_color), self.frame_timer as u16 as u32];
        rs
    }

    /// `EnGb_Draw`, `EnGb_DrawCagedSouls`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, view: &ViewInfo, out: &mut DrawOut) {
        let Some(joints) = &rs.joints else { return };
        let [r, g, b, _] = rs.switches[0].to_be_bytes();
        let mut sv = SegmentValues::default();
        sv.env[SEG_ENV as usize] = Some([r, g, b, 255]);
        let with = |sv: SegmentValues| DrawParams { segments: Some(sv), ..Default::default() };
        out.opa.push(DrawCmd { mesh: MeshKey::named(keys::bake(BAKE)), transform: actor_draw_matrix(rs), bones: self.model.skeleton.pose(joints), params: with(sv) });
        for (s, pos) in self.caged_souls.iter().zip(rs.values.chunks_exact(3)) {
            let mut m = oot_game::draw::replace_rotation(Mat4::from_translation(Vec3::from_slice(pos)), view.billboard);
            if s.rotate180 {
                m *= Mat4::from_rotation_y(std::f32::consts::PI);
            }
            let mut sv = SegmentValues::default();
            sv.read(SEG_SCROLL, &soul_scroll(s.info_idx, rs.switches[1] as u16 as i16));
            out.xlu.push(DrawCmd { mesh: MeshKey::named(keys::bake(&soul_bake(s.info_idx))), transform: m * Mat4::from_scale(Vec3::new(0.007, 0.007, 1.0)), bones: Vec::new(), params: with(sv) });
        }
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        match id {
            0 => Some(ColliderMut::Cylinder(&mut self.collider)),
            _ => self.bottles_colliders.get_mut(id as usize - 1).map(ColliderMut::Cylinder),
        }
    }
}
