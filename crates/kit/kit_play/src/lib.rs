//! Link, his items and the behaviours a kit world is made of (docs/engine/ARCHITECTURE.md).
//!
//! The modules started as copies of the port's (`oot_actors`, docs/adr/0109) and keep its names,
//! so that the two can be compared line by line. Link must move exactly as the port's does:
//! `crates/tools/kit_compare` runs both on the same inputs.
//!
//! - `overlays()`: the constructors by actor id.
//! - `play_entrance`: enters a place. `PlayExt`: typed access to Link.

use std::sync::Arc;

use glam::Vec3;
use kit_world::actor::Actor;
use kit_world::actor_ctx::{ActorHandle, ActorProfile};
use kit_world::data::GameData;
use kit_world::pack::GamePack;
use kit_world::play::PlayState;
use kit_world::play_scene::GameAssets;
use kit_world::player_lib::PlayerRules;
use kit_world::save::SaveContext;
use kit_world::spawn::Overlays;
use kit_world::things::ThingKind;

pub mod arms_hook;
pub mod arrow_elements;
pub mod arrow_fire;
pub mod arrow_ice;
pub mod arrow_light;
pub mod bg_breakwall;
pub mod bg_ydan_hasi;
pub mod bg_ydan_maruta;
pub mod bg_ydan_sp;
pub mod demo_kankyo;
pub mod demo_tre_lgt;
pub mod door_shutter;
pub mod dummy_target;
pub mod eff_dust;
pub mod elf_msg;
pub mod en_a_obj;
pub mod en_arrow;
pub mod en_bom;
pub mod en_bom_chu;
pub mod en_boom;
pub mod en_box;
pub mod en_door;
pub mod en_elf;
pub mod en_holl;
pub mod en_goroiwa;
pub mod en_gs;
pub mod en_horse;
pub mod en_firefly;
pub mod en_dekubaba;
pub mod en_dekunuts;
pub mod en_hintnuts;
pub mod en_st;
pub mod en_sw;
pub mod en_goma;
pub mod en_okuta;
pub mod en_zf;
pub mod boss_goma;
pub mod obj_makekinsuta;
pub mod en_fish;
pub mod en_ice_hono;
pub mod en_insect;
pub mod en_it;
pub mod en_karebaba;
pub mod en_ishi;
pub mod en_item00;
pub mod en_kanban;
pub mod en_kusa;
pub mod en_m_fire1;
pub mod en_m_thunder;
pub mod en_nutsball;
pub mod en_river_sound;
pub mod en_si;
pub mod en_tk;
pub mod en_ko;
pub mod en_md;
pub mod en_sa;
pub mod en_girla;
pub mod en_ossan;
pub mod en_cow;
pub mod en_tana;
pub mod en_wonder_item;
pub mod en_wonder_talk2;
pub mod enemy;
pub mod exit;
pub mod door_warp1;
pub mod gate;
pub mod helpers;
pub mod item_b_heart;
pub mod item_etcetera;
pub mod item_inbox;
pub mod item_shield;
pub mod embers;
pub mod lamp;
pub mod loot;
pub mod magic_dark;
pub mod magic_fire;
pub mod magic_wind;
pub mod obj_hana;
pub mod obj_lift;
pub mod obj_mure2;
pub mod obj_mure3;
pub mod obj_oshihiki;
pub mod obj_switch;
pub mod obj_syokudai;
pub mod obj_tsubo;
pub mod object_kankyo;
pub mod oceff_spot;
pub mod oceff_storm;
pub mod oceff_wipe;
pub mod oceff_wipe2;
pub mod oceff_wipe3;
pub mod oceff_wipe4;
pub mod player;
pub mod reach;
pub mod scripted;
pub mod gusts;
pub mod snowfall;
pub mod storm;

use dummy_target::DummyTarget;
use player::Player;

/// The profiles of the actors in this crate.
pub const PROFILES: &[ActorProfile] = &[
    player::PROFILE,
    arms_hook::PROFILE,
    arrow_fire::PROFILE,
    arrow_ice::PROFILE,
    arrow_light::PROFILE,
    demo_kankyo::PROFILE,
    demo_tre_lgt::PROFILE,
    dummy_target::PROFILE,
    eff_dust::PROFILE,
    en_arrow::PROFILE,
    en_bom::PROFILE,
    en_bom_chu::PROFILE,
    en_boom::PROFILE,
    en_elf::PROFILE,
    en_horse::PROFILE,
    en_fish::PROFILE,
    en_ice_hono::PROFILE,
    en_insect::PROFILE,
    en_item00::PROFILE,
    en_m_fire1::PROFILE,
    en_m_thunder::PROFILE,
    en_nutsball::PROFILE,
    item_etcetera::PROFILE,
    item_inbox::PROFILE,
    item_shield::PROFILE,
    magic_dark::PROFILE,
    magic_fire::PROFILE,
    magic_wind::PROFILE,
    oceff_spot::PROFILE,
    oceff_storm::PROFILE,
    oceff_wipe::PROFILE,
    oceff_wipe2::PROFILE,
    oceff_wipe3::PROFILE,
    oceff_wipe4::PROFILE,
];

/// The constructors `Actor_Spawn` uses.
pub fn overlays() -> Overlays {
    let mut o = Overlays::default();
    o.register(kit_world::actor_ctx::ACTOR_PLAYER, Player::init);
    o.register(arms_hook::ACTOR_ARMS_HOOK, arms_hook::ArmsHook::init);
    o.register(en_arrow::ACTOR_ARROW_FIRE, arrow_fire::init);
    o.register(en_arrow::ACTOR_ARROW_ICE, arrow_ice::init);
    o.register(en_arrow::ACTOR_ARROW_LIGHT, arrow_light::init);
    o.register(demo_kankyo::ACTOR_DEMO_KANKYO, demo_kankyo::DemoKankyo::init);
    o.register(demo_tre_lgt::ACTOR_DEMO_TRE_LGT, demo_tre_lgt::DemoTreLgt::init);
    o.register(eff_dust::ACTOR_EFF_DUST, eff_dust::EffDust::init);
    o.register(en_a_obj::ACTOR_EN_A_OBJ, en_a_obj::EnAObj::piece);
    o.register(en_arrow::ACTOR_EN_ARROW, en_arrow::EnArrow::init);
    o.register(en_bom::ACTOR_EN_BOM, en_bom::EnBom::init);
    o.register(en_bom_chu::ACTOR_EN_BOM_CHU, en_bom_chu::EnBomChu::init);
    o.register(en_boom::ACTOR_EN_BOOM, en_boom::EnBoom::init);
    o.register(en_elf::ACTOR_EN_ELF, en_elf::EnElf::init);
    o.register(kit_world::horse::ACTOR_EN_HORSE, en_horse::EnHorse::init);
    o.register(en_fish::ACTOR_EN_FISH, en_fish::EnFish::init);
    o.register(en_goma::ACTOR_EN_GOMA, en_goma::EnGoma::piece);
    o.register(en_ice_hono::ACTOR_EN_ICE_HONO, en_ice_hono::EnIceHono::init);
    o.register(en_insect::ACTOR_EN_INSECT, en_insect::EnInsect::init);
    o.register(en_item00::ACTOR_EN_ITEM00, en_item00::EnItem00::init);
    o.register(en_kanban::ACTOR_EN_KANBAN, en_kanban::EnKanban::piece);
    o.register(en_m_fire1::ACTOR_EN_M_FIRE1, en_m_fire1::EnMFire1::init);
    o.register(en_m_thunder::ACTOR_EN_M_THUNDER, en_m_thunder::EnMThunder::init);
    o.register(en_nutsball::ACTOR_EN_NUTSBALL, en_nutsball::EnNutsball::init);
    o.register(en_okuta::ACTOR_EN_OKUTA, en_okuta::EnOkuta::rock);
    o.register(item_etcetera::ACTOR_ITEM_ETCETERA, item_etcetera::ItemEtcetera::init);
    o.register(item_inbox::ACTOR_ITEM_INBOX, item_inbox::ItemInbox::init);
    o.register(item_shield::ACTOR_ITEM_SHIELD, item_shield::ItemShield::init);
    o.register(magic_dark::ACTOR_MAGIC_DARK, magic_dark::MagicDark::init);
    o.register(magic_fire::ACTOR_MAGIC_FIRE, magic_fire::MagicFire::init);
    o.register(magic_wind::ACTOR_MAGIC_WIND, magic_wind::MagicWind::init);
    o.register(oceff_spot::ACTOR_OCEFF_SPOT, oceff_spot::OceffSpot::init);
    o.register(oceff_storm::ACTOR_OCEFF_STORM, oceff_storm::OceffStorm::init);
    o.register(oceff_wipe::ACTOR_OCEFF_WIPE, oceff_wipe::OceffWipe::init);
    o.register(oceff_wipe2::ACTOR_OCEFF_WIPE2, oceff_wipe2::OceffWipe2::init);
    o.register(oceff_wipe3::ACTOR_OCEFF_WIPE3, oceff_wipe3::OceffWipe3::init);
    o.register(oceff_wipe4::ACTOR_OCEFF_WIPE4, oceff_wipe4::OceffWipe4::init);
    o.kinds = kinds().collect();
    o
}

/// What can be placed in a place, in the order the editor lists it.
pub fn kinds() -> impl Iterator<Item = &'static ThingKind> {
    let all: [&[ThingKind]; 57] = [
        &obj_switch::KINDS,
        &gate::KINDS,
        &en_box::KINDS,
        &en_door::KINDS,
        &door_shutter::KINDS,
        &en_holl::KINDS,
        &obj_syokudai::KINDS,
        &bg_ydan_sp::KINDS,
        &bg_ydan_hasi::KINDS,
        &obj_lift::KINDS,
        &obj_oshihiki::KINDS,
        &bg_breakwall::KINDS,
        &bg_ydan_maruta::KINDS,
        &obj_tsubo::KINDS,
        &en_kusa::KINDS,
        &obj_hana::KINDS,
        &obj_mure2::KINDS,
        &en_ishi::KINDS,
        &en_a_obj::KINDS,
        &en_kanban::KINDS,
        &en_item00::KINDS,
        &obj_mure3::KINDS,
        &en_wonder_item::KINDS,
        &en_wonder_talk2::KINDS,
        &elf_msg::KINDS,
        &en_gs::KINDS,
        &en_goroiwa::KINDS,
        &en_river_sound::KINDS,
        &object_kankyo::KINDS,
        &exit::KINDS,
        &door_warp1::KINDS,
        &en_tk::KINDS,
        &en_ko::KINDS,
        &en_md::KINDS,
        &en_sa::KINDS,
        &en_ossan::KINDS,
        &en_cow::KINDS,
        &en_it::KINDS,
        &obj_makekinsuta::KINDS,
        &en_firefly::KINDS,
        &en_dekubaba::KINDS,
        &en_dekunuts::KINDS,
        &en_hintnuts::KINDS,
        &en_st::KINDS,
        &en_sw::KINDS,
        &en_goma::KINDS,
        &en_okuta::KINDS,
        &en_zf::KINDS,
        &boss_goma::KINDS,
        &item_b_heart::KINDS,
        &en_karebaba::KINDS,
        &scripted::KINDS,
        &embers::KINDS,
        &lamp::KINDS,
        &snowfall::KINDS,
        &gusts::KINDS,
        &storm::KINDS,
    ];
    all.into_iter().flatten()
}

/// The game's assets for play from `pack`, with this crate's actors.
pub fn game_assets(pack: GamePack) -> anyhow::Result<Arc<GameAssets>> {
    Ok(Arc::new(GameAssets::load(pack, overlays())?))
}

/// Enters the place `save.entrance_index` leads to.
pub fn play_entrance(assets: Arc<GameAssets>, data: Arc<GameData>, rules: Arc<PlayerRules>, save: SaveContext) -> anyhow::Result<PlayState> {
    PlayState::play_init(assets, data, rules, save)
}

/// `Player_IsBurningStickInRange`: Link's lit Deku Stick's tip within `xz_range` across of `pos`
/// and 0 to `y_range` above it.
pub(crate) fn player_is_burning_stick_in_range(play: &PlayState, pos: Vec3, xz_range: f32, y_range: f32) -> bool {
    play.player.and_then(|h| play.actors.downcast::<Player>(h)).is_some_and(|p| p.is_burning_stick_in_range(pos, xz_range, y_range))
}

/// Typed access to Link in a play state.
pub trait PlayExt {
    /// `GET_PLAYER(play)`.
    fn player(&self) -> &Player;
    fn player_mut(&mut self) -> &mut Player;
    /// Moves Link to `pos` facing `yaw`, standing, with the cameras behind him.
    fn place_player(&mut self, pos: Vec3, yaw: i16);
    /// Adds a dummy to target, standing at `pos`.
    fn spawn_target(&mut self, pos: Vec3) -> ActorHandle;
}

impl PlayExt for PlayState {
    fn player(&self) -> &Player {
        self.player.and_then(|h| self.actors.downcast::<Player>(h)).expect("Player")
    }
    fn player_mut(&mut self) -> &mut Player {
        let h = self.player.expect("Player");
        self.actors.downcast_mut::<Player>(h).expect("Player")
    }
    fn place_player(&mut self, pos: Vec3, yaw: i16) {
        let data = self.data.clone();
        let p = self.player_mut();
        let a: &mut Actor = &mut p.actor;
        a.world_pos = pos;
        a.home_pos = pos;
        a.prev_pos = pos;
        a.world_rot.y = yaw;
        a.shape_rot.y = yaw;
        a.teleported = true;
        p.current_yaw = yaw;
        p.fall_start_height = pos.y as i16;
        p.stand_still(&data);
        self.reset_cameras();
        self.reset_blending();
    }
    fn spawn_target(&mut self, pos: Vec3) -> ActorHandle {
        let h = self.spawn(Box::new(DummyTarget::new(pos))).expect("spawn");
        self.reset_blending();
        h
    }
}
