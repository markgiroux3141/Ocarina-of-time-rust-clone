//! `En_Ossan` (`ovl_En_Ossan/z_en_ossan.c`): a shopkeeper, with his shelves (`En_Tana`) and what's on
//! them (`En_GirlA`).
//!
//! In the original which shop it is says what's sold, what the owner talks about and when he's there,
//! and the shop's room is made to fit: its shelves are an actor of their own, and its second camera
//! looks at them. Here a shopkeeper brings his shelves and stands behind them wherever he's placed:
//!
//! - **`sells`** is what's on the shelves (`kit_world::shop`). What has a `when` is looked at again
//!   each time Link has done shopping.
//! - **`welcome`** is what he says first, `talks` his conversation once Link chooses to talk to the
//!   owner: it's had in the shop's own open box (`Talking::open`).
//! - **`counter`** is which shelves (`sShelfDLists`, `sStoneTextures`).
//! - The camera that browses is where the original's shops have theirs, in front of the shelves
//!   (`PlayState::browse_shelves`), whatever the place's own cameras are.
//!
//! Shopping goes as in the original:
//! 1. Link talks to him from within 100 (`Actor_OfferTalk`), and is hidden while the shop has the
//!    message box (`YREG(31)`): the welcome, then 0x83, "Talk to the owner" or "Quit", with the stick
//!    prompts either side.
//! 2. The stick left or right turns the camera 30 degrees to that shelf and moves the cursor there;
//!    what's under it is described, and past the end the camera turns back.
//! 3. A takes it off the shelf with its buy prompt. "Buy" asks `Good::buy`: not enough rupees (0x85), not
//!    now (0x86), an empty bottle needed (0x96), "Thanks a lot!" (0x84) for what he knows, or, the first
//!    of a kind, the get-item flow, after which the price is paid and 0x6B asks whether he wants
//!    something else.
//! 4. B, "Quit" or "No" end it.
//!
//! The original's shops have a counter in the room between him and Link. Here nothing may be, so he and
//! his shelves stand in Link's way themselves.
//!
//! The Happy Mask Shop's lending, the Goron shop's bombs that are only on display and the Hylian
//! Shield's discount for Zelda's letter aren't here.

use std::sync::Arc;

use eng_anim::skeleton::Skeleton;
use eng_gfx::{DrawCmd, MeshKey};
use eng_math::{approach_f, step_to_s};
use glam::Vec3;
use kit_project::{Board, Fact, Kind, Prefab, REMEMBERED, Setting};
use kit_world::actor::{ACTOR_FLAG_ATTENTION_ENABLED, ACTOR_FLAG_FRIENDLY, ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor, UPDBGCHECKINFO_FLAG_0, UPDBGCHECKINFO_FLAG_2};
use kit_world::actor_ctx::{ACTORCAT_NPC, ActorHandle, ActorImpl};
use kit_world::audio::sfx::{NA_SE_SY_CURSOR, NA_SE_SY_DECIDE, NA_SE_SY_ERROR, NA_SE_SY_MESSAGE_PASS};
use kit_world::collision_check::{ColliderCylinder, ColliderMut, MASS_IMMOVABLE};
use kit_world::conversation::{TALKED, Talking};
use kit_world::interface::{DO_ACTION_DECIDE, DO_ACTION_NEXT, change_alpha};
use kit_world::message::*;
use kit_world::pack::keys;
use kit_world::play::{DrawOut, PlayState, RenderState, ViewInfo};
use kit_world::shop::{Bought, SOLD};
use kit_world::skelanime_std::*;
use kit_world::sprite::Sprite;
use kit_world::things::{Thing, ThingKind};

use crate::en_elf::FAIRY_KOKIRI;
use crate::en_girla::EnGirlA;
use crate::en_tana;
use crate::helpers::bump;

/// `ACTOR_EN_OSSAN` (`actor_table.h`).
pub const ACTOR_EN_OSSAN: i16 = 0x003D;
/// `ACTOR_EN_ELF`: the Kokiri shopkeeper's fairy.
const ACTOR_EN_ELF: i16 = 0x0018;

/// `welcome` and the owner's talk, if they're left out.
const WELCOME: u16 = 0x9E;

/// A shopkeeper: his skeleton, his one looped animation, his eyes on segment 0x08.
struct Keeper {
    skel: (&'static str, &'static str),
    anim: (&'static str, &'static str),
    /// `En_Ossan/{bake}_eye{n}`: he's baked with each eye.
    bake: &'static str,
    /// The head's limb, if he turns it to Link.
    head: Option<usize>,
    /// `sShopkeeperScale`.
    scale: f32,
    /// `sShopkeeperPositionOffsets`: how far in front of where he's spawned he stands.
    before: f32,
    /// How far in front of him the shelves are, and how much higher.
    shelves: [f32; 2],
}

const KEEPERS: [Keeper; 7] = [
    Keeper { skel: ("object_km1", "gKm1Skel"), anim: ("object_masterkokiri", "object_masterkokiri_Anim_0004A8"), bake: "kokiri", head: None, scale: 0.01, before: 33.0, shelves: [6.0, 0.0] },
    Keeper { skel: ("object_ds2", "object_ds2_Skel_004258"), anim: ("object_ds2", "object_ds2_Anim_0002E4"), bake: "object_ds2", head: None, scale: 0.011, before: 31.0, shelves: [9.0, 0.0] },
    Keeper { skel: ("object_rs", "gBombchuShopkeeperSkel"), anim: ("object_rs", "gBombchuShopkeeperIdleAnim"), bake: "object_rs", head: None, scale: 0.0105, before: 31.0, shelves: [9.0, 0.0] },
    Keeper { skel: ("object_ossan", "gObjectOssanSkel"), anim: ("object_ossan", "gObjectOssanAnim_000338"), bake: "object_ossan", head: Some(8), scale: 0.01, before: 0.0, shelves: [40.0, 0.0] },
    Keeper { skel: ("object_zo", "gZoraSkel"), anim: ("object_masterzoora", "gZoraShopkeeperAnim"), bake: "zora", head: Some(15), scale: 0.01, before: 36.0, shelves: [4.0, 0.0] },
    Keeper { skel: ("object_oF1d_map", "gGoronSkel"), anim: ("object_mastergolon", "gGoronShopkeeperAnim"), bake: "object_oF1d_map", head: None, scale: 0.01, before: 15.0, shelves: [25.0, 0.0] },
    Keeper { skel: ("object_os", "gHappyMaskSalesmanSkel"), anim: ("object_os", "gHappyMaskSalesmanIdleAnim"), bake: "object_os", head: None, scale: 0.01, before: 26.0, shelves: [2.0, -1.0] },
];

const KOKIRI: usize = 0;
const MASK_SALESMAN: usize = 6;

const fn settings(counter: &'static [&'static str]) -> [Setting; 6] {
    [
        Setting::new("sells", Kind::Goods, "what's on the shelves: the upper row from left to right, then the lower; null leaves a spot empty"),
        Setting::new("welcome", Kind::Text(Board::Talk), "what they say as Link comes to them; left out, the original's welcome"),
        Setting::new("talks", Kind::Talk, "what they say once he chooses to talk to the owner"),
        Setting::new("counter", Kind::Choice(counter), "the shelves"),
        Setting::new("fairy", Kind::YesNo(false), "a fairy is with them"),
        REMEMBERED,
    ]
}
const KOKIRI_SETTINGS: &[Setting] = &{
    let mut s = settings(en_tana::WOODEN);
    s[4] = Setting::new("fairy", Kind::YesNo(true), "their fairy is with them");
    s
};
const WOODEN: &[Setting] = &settings(en_tana::WOODEN);
const FIRST_STONE: &[Setting] = &settings(en_tana::FIRST_STONE);
const SECOND_STONE: &[Setting] = &settings(en_tana::SECOND_STONE);
const FACTS: &[Fact] = &{
    let mut all = [Fact::new(TALKED, "Link has heard them out"); 1 + SOLD.len()];
    let mut i = 0;
    while i < SOLD.len() {
        all[i + 1] = Fact::new(SOLD[i], "how many of what's in this spot on the shelves Link has bought");
        i += 1;
    }
    all
};

const fn keeper(name: &'static str, about: &'static str, settings: &'static [Setting], needs: &'static [&'static str], look: usize) -> ThingKind {
    ThingKind {
        prefab: Prefab { name, about, settings, facts: FACTS, acts: &[] },
        id: ACTOR_EN_OSSAN,
        category: ACTORCAT_NPC,
        flags: ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_FRIENDLY | ACTOR_FLAG_UPDATE_CULLING_DISABLED,
        // They come at once, and stand up once they're loaded.
        object: "gameplay_keep",
        needs,
        look,
        init: EnOssan::init,
    }
}

pub static KINDS: [ThingKind; 7] = [
    keeper("people/kokiri_shopkeeper", "the Kokiri shopkeeper behind their shelves, who sells what they're told to", KOKIRI_SETTINGS, &["object_km1", "object_masterkokirihead", "object_masterkokiri", "object_shop_dungen"], KOKIRI),
    keeper("people/potion_shopkeeper", "the potion shops' keeper behind their shelves", WOODEN, &["object_ds2", "object_shop_dungen"], 1),
    keeper("people/bombchu_shopkeeper", "the Bombchu shop's keeper behind their shelves", WOODEN, &["object_rs", "object_shop_dungen"], 2),
    keeper("people/bazaar_shopkeeper", "the bazaar's keeper behind their shelves", WOODEN, &["object_ossan", "object_shop_dungen"], 3),
    keeper("people/zora_shopkeeper", "a Zora shopkeeper behind their shelves", SECOND_STONE, &["object_zo", "object_masterzoora", "object_shop_dungen"], 4),
    keeper("people/goron_shopkeeper", "a Goron shopkeeper behind their shelves", FIRST_STONE, &["object_oF1d_map", "object_mastergolon", "object_shop_dungen"], 5),
    keeper("people/mask_shopkeeper", "the Happy Mask Salesman, behind his shelves, who sells like any other", WOODEN, &["object_os", "object_shop_dungen"], MASK_SALESMAN),
];

/// Where the camera is that browses, from the shelves.
const EYE: Vec3 = Vec3::new(0.0, 60.0, 60.0);
/// The spots on the shelves (`SHOPKEEPER_STORES`):
/// ```text
/// 7 5  1 3
/// 6 4  0 2
/// ```
/// (the right shelf is 0 to 3, the bottom row the even ones).
const SPOTS: [Vec3; 8] = [
    Vec3::new(50.0, 52.0, -20.0),
    Vec3::new(50.0, 76.0, -20.0),
    Vec3::new(80.0, 52.0, -3.0),
    Vec3::new(80.0, 76.0, -3.0),
    Vec3::new(-50.0, 52.0, -20.0),
    Vec3::new(-50.0, 76.0, -20.0),
    Vec3::new(-80.0, 52.0, -3.0),
    Vec3::new(-80.0, 76.0, -3.0),
];
/// Which of `sells`, read from the upper left on, is in each spot.
const READS: [usize; 8] = [6, 2, 7, 3, 5, 1, 4, 0];

// `EnOssanState`: the ones there are here, with the original's numbers.
pub const OSSAN_STATE_IDLE: u8 = 0;
pub const OSSAN_STATE_START_CONVERSATION: u8 = 1;
pub const OSSAN_STATE_FACING_SHOPKEEPER: u8 = 2;
pub const OSSAN_STATE_TALKING_TO_SHOPKEEPER: u8 = 3;
pub const OSSAN_STATE_LOOK_SHELF_LEFT: u8 = 4;
pub const OSSAN_STATE_LOOK_SHELF_RIGHT: u8 = 5;
pub const OSSAN_STATE_BROWSE_LEFT_SHELF: u8 = 6;
pub const OSSAN_STATE_BROWSE_RIGHT_SHELF: u8 = 7;
pub const OSSAN_STATE_LOOK_SHOPKEEPER: u8 = 8;
pub const OSSAN_STATE_SELECT_ITEM: u8 = 9;
pub const OSSAN_STATE_CANT_GET_ITEM: u8 = 14;
pub const OSSAN_STATE_GIVE_ITEM_FANFARE: u8 = 15;
pub const OSSAN_STATE_ITEM_PURCHASED: u8 = 16;
pub const OSSAN_STATE_CONTINUE_SHOPPING_PROMPT: u8 = 17;
pub const OSSAN_STATE_QUICK_BUY: u8 = 23;

/// `CURSOR_INVALID`.
const CURSOR_INVALID: u8 = 0xFF;

/// `sItemShelfRot`: each slot's yaw on the shelves.
const ITEM_SHELF_ROT: [u16; 8] = [0xEAAC, 0xEAAC, 0xEAAC, 0xEAAC, 0x1554, 0x1554, 0x1554, 0x1554];

/// `sSelectedItemPosition`: where a chosen item moves to (right shelf, left shelf).
const SELECTED_ITEM_POSITION: [Vec3; 2] = [Vec3::new(17.0, 58.0, 30.0), Vec3::new(-17.0, 58.0, 30.0)];

/// The cursor and the stick prompts' sprites (`EnOssan_DrawCursor`,
/// `EnOssan_DrawStickDirectionPrompts`).
const CURSOR_SPRITE: &str = "En_Ossan/cursor";
const ARROW_SPRITE: &str = "En_Ossan/arrow";
const STICK_SPRITE: &str = "En_Ossan/stick";

/// `StickDirectionPrompt`.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct StickDirectionPrompt {
    pub stick_color: [u32; 4],
    pub stick_tex_x: f32,
    pub stick_tex_y: f32,
    pub arrow_color: [u32; 4],
    pub arrow_tex_x: f32,
    pub arrow_tex_y: f32,
    pub z: f32,
    pub is_enabled: bool,
}

impl StickDirectionPrompt {
    /// `EnOssan_InitActionFunc`'s setup, with the stick's and the arrow's x.
    fn new(stick_tex_x: f32, arrow_tex_x: f32) -> Self {
        StickDirectionPrompt { stick_color: [200, 200, 200, 180], stick_tex_x, stick_tex_y: 95.0, arrow_color: [255, 255, 0, 200], arrow_tex_x, arrow_tex_y: 91.0, z: 1.0, is_enabled: false }
    }
}

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// `EnOssan_InitActionFunc`: waiting for the objects and the shelves.
    Init,
    /// `EnOssan_MainActionFunc`.
    Main,
}

/// `blinkFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Blink {
    /// `EnOssan_WaitForBlink`.
    Wait,
    /// `EnOssan_Blink`.
    Blink,
}

pub struct EnOssan {
    pub actor: Actor,
    thing: Arc<Thing>,
    talking: Talking,
    collider: ColliderCylinder,
    /// This is him (`cur_actor`).
    me: Option<ActorHandle>,
    pub skel: Option<SkelAnimeStd>,
    pub skeleton: Option<Arc<Skeleton>>,
    pub action: Action,
    pub timer: i16,
    pub delay_timer: i16,
    pub head_rot: i16,
    pub head_target_rot: i16,
    pub eye_texture_idx: i16,
    pub blink_timer: i16,
    pub blink: Blink,
    pub state_flag: u8,
    pub temp_state_flag: u8,
    pub shelf_slots: [Option<ActorHandle>; 8],
    pub shelves: Option<ActorHandle>,
    pub stick_accum_x: i32,
    pub stick_accum_y: i32,
    pub move_horizontal: bool,
    pub move_vertical: bool,
    pub cursor_x: f32,
    pub cursor_y: f32,
    pub cursor_z: f32,
    pub cursor_color: [u32; 4],
    pub cursor_anim_tween: f32,
    pub cursor_anim_state: u8,
    pub draw_cursor: u8,
    pub cursor_index: u8,
    pub stick_left_prompt: StickDirectionPrompt,
    pub stick_right_prompt: StickDirectionPrompt,
    pub arrow_anim_tween: f32,
    pub stick_anim_tween: f32,
    pub arrow_anim_state: u8,
    pub stick_anim_state: u8,
    pub shop_item_selected_tween: f32,
    /// `cameraFaceAngle`, in degrees.
    pub camera_face_angle: f32,
}

/// Runs `f` on shelf item `h` with the play state (the item is taken out of the actor context
/// meanwhile, as the C calls its functions with both).
fn with_item<R>(play: &mut PlayState, h: Option<ActorHandle>, f: impl FnOnce(&mut EnGirlA, &mut PlayState) -> R) -> Option<R> {
    let h = h?;
    let mut a = play.actors.take(h)?;
    let r = a.as_any_mut().downcast_mut::<EnGirlA>().map(|g| f(g, play));
    play.actors.put_back(h, a);
    r
}

impl EnOssan {
    /// `EnOssan_Init`.
    pub fn init(actor: Actor, play: &mut PlayState, thing: Arc<Thing>) -> Box<dyn ActorImpl> {
        let mut o = EnOssan {
            actor,
            talking: Talking::new(&thing, "talks"),
            thing,
            collider: ColliderCylinder::new(&bump(20, 60)),
            me: None,
            skel: None,
            skeleton: None,
            action: Action::Init,
            timer: 0,
            delay_timer: 0,
            head_rot: 0,
            head_target_rot: 0,
            eye_texture_idx: 0,
            blink_timer: 0,
            blink: Blink::Wait,
            state_flag: OSSAN_STATE_IDLE,
            temp_state_flag: 0,
            shelf_slots: [None; 8],
            shelves: None,
            stick_accum_x: 0,
            stick_accum_y: 0,
            move_horizontal: false,
            move_vertical: false,
            cursor_x: 0.0,
            cursor_y: 0.0,
            cursor_z: 0.0,
            cursor_color: [0; 4],
            cursor_anim_tween: 0.0,
            cursor_anim_state: 0,
            draw_cursor: 0,
            cursor_index: 0,
            stick_left_prompt: StickDirectionPrompt::default(),
            stick_right_prompt: StickDirectionPrompt::default(),
            arrow_anim_tween: 0.0,
            stick_anim_tween: 0.0,
            arrow_anim_state: 0,
            stick_anim_state: 0,
            shop_item_selected_tween: 0.0,
            camera_face_angle: 0.0,
        };
        let k = o.keeper();
        // The original's is behind where he stands, until he's set up.
        let at = o.turned(o.actor.world_pos, Vec3::new(0.0, 0.0, -k.before));
        let shelves = o.turned(o.actor.world_pos, Vec3::new(0.0, k.shelves[1], k.shelves[0]));
        (o.actor.world_pos, o.actor.home_pos) = (at, at);
        (o.actor.focus_pos, o.actor.shape_feet_pos) = (at, [at; 2]);
        match play.spawn_thing(&o.thing.member(en_tana::chosen(&o.thing), o.actor.room), shelves, [0, o.actor.shape_rot.y, 0]) {
            Ok(h) => o.shelves = Some(h),
            Err(e) => {
                log::warn!("{}'s shelves: {e:?}", o.thing.name);
                o.actor.kill();
            }
        }
        // Actor_ProcessInitChain: targetMode 2, targetArrowOffset 500.
        o.actor.target_mode = 2;
        o.actor.target_arrow_offset = 500.0;
        Box::new(o)
    }

    fn keeper(&self) -> &'static Keeper {
        &KEEPERS[self.thing.kind.look]
    }

    /// `off` from `pos`, turned as he is.
    fn turned(&self, pos: Vec3, off: Vec3) -> Vec3 {
        let (s, c) = (self.actor.shape_rot.y as f32 * (std::f32::consts::PI / 0x8000 as f32)).sin_cos();
        pos + Vec3::new(off.x * c + off.z * s, off.y, off.z * c - off.x * s)
    }

    fn shelves_at(&self, play: &PlayState) -> Option<Vec3> {
        self.shelves.and_then(|h| play.actors.actor(h)).map(|a| a.world_pos)
    }

    /// `EnOssan_AreShopkeeperObjectsLoaded`.
    fn are_shopkeeper_objects_loaded(&self, play: &PlayState) -> bool {
        let Some(assets) = &play.assets else { return false };
        self.thing.kind.needs.iter().all(|o| assets.scenes.object_id(o).and_then(|o| play.object_ctx.get_index(o)).is_some_and(|b| play.object_ctx.is_loaded(b)))
    }

    /// `EnOssan_InitActionFunc`: once the objects are in and the shopkeeper set up behind
    /// his shelves, what he sells on them, and `EnOssan_MainActionFunc`.
    fn init_action_func(&mut self, play: &mut PlayState) {
        if !self.are_shopkeeper_objects_loaded(play) {
            return;
        }
        self.actor.flags &= !ACTOR_FLAG_UPDATE_CULLING_DISABLED;
        let k = self.keeper();
        self.me = play.cur_actor;
        self.actor.obj_bank_index = play.assets.as_ref().and_then(|a| a.scenes.object_id(k.skel.0)).and_then(|o| play.object_ctx.get_index(o));
        self.actor.world_pos = self.turned(self.actor.world_pos, Vec3::new(0.0, 0.0, k.before));
        self.actor.shape_init(0.0, kit_world::shadow::ShadowDraw::Circle, 20.0);
        // sInitFuncs[params].
        if !self.init_skeleton(play, k) {
            return;
        }
        if self.thing.settings.yes("fairy") {
            let pos = self.actor.world_pos;
            if let Err(e) = play.actor_spawn_as_child(&mut self.actor, ACTOR_EN_ELF, pos, [0; 3], FAIRY_KOKIRI) {
                log::debug!("En_Ossan's fairy: {e:?}");
            }
        }
        self.actor.text_id = self.welcome();
        self.cursor_x = 100.0;
        self.cursor_y = 100.0;
        self.actor.col_chk_info.mass = MASS_IMMOVABLE;
        self.actor.col_chk_info.cyl_radius = 50;
        self.state_flag = OSSAN_STATE_IDLE;
        self.stick_accum_x = 0;
        self.stick_accum_y = 0;
        self.cursor_index = 0;
        self.cursor_z = 1.5;
        self.cursor_color = [0, 255, 80, 255];
        self.cursor_anim_tween = 0.0;
        self.cursor_anim_state = 0;
        self.draw_cursor = 0;
        self.stick_left_prompt = StickDirectionPrompt::new(49.0, 33.0);
        self.stick_right_prompt = StickDirectionPrompt::new(274.0, 290.0);
        self.arrow_anim_state = 0;
        self.stick_anim_state = 0;
        self.arrow_anim_tween = 0.0;
        self.stick_anim_tween = 0.0;
        self.shop_item_selected_tween = 0.0;
        self.actor.scale = Vec3::splat(k.scale);
        self.stock(play);
        self.head_rot = 0;
        self.head_target_rot = 0;
        self.blink_timer = 20;
        self.eye_texture_idx = 0;
        self.blink = Blink::Wait;
        self.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
        self.action = Action::Main;
    }

    /// `EnOssan_InitKokiriShopkeeper` and the others: the skeleton playing its one animation looped.
    fn init_skeleton(&mut self, play: &mut PlayState, k: &Keeper) -> bool {
        let Some(assets) = play.assets.clone() else { return false };
        let loaded = assets.skeleton(k.skel.0, k.skel.1).and_then(|s| Ok((s, assets.animation(k.anim.0, k.anim.1)?)));
        let (skeleton, anim) = match loaded {
            Ok(x) => x,
            Err(e) => {
                log::error!("En_Ossan: {e:#}");
                self.actor.kill();
                return false;
            }
        };
        let mut skel = SkelAnimeStd::init_flex(skeleton.limbs.len(), None);
        let last = anim.last_frame();
        skel.change(anim, 1.0, 0.0, last, ANIMMODE_LOOP, 0.0);
        self.skel = Some(skel);
        self.skeleton = Some(skeleton);
        true
    }

    /// `EnOssan_SpawnItemsOnShelves`: puts on the shelves what isn't there and should be, and takes off
    /// what shouldn't.
    fn stock(&mut self, play: &mut PlayState) {
        let Some(shelves) = self.shelves_at(play) else { return };
        for (i, read) in READS.into_iter().enumerate() {
            let Some(Some(good)) = self.thing.goods.get(read) else { continue };
            let wanted = good.when.as_ref().is_none_or(|w| play.holds(Some(w)));
            match self.shelf_slots[i] {
                Some(h) if !wanted => {
                    play.delete_actor(h);
                    self.shelf_slots[i] = None;
                }
                None if wanted => {
                    let at = self.turned(shelves, SPOTS[i]);
                    let one = self.thing.selling(&crate::en_girla::GOOD, self.actor.room, good.clone());
                    match play.spawn_thing(&one, at, [0, self.actor.shape_rot.y.wrapping_add(ITEM_SHELF_ROT[i] as i16), 0]) {
                        Ok(h) => {
                            self.shelf_slots[i] = Some(h);
                            if let Some(g) = play.actors.downcast_mut::<EnGirlA>(h) {
                                g.keeper = self.me;
                            }
                        }
                        Err(e) => log::warn!("{}'s {}: {e:?}", self.thing.name, good.item),
                    }
                }
                _ => {}
            }
        }
    }

    fn welcome(&self) -> u16 {
        self.thing.text("welcome").unwrap_or(WELCOME)
    }

    /// The words in the box have been read: they wait (`{EVENT}`), or there are no more.
    fn read(play: &mut PlayState) -> bool {
        matches!(play.message_state(), TEXT_STATE_EVENT | TEXT_STATE_DONE) && play.message_should_advance()
    }

    /// The camera at the shelves (`Play_SetShopBrowsingViewpoint`, or at once `Play_SetViewpoint`), or
    /// back.
    fn browse(&self, play: &mut PlayState, now: bool) {
        if let Some(shelves) = self.shelves_at(play) {
            play.browse_shelves(self.turned(shelves, EYE), self.actor.shape_rot.y.wrapping_add(i16::MIN), now);
        }
    }

    /// `EnOssan_UpdateCameraDirection`: the browsing camera's turn (`Camera_SetCameraData(cam,
    /// 0xC, NULL, NULL, cameraFaceAngle, 0, 0)`: `data2` the angle as an s16, `data3` 0).
    fn update_camera_direction(&mut self, play: &mut PlayState, camera_face_angle: f32) {
        self.camera_face_angle = camera_face_angle;
        play.game_camera.set_camera_data(0xC, camera_face_angle as i32 as i16, 0);
    }

    /// `EnOssan_UpdateCursorPos`: the cursor on the selected item's screen position.
    fn update_cursor_pos(&mut self, play: &PlayState) {
        if let Some(a) = self.slot_actor(play, self.cursor_index) {
            let (x, y) = kit_world::target::actor_screen_pos(play.view_proj, a);
            self.cursor_x = x as f32;
            self.cursor_y = y as f32;
        }
    }

    fn slot(&self, i: u8) -> Option<ActorHandle> {
        self.shelf_slots.get(i as usize).copied().flatten()
    }

    fn slot_actor<'a>(&self, play: &'a PlayState, i: u8) -> Option<&'a Actor> {
        self.slot(i).and_then(|h| play.actors.actor(h))
    }

    fn slot_item<'a>(&self, play: &'a PlayState, i: u8) -> Option<&'a EnGirlA> {
        self.slot(i).and_then(|h| play.actors.downcast::<EnGirlA>(h))
    }

    /// The selected item's description (`shelfSlots[cursorIndex]->actor.textId`).
    fn selected_text(&self, play: &PlayState) -> u16 {
        self.slot_actor(play, self.cursor_index).map(|a| a.text_id).unwrap_or(0)
    }

    fn set_player_hidden(play: &mut PlayState, hidden: bool) {
        /// `PLAYER_STATE2_29`.
        const STATE2_29: u32 = 1 << 29;
        if let Some(p) = play.player.and_then(|h| play.actors.get_mut(h)).and_then(|p| p.as_player_mut()) {
            if hidden { p.change_state_flags2(STATE2_29, 0) } else { p.change_state_flags2(0, STATE2_29) }
        }
    }

    /// `EnOssan_EndInteraction`: the box closes, Link is back, the camera on its fixed view.
    fn end_interaction(&mut self, play: &mut PlayState) {
        // "End of conversation!"
        play.msg_ctx.yreg_31 = 0;
        kit_world::npc::process_talk_request(&mut self.actor);
        play.msg_ctx.msg_mode = MSGMODE_TEXT_CLOSING;
        play.msg_ctx.state_timer = 4;
        Self::set_player_hidden(play, false);
        play.leave_shelves();
        change_alpha(&mut play.save, 50);
        self.draw_cursor = 0;
        self.stick_left_prompt.is_enabled = false;
        self.stick_right_prompt.is_enabled = false;
        self.update_camera_direction(play, 0.0);
        self.actor.text_id = self.welcome();
        self.state_flag = OSSAN_STATE_IDLE;
        self.stock(play);
    }

    /// `EnOssan_TestEndInteraction`: B ends it.
    fn test_end_interaction(&mut self, play: &mut PlayState) -> bool {
        if play.input.press.held(eng_input::pad::BTN_B) {
            self.end_interaction(play);
            return true;
        }
        false
    }

    /// `EnOssan_TestCancelOption`: B goes back to the item's description.
    fn test_cancel_option(&mut self, play: &mut PlayState) -> bool {
        if play.input.press.held(eng_input::pad::BTN_B) {
            self.state_flag = self.temp_state_flag;
            let t = self.selected_text(play);
            play.continue_textbox(t);
            return true;
        }
        false
    }

    /// `EnOssan_SetStateStartShopping`.
    fn set_state_start_shopping(&mut self, play: &mut PlayState, skip_hello_state: bool) {
        play.msg_ctx.yreg_31 = 1;
        self.head_rot = 0;
        self.head_target_rot = 0;
        play.interface_ctx.set_do_action(DO_ACTION_NEXT);
        self.update_camera_direction(play, 0.0);
        if !skip_hello_state {
            self.state_flag = OSSAN_STATE_START_CONVERSATION;
        } else {
            self.start_shopping(play);
        }
    }

    /// `EnOssan_StartShopping`: facing the shopkeeper, 0x83's choice with both prompts.
    fn start_shopping(&mut self, play: &mut PlayState) {
        self.state_flag = OSSAN_STATE_FACING_SHOPKEEPER;
        play.continue_textbox(0x83);
        play.interface_ctx.set_do_action(DO_ACTION_DECIDE);
        self.stick_right_prompt.is_enabled = true;
        self.stick_left_prompt.is_enabled = true;
        self.update_camera_direction(play, 0.0);
    }

    /// `EnOssan_ChooseTalkToOwner`.
    fn choose_talk_to_owner(&mut self, play: &mut PlayState) {
        self.state_flag = OSSAN_STATE_TALKING_TO_SHOPKEEPER;
        // sShopkeeperTalkOwner.
        if !self.talking.open(play, &self.thing) {
            play.continue_textbox(self.welcome());
        }
        play.interface_ctx.set_do_action(DO_ACTION_DECIDE);
        self.stick_left_prompt.is_enabled = false;
        self.stick_right_prompt.is_enabled = false;
    }

    /// `EnOssan_SetLookToShopkeeperFromShelf`.
    fn set_look_to_shopkeeper_from_shelf(&mut self, play: &mut PlayState) {
        play.audio.play_sfx_centered(NA_SE_SY_CURSOR);
        self.draw_cursor = 0;
        self.state_flag = OSSAN_STATE_LOOK_SHOPKEEPER;
    }

    /// `EnOssan_State_Idle`: facing Link, offering to talk within 100.
    fn state_idle(&mut self, play: &mut PlayState) {
        self.head_target_rot = self.actor.yaw_towards_player.wrapping_sub(self.actor.shape_rot.y);
        if kit_world::npc::process_talk_request(&mut self.actor) {
            // "Start conversation!!"
            Self::set_player_hidden(play, true);
            self.browse(play, false);
            self.set_state_start_shopping(play, false);
        } else if self.actor.xz_dist_to_player < 100.0 {
            let a = self.actor.clone();
            kit_world::npc::offer_talk(play, &a, 100.0);
        }
    }

    /// `EnOssan_UpdateJoystickInputState`: the stick's tilt past 30 accumulated per direction
    /// (up to 2000), a move on a fresh tilt or a reversal.
    fn update_joystick_input_state(&mut self, play: &PlayState) {
        let (stick_x, stick_y) = (play.input.rel.stick_x as i32, play.input.rel.stick_y as i32);
        self.move_horizontal = false;
        self.move_vertical = false;
        let axis = |accum: &mut i32, stick: i32, moved: &mut bool| {
            if *accum == 0 {
                if !(-30..=30).contains(&stick) {
                    *accum = stick;
                    *moved = true;
                }
            } else if (-30..=30).contains(&stick) {
                *accum = 0;
            } else if *accum * stick < 0 {
                *accum = stick;
                *moved = true;
            } else {
                *accum = (*accum + stick).clamp(-2000, 2000);
            }
        };
        axis(&mut self.stick_accum_x, stick_x, &mut self.move_horizontal);
        axis(&mut self.stick_accum_y, stick_y, &mut self.move_vertical);
    }

    /// `EnOssan_SetCursorIndexFromNeutral`: the first item of a shelf (`shelf_offset` 0 the
    /// right, 4 the left), on the cursor's row first.
    fn set_cursor_index_from_neutral(&self, shelf_offset: u8) -> u8 {
        let top = (shelf_offset + 1..shelf_offset + 4).step_by(2);
        let bottom = (shelf_offset..shelf_offset + 4).step_by(2);
        let order: Vec<u8> = if self.cursor_index & 1 != 0 { top.chain(bottom).collect() } else { bottom.chain(top).collect() };
        order.into_iter().find(|&i| self.slot(i).is_some()).unwrap_or(CURSOR_INVALID)
    }

    /// `EnOssan_CursorRight`: towards the shelf's lower slots, while inside it.
    fn cursor_right(&self, mut cursor_index: u8, shelf_slot_min: u8) -> u8 {
        let c = shelf_slot_min + 4;
        while cursor_index >= shelf_slot_min && cursor_index < c {
            cursor_index = cursor_index.wrapping_sub(2);
            if cursor_index >= shelf_slot_min && cursor_index < c && self.slot(cursor_index).is_some() {
                return cursor_index;
            }
        }
        CURSOR_INVALID
    }

    /// `EnOssan_CursorLeft`: towards the higher slots, below `shelf_slot_max`.
    fn cursor_left(&self, mut cursor_index: u8, shelf_slot_max: u8) -> u8 {
        while cursor_index < shelf_slot_max {
            cursor_index = cursor_index.wrapping_add(2);
            if cursor_index < shelf_slot_max && self.slot(cursor_index).is_some() {
                return cursor_index;
            }
        }
        CURSOR_INVALID
    }

    /// `EnOssan_State_StartConversation`: after the hello's A, shopping starts.
    fn state_start_conversation(&mut self, play: &mut PlayState) {
        if Self::read(play) {
            play.audio.play_sfx_centered(NA_SE_SY_MESSAGE_PASS);
            if !self.test_end_interaction(play) {
                // "Shop around by moving the stick left and right".
                self.start_shopping(play);
            }
        }
    }

    /// `EnOssan_FacingShopkeeperDialogResult`.
    fn facing_shopkeeper_dialog_result(&mut self, play: &mut PlayState) -> bool {
        match play.msg_ctx.choice_index {
            0 => {
                self.choose_talk_to_owner(play);
                true
            }
            1 => {
                self.end_interaction(play);
                true
            }
            _ => false,
        }
    }

    /// `EnOssan_State_FacingShopkeeper`: 0x83's choice, or the stick to a shelf.
    fn state_facing_shopkeeper(&mut self, play: &mut PlayState) {
        if play.message_state() == TEXT_STATE_CHOICE && !self.test_end_interaction(play) {
            if play.message_should_advance() && self.facing_shopkeeper_dialog_result(play) {
                play.audio.play_sfx_centered(NA_SE_SY_DECIDE);
                return;
            }
            if self.stick_accum_x < 0 {
                let next = self.set_cursor_index_from_neutral(4);
                if next != CURSOR_INVALID {
                    self.cursor_index = next;
                    self.state_flag = OSSAN_STATE_LOOK_SHELF_LEFT;
                    play.interface_ctx.set_do_action(DO_ACTION_DECIDE);
                    self.stick_left_prompt.is_enabled = false;
                    play.audio.play_sfx_centered(NA_SE_SY_CURSOR);
                }
            } else if self.stick_accum_x > 0 {
                let next = self.set_cursor_index_from_neutral(0);
                if next != CURSOR_INVALID {
                    self.cursor_index = next;
                    self.state_flag = OSSAN_STATE_LOOK_SHELF_RIGHT;
                    play.interface_ctx.set_do_action(DO_ACTION_DECIDE);
                    self.stick_right_prompt.is_enabled = false;
                    play.audio.play_sfx_centered(NA_SE_SY_CURSOR);
                }
            }
        }
    }

    /// `EnOssan_State_TalkingToShopkeeper`.
    fn state_talking_to_shopkeeper(&mut self, play: &mut PlayState) {
        let done = if self.talking.is_open() { !self.talking.go_on_open(play, &self.thing) } else { Self::read(play) };
        if done {
            self.start_shopping(play);
        }
    }

    /// `EnOssan_State_LookToLeftShelf` (`target` 30) and `_RightShelf` (-30): the camera turns
    /// (`Math_ApproachF` by half, at most 10 a frame), then the shelf's first description.
    fn state_look_to_shelf(&mut self, play: &mut PlayState, target: f32, browse: u8) {
        approach_f(&mut self.camera_face_angle, target, 0.5, 10.0);
        let reached = |a: f32| if target > 0.0 { a > 29.5 } else { a < -29.5 };
        if reached(self.camera_face_angle) {
            self.update_camera_direction(play, target);
        }
        let a = self.camera_face_angle;
        self.update_camera_direction(play, a);
        let done = if target > 0.0 { self.camera_face_angle >= target } else { self.camera_face_angle <= target };
        if done {
            self.update_camera_direction(play, target);
            self.update_cursor_pos(play);
            self.state_flag = browse;
            let t = self.selected_text(play);
            play.continue_textbox(t);
        } else {
            self.stick_accum_x = 0;
        }
    }

    /// `EnOssan_CursorUpDown`: the stick up or down to the other row, or along the shelf to the
    /// next item on that row.
    fn cursor_up_down(&mut self) {
        let mut cur_temp = self.cursor_index;
        if self.stick_accum_y == 0 {
            return;
        }
        // Down: the bottom row (even slots), scanning from 0 or 4; up: the top row, from 1 or 5.
        let (right_wrap, left_wrap) = if self.stick_accum_y < 0 {
            cur_temp &= 0xFE;
            (0u8, 4u8)
        } else {
            cur_temp |= 1;
            (1u8, 5u8)
        };
        if self.slot(cur_temp).is_some() {
            self.cursor_index = cur_temp;
            return;
        }
        let (limit, wrap) = if cur_temp < 4 { (4u8, right_wrap) } else { (8u8, left_wrap) };
        let mut scan = cur_temp + 2;
        if scan >= limit {
            scan = wrap;
        }
        while scan != cur_temp {
            if self.slot(scan).is_some() {
                self.cursor_index = scan;
                return;
            }
            scan += 2;
            if scan >= limit {
                scan = wrap;
            }
        }
    }

    /// `EnOssan_HasPlayerSelectedItem`: B ends; A (or any advance) on an item in stock takes it
    /// with its buy prompt.
    fn has_player_selected_item(&mut self, play: &mut PlayState) -> bool {
        if self.test_end_interaction(play) {
            return true;
        }
        if play.message_should_advance() {
            let Some((to_be_had, prompt)) = self.slot_item(play, self.cursor_index).map(|g| (g.to_be_had(), g.good().prompt)) else {
                return true;
            };
            if to_be_had {
                self.temp_state_flag = self.state_flag;
                play.continue_textbox(prompt);
                self.stick_left_prompt.is_enabled = false;
                self.stick_right_prompt.is_enabled = false;
                play.audio.play_sfx_centered(NA_SE_SY_DECIDE);
                self.draw_cursor = 0;
                self.state_flag = OSSAN_STATE_SELECT_ITEM;
                return true;
            }
            play.audio.play_sfx_centered(NA_SE_SY_ERROR);
            return true;
        }
        false
    }

    /// `EnOssan_State_BrowseLeftShelf` (`left`) and `_RightShelf`: once the last item is back
    /// on the shelf and 3 frames have passed, the cursor on the item; the stick moves it along
    /// the shelf (a fresh tilt, or held past 500), off its outer end back to the shopkeeper,
    /// and up or down; A chooses.
    fn state_browse_shelf(&mut self, play: &mut PlayState, left: bool) {
        let prev_index = self.cursor_index;
        if !self.return_item_to_shelf(play) {
            // "Zooming!!"
            self.delay_timer = 3;
            return;
        }
        if self.delay_timer != 0 {
            self.delay_timer -= 1;
            return;
        }
        self.draw_cursor = 0xFF;
        if left {
            self.stick_right_prompt.is_enabled = true;
        } else {
            self.stick_left_prompt.is_enabled = true;
        }
        self.update_cursor_pos(play);
        if play.message_state() == TEXT_STATE_EVENT && !self.has_player_selected_item(play) {
            // Towards the shopkeeper: right on the left shelf, left on the right one.
            let (toward, away) = if left { (self.stick_accum_x > 0, self.stick_accum_x < 0) } else { (self.stick_accum_x < 0, self.stick_accum_x > 0) };
            let far = self.stick_accum_x.abs() > 500;
            let (min, max) = if left { (4, 8) } else { (0, 4) };
            if toward && (self.move_horizontal || far) {
                let a = self.cursor_right(self.cursor_index, min);
                if a != CURSOR_INVALID {
                    self.cursor_index = a;
                } else {
                    self.set_look_to_shopkeeper_from_shelf(play);
                    return;
                }
            } else if away && (self.move_horizontal || far) {
                let b = self.cursor_left(self.cursor_index, max);
                if b != CURSOR_INVALID {
                    self.cursor_index = b;
                }
            }
            self.cursor_up_down();
            if self.cursor_index != prev_index {
                let t = self.selected_text(play);
                play.continue_textbox(t);
                play.audio.play_sfx_centered(NA_SE_SY_CURSOR);
            }
        }
    }

    /// `EnOssan_State_LookFromShelfToShopkeeper`: the camera back to 0, then 0x83 again.
    fn state_look_from_shelf_to_shopkeeper(&mut self, play: &mut PlayState) {
        approach_f(&mut self.camera_face_angle, 0.0, 0.5, 10.0);
        if self.camera_face_angle < 0.5 && self.camera_face_angle > -0.5 {
            self.update_camera_direction(play, 0.0);
        }
        let a = self.camera_face_angle;
        self.update_camera_direction(play, a);
        if self.camera_face_angle == 0.0 {
            self.start_shopping(play);
        }
    }

    /// The `GetItemID` of what's chosen.
    fn selected_gives(&self, play: &PlayState) -> i16 {
        self.slot_item(play, self.cursor_index).map_or(0, |g| g.good().gives)
    }

    /// `EnOssan_GiveItemWithFanfare`: the item offered through the get-item flow (within 120),
    /// the box closed so Player's talk ends and he takes it, Link shown, the fixed view.
    fn give_item_with_fanfare(&mut self, play: &mut PlayState) {
        // "Obtained for the first time!!"
        let gi = self.selected_gives(play);
        let a = self.actor.clone();
        kit_world::get_item::offer_get_item_range(play, &a, gi, 120.0, 120.0);
        play.msg_ctx.msg_mode = MSGMODE_TEXT_CLOSING;
        play.msg_ctx.state_timer = 4;
        Self::set_player_hidden(play, false);
        play.leave_shelves();
        change_alpha(&mut play.save, 50);
        self.draw_cursor = 0;
        self.update_camera_direction(play, 0.0);
        self.state_flag = OSSAN_STATE_GIVE_ITEM_FANFARE;
        // "Start lifting!!"
    }

    /// `EnOssan_SetStateCantGetItem`.
    fn set_state_cant_get_item(&mut self, play: &mut PlayState, text_id: u16) {
        play.continue_textbox(text_id);
        self.state_flag = OSSAN_STATE_CANT_GET_ITEM;
    }

    /// `EnOssan_SetStateQuickBuyDialog`.
    fn set_state_quick_buy_dialog(&mut self, play: &mut PlayState, text_id: u16) {
        play.continue_textbox(text_id);
        self.state_flag = OSSAN_STATE_QUICK_BUY;
    }

    fn selected_out_of_stock(&self, play: &mut PlayState) {
        with_item(play, self.slot(self.cursor_index), |g, _| g.set_item_out_of_stock());
    }

    fn selected_restock(&self, play: &mut PlayState) {
        with_item(play, self.slot(self.cursor_index), |g, play| g.update_stocked_item(play));
    }

    /// `EnOssan_HandleCanBuyItem`: what "Buy" does, by whether it can be bought.
    fn handle_can_buy_item(&mut self, play: &mut PlayState) {
        let Some(result) = self.slot_item(play, self.cursor_index).map(|g| g.good().buy(&play.save)) else { return };
        let why = match result {
            Bought::HeldUp => {
                self.give_item_with_fanfare(play);
                self.draw_cursor = 0;
                self.shop_item_selected_tween = 0.0;
                self.selected_out_of_stock(play);
                return;
            }
            Bought::Taken => {
                with_item(play, self.slot(self.cursor_index), |g, play| g.good().give(play));
                self.set_state_quick_buy_dialog(play, 0x84);
                self.draw_cursor = 0;
                self.shop_item_selected_tween = 0.0;
                self.selected_out_of_stock(play);
                return;
            }
            Bought::NotNow => 0x86,
            Bought::NeedsBottle => 0x96,
            Bought::NeedsRupees => 0x85,
        };
        play.audio.play_sfx_centered(NA_SE_SY_ERROR);
        self.set_state_cant_get_item(play, why);
    }

    /// The buy prompt's two answers: "Don't buy" (or B) goes back to the description
    /// (`EnOssan_State_ItemSelected`).
    fn buy_prompt(&mut self, play: &mut PlayState) {
        if !self.take_item_off_shelf(play) {
            // "Zooming!!"
            return;
        }
        if play.message_state() == TEXT_STATE_CHOICE && !self.test_cancel_option(play) && play.message_should_advance() {
            match play.msg_ctx.choice_index {
                0 => self.handle_can_buy_item(play),
                1 => {
                    self.state_flag = self.temp_state_flag;
                    let t = self.selected_text(play);
                    play.continue_textbox(t);
                }
                _ => {}
            }
        }
    }

    /// `EnOssan_State_CantGetItem`.
    fn state_cant_get_item(&mut self, play: &mut PlayState) {
        if play.message_state() == TEXT_STATE_EVENT && play.message_should_advance() {
            self.state_flag = self.temp_state_flag;
            let t = self.selected_text(play);
            play.continue_textbox(t);
        }
    }

    /// `EnOssan_State_QuickBuyDialog`: after "Thanks a lot!", the item back on the shelf.
    fn state_quick_buy_dialog(&mut self, play: &mut PlayState) {
        if play.message_state() == TEXT_STATE_EVENT && play.message_should_advance() {
            self.shop_item_selected_tween = 0.0;
            self.reset_item_position(play);
            self.selected_restock(play);
            self.state_flag = self.temp_state_flag;
            let t = self.selected_text(play);
            play.continue_textbox(t);
        }
    }

    /// `EnOssan_State_GiveItemWithFanfare`: once Player has taken it (`Actor_HasParent`), on to
    /// its text; until then the offer stands.
    fn state_give_item_with_fanfare(&mut self, play: &mut PlayState) {
        // Player sets itself as the parent when it takes the offer.
        if kit_world::get_item::actor_has_parent(&self.actor) {
            self.actor.parent = None;
            self.state_flag = OSSAN_STATE_ITEM_PURCHASED;
            return;
        }
        let gi = self.selected_gives(play);
        let a = self.actor.clone();
        kit_world::get_item::offer_get_item_range(play, &a, gi, 120.0, 120.0);
    }

    /// `EnOssan_State_ItemPurchased`: at the item text's end, the price (`buyEventFunc`) and
    /// 0x6B, "anything else?".
    fn state_item_purchased(&mut self, play: &mut PlayState) {
        if play.message_state() == TEXT_STATE_DONE && play.message_should_advance() {
            with_item(play, self.slot(self.cursor_index), |g, play| g.good().pay(play));
            self.state_flag = OSSAN_STATE_CONTINUE_SHOPPING_PROMPT;
            play.continue_textbox(0x6B);
        }
    }

    /// The way back to shopping from 0x6B's "Yes" (or its event end): Link turned back to the
    /// shopkeeper and hidden, the browsing camera, the hello text afresh, and a talk offer with
    /// exchange item -1 so Player's get-item action ends into the talk (`Player_Action_8084E6D4`).
    fn continue_shopping(&mut self, play: &mut PlayState) {
        // "Continuing!!"
        if let Some(a) = play.player.and_then(|h| play.actors.actor_mut(h)) {
            a.shape_rot.y = a.shape_rot.y.wrapping_add(i16::MIN);
        }
        Self::set_player_hidden(play, true);
        self.browse(play, true);
        let (text, me) = (self.actor.text_id, play.cur_actor);
        play.start_textbox(text, me);
        self.set_state_start_shopping(play, true);
        let a = self.actor.clone();
        // Actor_OfferTalkExchangeEquiCylinder(&this->actor, play, 100.0f, -1).
        kit_world::npc::offer_talk_exchange(play, &a, 100.0, 0xFF);
    }

    /// `EnOssan_State_ContinueShoppingPrompt`.
    fn state_continue_shopping_prompt(&mut self, play: &mut PlayState) {
        let talk_state = play.message_state();
        if talk_state == TEXT_STATE_CHOICE {
            if play.message_should_advance() {
                self.reset_item_position(play);
                self.selected_restock(play);
                if !self.test_end_interaction(play) {
                    match play.msg_ctx.choice_index {
                        0 => self.continue_shopping(play),
                        // "Quitting!!"
                        _ => self.end_interaction(play),
                    }
                }
            }
        } else if talk_state == TEXT_STATE_EVENT && play.message_should_advance() {
            self.reset_item_position(play);
            self.selected_restock(play);
            self.continue_shopping(play);
        }
    }

    /// `EnOssan_PositionSelectedItem`: the item between its spot and in front of Link, by the
    /// tween.
    fn position_selected_item(&self, play: &mut PlayState) {
        let i = self.cursor_index as usize;
        let Some(&off) = SPOTS.get(i) else { return };
        let Some(shelves) = self.shelves_at(play) else { return };
        let at = self.turned(shelves, (SELECTED_ITEM_POSITION[i >> 2] - off) * self.shop_item_selected_tween + off);
        if let Some(a) = self.slot(self.cursor_index).and_then(|h| play.actors.actor_mut(h)) {
            a.world_pos = at;
        }
    }

    /// `EnOssan_ResetItemPosition`.
    fn reset_item_position(&mut self, play: &mut PlayState) {
        self.shop_item_selected_tween = 0.0;
        self.position_selected_item(play);
    }

    /// `EnOssan_TakeItemOffShelf`: true once it's all the way out.
    fn take_item_off_shelf(&mut self, play: &mut PlayState) -> bool {
        approach_f(&mut self.shop_item_selected_tween, 1.0, 1.0, 0.15);
        if self.shop_item_selected_tween >= 0.85 {
            self.shop_item_selected_tween = 1.0;
        }
        self.position_selected_item(play);
        self.shop_item_selected_tween == 1.0
    }

    /// `EnOssan_ReturnItemToShelf`: true once it's back.
    fn return_item_to_shelf(&mut self, play: &mut PlayState) -> bool {
        approach_f(&mut self.shop_item_selected_tween, 0.0, 1.0, 0.15);
        if self.shop_item_selected_tween <= 0.15 {
            self.shop_item_selected_tween = 0.0;
        }
        self.position_selected_item(play);
        self.shop_item_selected_tween == 0.0
    }

    /// `EnOssan_UpdateItemSelectedProperty`: the item under the cursor spins, while choosing or
    /// with the cursor drawn.
    fn update_item_selected_property(&self, play: &mut PlayState) {
        let choosing = matches!(self.state_flag, OSSAN_STATE_SELECT_ITEM | OSSAN_STATE_CANT_GET_ITEM);
        for i in 0..8u8 {
            let selected = (choosing || self.draw_cursor != 0) && self.cursor_index == i;
            if let Some(g) = self.slot(i).and_then(|h| play.actors.downcast_mut::<EnGirlA>(h)) {
                g.is_selected = selected;
            }
        }
    }

    /// `EnOssan_UpdateCursorAnim`: the cursor's green pulses (`ColChanMix`).
    fn update_cursor_anim(&mut self) {
        let mut t = self.cursor_anim_tween;
        if self.cursor_anim_state == 0 {
            t += 0.05;
            if t >= 1.0 {
                t = 1.0;
                self.cursor_anim_state = 1;
            }
        } else {
            t -= 0.05;
            if t <= 0.0 {
                t = 0.0;
                self.cursor_anim_state = 0;
            }
        }
        // ColChanMix(c1, c2, m): (c1 - (s32)(c2 * m)) & 0xFF.
        let mix = |c1: i32, c2: f32| ((c1 - (c2 * t) as i32) & 0xFF) as u32;
        self.cursor_color = [mix(0, 0.0), mix(255, 80.0), mix(80, 0.0), mix(255, 0.0)];
        self.cursor_anim_tween = t;
    }

    /// `EnOssan_UpdateStickDirectionPromptAnim`: the arrows' yellow pulses, the sticks nudge
    /// outwards.
    fn update_stick_direction_prompt_anim(&mut self) {
        let mut arrow = self.arrow_anim_tween;
        let mut stick = self.stick_anim_tween;
        if self.arrow_anim_state == 0 {
            arrow += 0.05;
            if arrow > 1.0 {
                arrow = 1.0;
                self.arrow_anim_state = 1;
            }
        } else {
            arrow -= 0.05;
            if arrow < 0.0 {
                arrow = 0.0;
                self.arrow_anim_state = 0;
            }
        }
        self.arrow_anim_tween = arrow;
        if self.stick_anim_state == 0 {
            stick += 0.1;
            if stick > 1.0 {
                stick = 1.0;
                self.stick_anim_state = 1;
            }
        } else {
            stick = 0.0;
            self.stick_anim_state = 0;
        }
        self.stick_anim_tween = stick;
        let u8c = |v: i32| (v as u8) as u32;
        let new_var3 = 155.0 * arrow;
        let rg = u8c(255 - (155.0 * arrow) as i32);
        let b = u8c(-((-100.0 * arrow) as i32));
        let a = u8c(200 - (50.0 * arrow) as i32);
        self.stick_left_prompt.arrow_color = [rg, rg, b, a];
        self.stick_right_prompt.arrow_color = [u8c(255 - new_var3 as i32), u8c(255 - new_var3 as i32), b, a];
        self.stick_right_prompt.arrow_tex_x = 290.0;
        self.stick_left_prompt.arrow_tex_x = 33.0;
        self.stick_right_prompt.stick_tex_x = 274.0 + 8.0 * stick;
        self.stick_left_prompt.stick_tex_x = 49.0 - 8.0 * stick;
        self.stick_left_prompt.arrow_tex_y = 91.0;
        self.stick_right_prompt.arrow_tex_y = 91.0;
        self.stick_left_prompt.stick_tex_y = 95.0;
        self.stick_right_prompt.stick_tex_y = 95.0;
    }

    /// `EnOssan_WaitForBlink`, `EnOssan_Blink`.
    fn blink(&mut self, play: &mut PlayState) {
        let decr = self.blink_timer.wrapping_sub(1);
        match self.blink {
            Blink::Wait => {
                if decr != 0 {
                    self.blink_timer = decr;
                } else {
                    self.blink = Blink::Blink;
                }
            }
            Blink::Blink => {
                if decr != 0 {
                    self.blink_timer = decr;
                    return;
                }
                let next = self.eye_texture_idx + 1;
                if next > 2 {
                    self.eye_texture_idx = 0;
                    self.blink_timer = (play.rand.zero_one() * 60.0) as i32 as i16 + 20;
                    self.blink = Blink::Wait;
                } else {
                    self.eye_texture_idx = next;
                    self.blink_timer = 1;
                }
            }
        }
    }

    /// `EnOssan_MainActionFunc`.
    fn main_action_func(&mut self, play: &mut PlayState) {
        self.blink(play);
        self.update_joystick_input_state(play);
        self.update_item_selected_property(play);
        self.update_stick_direction_prompt_anim();
        self.update_cursor_anim();
        step_to_s(&mut self.head_rot, self.head_target_rot, 0x190);
        if play.player.is_some() {
            match self.state_flag {
                OSSAN_STATE_IDLE => self.state_idle(play),
                OSSAN_STATE_START_CONVERSATION => self.state_start_conversation(play),
                OSSAN_STATE_FACING_SHOPKEEPER => self.state_facing_shopkeeper(play),
                OSSAN_STATE_TALKING_TO_SHOPKEEPER => self.state_talking_to_shopkeeper(play),
                OSSAN_STATE_LOOK_SHELF_LEFT => self.state_look_to_shelf(play, 30.0, OSSAN_STATE_BROWSE_LEFT_SHELF),
                OSSAN_STATE_LOOK_SHELF_RIGHT => self.state_look_to_shelf(play, -30.0, OSSAN_STATE_BROWSE_RIGHT_SHELF),
                OSSAN_STATE_BROWSE_LEFT_SHELF => self.state_browse_shelf(play, true),
                OSSAN_STATE_BROWSE_RIGHT_SHELF => self.state_browse_shelf(play, false),
                OSSAN_STATE_LOOK_SHOPKEEPER => self.state_look_from_shelf_to_shopkeeper(play),
                OSSAN_STATE_SELECT_ITEM => self.buy_prompt(play),
                OSSAN_STATE_CANT_GET_ITEM => self.state_cant_get_item(play),
                OSSAN_STATE_GIVE_ITEM_FANFARE => self.state_give_item_with_fanfare(play),
                OSSAN_STATE_ITEM_PURCHASED => self.state_item_purchased(play),
                OSSAN_STATE_CONTINUE_SHOPPING_PROMPT => self.state_continue_shopping_prompt(play),
                OSSAN_STATE_QUICK_BUY => self.state_quick_buy_dialog(play),
                _ => {}
            }
        }
        self.actor.move_forward();
        self.actor.update_bg_check_info(&play.col, 26.0, 10.0, 0.0, UPDBGCHECKINFO_FLAG_0 | UPDBGCHECKINFO_FLAG_2);
        self.collider.update(&self.actor);
        play.collision_check_set_oc(&self.actor, 0, &mut self.collider);
        self.actor.set_focus(90.0);
        self.actor.scale = Vec3::splat(self.keeper().scale);
        if let Some(s) = &mut self.skel {
            s.update();
        }
    }
}

/// Indices into the render state's extras.
mod rs {
    /// `values`: the cursor (x, y, z, then its RGBA), then each prompt (left, right): the
    /// stick's RGBA, x, y, the arrow's RGBA, x, y, and z.
    pub const CURSOR: usize = 0;
    pub const PROMPTS: usize = 7;
    pub const PROMPT_LEN: usize = 13;
    /// `switches`: the eye, `drawCursor`, the prompts enabled (left, right).
    pub const EYE: usize = 0;
    pub const DRAW_CURSOR: usize = 1;
    pub const LEFT_ENABLED: usize = 2;
    pub const RIGHT_ENABLED: usize = 3;
}

impl ActorImpl for EnOssan {
    fn name(&self) -> &'static str {
        self.thing.kind.prefab.name
    }
    fn base(&self) -> &Actor {
        &self.actor
    }
    fn base_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }
    /// `EnOssan_Update`.
    fn update(&mut self, play: &mut PlayState) {
        self.timer = self.timer.wrapping_add(1);
        match self.action {
            Action::Init => self.init_action_func(play),
            Action::Main => self.main_action_func(play),
        }
    }
    /// His shelves go with him.
    fn destroy(&mut self, play: &mut PlayState) {
        if let Some(a) = self.shelves.and_then(|h| play.actors.actor_mut(h)) {
            a.kill();
        }
    }
    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        (id == 0).then_some(ColliderMut::Cylinder(&mut self.collider))
    }
    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        let Some(s) = &self.skel else { return rs };
        rs.joints = Some(eng_anim::anim::JointTable { rot: s.joint_table.clone(), face: 0 });
        let c = self.cursor_color;
        let mut values = vec![self.cursor_x, self.cursor_y, self.cursor_z, c[0] as f32, c[1] as f32, c[2] as f32, c[3] as f32];
        for p in [&self.stick_left_prompt, &self.stick_right_prompt] {
            values.extend(p.stick_color.iter().map(|&v| v as f32));
            values.extend([p.stick_tex_x, p.stick_tex_y]);
            values.extend(p.arrow_color.iter().map(|&v| v as f32));
            values.extend([p.arrow_tex_x, p.arrow_tex_y, p.z]);
        }
        rs.values = values;
        rs.switches = vec![self.eye_texture_idx.clamp(0, 2) as u32, self.draw_cursor as u32, self.stick_left_prompt.is_enabled as u32, self.stick_right_prompt.is_enabled as u32];
        rs.angles = vec![self.head_rot];
        rs
    }
    /// `EnOssan_DrawKokiriShopkeeper`, `EnOssan_DrawZoraShopkeeper` and the others: the shopkeeper,
    /// then the cursor and the stick prompts (`EnOssan_DrawCursor`, `EnOssan_DrawStickDirectionPrompts`)
    /// into the overlay.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let (Some(skeleton), Some(joints)) = (&self.skeleton, &rs.joints) else { return };
        if rs.switches.len() < 4 || rs.values.len() < rs::PROMPTS + 2 * rs::PROMPT_LEN {
            return;
        }
        let m = kit_world::play::actor_draw_matrix(rs);
        let eye = rs.switches[rs::EYE] as usize;
        let k = self.keeper();
        let bones = match k.head {
            // EnOssan_OverrideLimbDrawZoraShopkeeper, _DefaultShopkeeper: the head's x by headRot.
            Some(head) => {
                let head_rot = rs.angles.first().copied().unwrap_or(0);
                skeleton.pose_override(&joints.rot, |limb, _pos, rot| {
                    if limb == head {
                        rot[0] = rot[0].wrapping_add(head_rot);
                    }
                    glam::Mat4::IDENTITY
                })
            }
            None => skeleton.pose(&eng_anim::anim::JointTable { rot: joints.rot.clone(), face: 0 }),
        };
        // (The mask salesman keeps his eyes shut: `happyMaskShopkeeperEyeIdx`.)
        let bake = format!("En_Ossan/{}_eye{}", k.bake, if self.thing.kind.look == MASK_SALESMAN { 0 } else { eye });
        out.opa.push(DrawCmd { mesh: MeshKey::named(keys::bake(&bake)), transform: m, bones, params: Default::default() });
        let v = &rs.values;
        let color = |i: usize| [v[i] as u8, v[i + 1] as u8, v[i + 2] as u8, v[i + 3] as u8];
        // EnOssan_DrawCursor: 16 * z either side, the IA4 cursor mirrored across 32 texels
        // (the rectangle's corners in quarter pixels, truncated).
        if rs.switches[rs::DRAW_CURSOR] != 0 {
            let (x, y, z) = (v[rs::CURSOR], v[rs::CURSOR + 1], v[rs::CURSOR + 2]);
            let w = 16.0 * z;
            let q = |f: f32| ((f * 4.0) as i32) as f32 / 4.0;
            let s = Sprite::rect(CURSOR_SPRITE, q(x - w), q(y - w), q(x + w), q(y + w), Some(color(rs::CURSOR + 3)), None);
            out.overlay_2d.push(s.draw_cmd());
        }
        // EnOssan_DrawStickDirectionPrompts: the arrows, then the sticks; the left pair drawn
        // flipped (dsdx -1).
        let enabled = [rs.switches[rs::LEFT_ENABLED] != 0, rs.switches[rs::RIGHT_ENABLED] != 0];
        if enabled[0] || enabled[1] {
            for (sprite, color_at, x_at) in [(ARROW_SPRITE, 6, 10), (STICK_SPRITE, 0, 4)] {
                for (k, on) in enabled.iter().enumerate() {
                    if !on {
                        continue;
                    }
                    let base = rs::PROMPTS + k * rs::PROMPT_LEN;
                    let (x, y, z) = (v[base + x_at], v[base + x_at + 1], v[base + 12]);
                    let (w, h) = (8.0 * z, 12.0 * z);
                    let q = |f: f32| ((f * 4.0) as i32) as f32 / 4.0;
                    let (x0, x1) = if k == 0 { (q(x + w), q(x - w)) } else { (q(x - w), q(x + w)) };
                    let s = Sprite::rect(sprite, x0, q(y - h), x1, q(y + h), Some(color(base + color_at)), None);
                    out.overlay_2d.push(s.draw_cmd());
                }
            }
        }
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}
