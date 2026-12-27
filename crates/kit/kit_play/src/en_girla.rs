//! `En_GirlA` (`ovl_En_GirlA/z_en_girla.c`): something on a shop's shelf (`kit_world::shop::Good`). Its
//! shopkeeper (`en_ossan`) puts it there, moves it towards Link and back, marks it selected (it spins:
//! `EnGirlA_Update2`), and takes it off as it's bought until he puts it back: once there are no more
//! of it to sell, as the sign that says so.
//!
//! Left out: the highlight's setup (`hiliteFunc`), as for the rupees.

use std::sync::Arc;

use glam::{Mat4, Vec3};
use kit_project::Prefab;
use kit_world::actor::{ACTOR_FLAG_ATTENTION_ENABLED, ACTOR_FLAG_FRIENDLY, ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor};
use kit_world::actor_ctx::{ACTORCAT_PROP, ActorHandle, ActorImpl};
use kit_world::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use kit_world::shop::{Good, SOLD_OUT};
use kit_world::things::{Thing, ThingKind};

/// `ACTOR_EN_GIRLA` (`actor_table.h`).
pub const ACTOR_EN_GIRLA: i16 = 0x0004;

pub static GOOD: ThingKind = ThingKind {
    prefab: Prefab { name: "people/good", about: "something on a shop's shelf", settings: &[], facts: &[], acts: &[] },
    id: ACTOR_EN_GIRLA,
    category: ACTORCAT_PROP,
    flags: ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_FRIENDLY | ACTOR_FLAG_UPDATE_CULLING_DISABLED,
    // It waits for its model's itself.
    object: "gameplay_keep",
    needs: &[],
    look: 0,
    init: EnGirlA::init,
};

pub struct EnGirlA {
    pub actor: Actor,
    pub thing: Arc<Thing>,
    /// Who sells it: it goes with them.
    pub keeper: Option<ActorHandle>,
    /// `EnGirlA_Update2` rather than `EnGirlA_WaitForObject`.
    ready: bool,
    pub sold_out: bool,
    /// `isInvisible`: Link has just bought it.
    pub is_invisible: bool,
    pub is_selected: bool,
    pub y_rotation: i16,
}

impl EnGirlA {
    /// `EnGirlA_Init`.
    pub fn init(actor: Actor, play: &mut PlayState, thing: Arc<Thing>) -> Box<dyn ActorImpl> {
        let sold_out = thing.goods.first().and_then(|g| g.as_ref()).is_none_or(|g| g.sold_out(play));
        Box::new(EnGirlA { actor, thing, keeper: None, ready: false, sold_out, is_invisible: false, is_selected: false, y_rotation: 0 })
    }

    pub fn good(&self) -> &Good {
        self.thing.goods[0].as_ref().expect("a good is spawned with what it is")
    }

    /// The `OBJECT_*` its model is in.
    fn object(&self, play: &PlayState) -> Option<i16> {
        if self.sold_out { play.assets.as_ref()?.scenes.object_id(SOLD_OUT.0) } else { Some(self.good().object) }
    }

    /// It's on the shelf and not the sign.
    pub fn to_be_had(&self) -> bool {
        !self.sold_out && !self.is_invisible
    }

    /// `EnGirlA_SetItemOutOfStock` (`setOutOfStockFunc`): hidden.
    pub fn set_item_out_of_stock(&mut self) {
        self.is_invisible = true;
    }

    /// `EnGirlA_UpdateStockedItem` (`updateStockedItemFunc`): back on the shelf, or sold out and set
    /// up again.
    pub fn update_stocked_item(&mut self, play: &PlayState) {
        self.is_invisible = false;
        if !self.sold_out && self.good().sold_out(play) {
            (self.sold_out, self.ready) = (true, false);
            self.actor.text_id = SOLD_OUT.2;
        }
    }

    /// `EnGirlA_WaitForObject`: once its model's object is loaded, its size and height (0.25, 24 up),
    /// and `EnGirlA_Update2`.
    fn initialize_item_action(&mut self, play: &PlayState) {
        let Some(bank) = self.object(play).and_then(|o| play.object_ctx.get_index(o)) else {
            // "No bank!!"
            log::warn!("{}: what {} is drawn from isn't loaded in this room", self.thing.name, self.good().item);
            self.actor.kill();
            return;
        };
        if !play.object_ctx.is_loaded(bank) {
            return;
        }
        self.actor.flags &= !ACTOR_FLAG_UPDATE_CULLING_DISABLED;
        self.actor.obj_bank_index = Some(bank);
        self.actor.text_id = if self.sold_out { SOLD_OUT.2 } else { self.good().text };
        self.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
        self.actor.scale = Vec3::splat(0.25);
        self.actor.shape_y_offset = 24.0;
        // (No ActorShape_Init: shadowDraw stays Actor_Init's NULL.)
        self.actor.shape_shadow_scale = 4.0;
        self.actor.floor_height = self.actor.home_pos.y;
        self.actor.gravity = 0.0;
        self.ready = true;
        self.is_selected = false;
        self.y_rotation = 0;
    }

    /// `EnGirlA_Update2`: spinning while selected, easing back when not.
    fn update2(&mut self) {
        self.actor.scale = Vec3::splat(0.25);
        self.actor.shape_y_offset = 24.0;
        self.actor.shape_shadow_scale = 4.0;
        // actionFunc: EnGirlA_Noop.
        self.actor.set_focus(5.0);
        self.actor.shape_rot.x = 0;
        if !self.sold_out {
            if self.is_selected {
                self.y_rotation = self.y_rotation.wrapping_add(0x1F4);
            } else {
                eng_math::smooth_step_to_s(&mut self.y_rotation, 0, 10, 0x7D0, 0);
            }
        }
    }
}

impl ActorImpl for EnGirlA {
    fn name(&self) -> &'static str {
        GOOD.prefab.name
    }
    fn base(&self) -> &Actor {
        &self.actor
    }
    fn base_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }
    /// `EnGirlA_Update`.
    fn update(&mut self, play: &mut PlayState) {
        if self.keeper.is_some_and(|k| !play.actors.exists(k)) {
            self.actor.kill();
        } else if self.ready {
            self.update2();
        } else {
            self.initialize_item_action(play);
        }
    }
    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        rs.switches = vec![(self.ready && !self.is_invisible) as u32];
        rs.angles = vec![self.y_rotation];
        rs
    }
    /// `EnGirlA_Draw`: `GetItem_Draw` turned by `yRotation`.
    fn draw(&self, rs: &RenderState, play: &PlayState, view: &ViewInfo, out: &mut DrawOut) {
        let (Some(&1), Some(&y), Some(a)) = (rs.switches.first(), rs.angles.first(), &play.assets) else { return };
        // Matrix_RotateY(DEG_TO_RAD((yRotation * 360.0f) / 65536.0f), MTXMODE_APPLY).
        let m = actor_draw_matrix(rs) * Mat4::from_rotation_y(((y as f32 * 360.0) / 65536.0) * (std::f32::consts::PI / 180.0));
        let model = if self.sold_out { SOLD_OUT.1 } else { self.good().model };
        kit_world::draw::get_item_draw(&a.items, model, m, play.gameplay_frames, view, out);
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}
