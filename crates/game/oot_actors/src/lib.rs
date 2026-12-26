//! Actors ported from the decomp's overlays (`src/overlays/actors`), one module per overlay:
//! Player (`ovl_player_actor`, `z_player.c`), `En_Holl`, `Bg_Ydan_Hasi`, `Bg_Treemouth` and
//! Kokiri Forest's props and NPCs, plus the sandbox's dummy Z-target. Each implements
//! `oot_game::actor_ctx::ActorImpl` and lives in `PlayState`'s actor context.
//!
//! - `overlays()` gives `Actor_Spawn` the constructors of the actors spawned by id (an id
//!   without one spawns a placeholder), and `play_entrance` enters a scene from
//!   the pack with them (`Play_Init`).
//! - `new_play` sets up a `PlayState` on any collision with Player standing in it (the tests'
//!   and the sandbox's).
//! - `PlayExt` gives typed access to the actors the tests and the apps look at.

use std::sync::Arc;

use eng_collision::bgcheck::CollisionContext;
use eng_collision::collision::CollisionHeader;
use glam::Vec3;
use oot_game::actor::Actor;
use oot_game::actor_ctx::{ACTOR_BG_YDAN_HASI, ACTOR_SANDBOX_DUMMY_TARGET, ACTORCAT_BG, ACTORCAT_ENEMY, ActorHandle, ActorProfile};
use oot_game::data::GameData;
use oot_game::pack::GamePack;
use oot_game::play::PlayState;
use oot_game::play_scene::GameAssets;
use oot_game::player_lib::PlayerRules;
use oot_game::save::SaveContext;
use oot_game::spawn::Overlays;

pub mod bg_haka;
pub mod bg_spot00_hanebasi;
pub mod boss_dodongo;
pub mod boss_goma;
pub mod boss_va;
pub mod boss_va_effects;
pub mod bg_spot09_obj;
pub mod bg_spot16_doughnut;
pub mod bg_treemouth;
pub mod bg_ydan_hasi;
pub mod bg_ydan_maruta;
pub mod bg_ydan_sp;
pub mod demo_effect;
pub mod demo_du;
pub mod demo_go;
pub mod bg_dy_yoseizo;
pub mod en_dy_extra;
pub mod demo_im;
pub mod eff_dust;
pub mod en_m_thunder;
pub mod demo_kankyo;
pub mod demo_sa;
pub mod en_ru2;
pub mod en_torch2;
pub mod demo_tre_lgt;
pub mod door_shutter;
pub mod door_warp1;
pub mod dummy_target;
pub mod elf_msg;
pub mod elf_msg2;
pub mod en_box;
pub mod en_dekubaba;
pub mod en_dekunuts;
pub mod en_dns;
pub mod en_door;
pub mod en_elf;
pub mod en_firefly;
pub mod en_girla;
pub mod en_hintnuts;
pub mod en_goma;
pub mod en_goroiwa;
pub mod en_holl;
pub mod en_item00;
pub mod en_ishi;
pub mod en_kanban;
pub mod en_karebaba;
pub mod en_ko;
pub mod en_kusa;
pub mod en_md;
pub mod en_nutsball;
pub mod en_owl;
pub mod en_wood02;
pub mod en_zl4;
pub mod obj_mure2;
pub mod obj_mure3;
pub mod en_a_obj;
pub mod door_ana;
pub mod en_encount1;
pub mod en_part;
pub mod en_mm2;
pub mod en_reeba;
pub mod en_skb;
pub mod en_peehat;
pub mod en_ossan;
pub mod en_shopnuts;
pub mod en_river_sound;
pub mod en_st;
pub mod en_si;
pub mod en_sw;
pub mod en_tana;
pub mod en_viewer;
pub mod en_wonder_item;
pub mod en_wonder_talk2;
pub mod item_b_heart;
pub mod item_shield;
pub mod obj_bean;
pub mod obj_bombiwa;
pub mod obj_hana;
pub mod obj_kibako2;
pub mod obj_lift;
pub mod obj_makeoshihiki;
pub mod obj_oshihiki;
pub mod obj_switch;
pub mod obj_syokudai;
pub mod obj_timeblock;
pub mod object_kankyo;
pub mod player;
pub mod playthrough;
pub mod script;
pub mod title_walk;
pub mod en_arrow;
pub mod en_m_fire1;
pub mod bg_mjin;
pub mod bg_toki_hikari;
pub mod bg_toki_swd;
pub mod door_toki;
pub mod bg_spot00_break;
pub mod bg_umajump;
pub mod bg_ice;
pub mod bg_ice_objects;
pub mod bg_ice_shelter;
pub mod bg_ice_shutter;
pub mod bg_ice_turara;
pub mod bg_ingate;
pub mod en_rl;
pub mod demo_6k;
pub mod demo_ec;
pub mod demo_gt;
pub mod en_ds;
pub mod zelda2;
pub mod en_zl2;
pub mod en_zl1;
pub mod demo_geff;
pub mod end_title;
pub mod en_xc;
pub mod en_wonder_talk;
pub mod obj_mure;
pub mod en_butte;
pub mod en_gs;
pub mod en_niw_girl;
pub mod en_niw;
pub mod en_tg;
pub mod en_mu;
pub mod en_ma1;
pub mod en_dog;
pub mod en_heishi4;
pub mod en_hy;
pub mod en_ex_ruppy;
pub mod en_heishi1;
pub mod en_heishi3;
pub mod en_heishi2;
pub mod bg_spot15_saku;
pub mod bg_gate_shutter;
pub mod en_light;
pub mod obj_tsubo;
pub mod bg_spot15_rrbox;
pub mod en_ta;
pub mod oceff_wipe;
pub mod oceff_wipe2;
pub mod oceff_wipe3;
pub mod oceff_wipe4;
pub mod arrow_elements;
pub mod arrow_fire;
pub mod arrow_ice;
pub mod arrow_light;
pub mod magic_fire;
pub mod magic_wind;
pub mod magic_dark;
pub mod oceff_spot;
pub mod oceff_storm;
pub mod en_okarina_effect;
pub mod shot_sun;
pub mod en_okarina_tag;

pub mod en_cow;
pub mod en_fu;
pub mod bg_relay_objects;
pub mod en_niw_lady;
pub mod en_attack_niw;
pub mod en_daiku_kakariko;
pub mod en_toryo;
pub mod en_hs2;
pub mod en_ani;
pub mod bg_spot01_fusya;
pub mod bg_spot01_idohashira;
pub mod bg_spot01_idomizu;
pub mod bg_spot01_objects2;
pub mod en_ssh;
pub mod en_sth;
pub mod en_cs;
pub mod obj_makekinsuta;
pub mod bg_spot02_objects;
pub mod en_weather_tag;
pub mod bg_breakwall;
pub mod en_tk;
pub mod en_it;
pub mod en_rd;
pub mod bg_spot05_soko;
pub mod en_wf;
pub mod en_sa;
pub mod en_skj;
pub mod en_skjneedle;
pub mod en_dnt_nomal;
pub mod en_ex_item;
pub mod en_crow;
pub mod en_in;
pub mod en_ma2;
pub mod en_ma3;
pub mod en_horse_ganon;
pub mod en_horse_zelda;
pub mod en_horse_link_child;
pub mod en_horse;
pub mod en_horse_game_check;
pub mod en_horse_normal;
pub mod en_bdfire;
pub mod en_bom;
pub mod en_bombf;
pub mod en_changer;
pub mod en_takara_man;
pub mod en_mm;
pub mod en_dnt_demo;
pub mod en_dnt_jiji;
pub mod en_guest;
pub mod en_hs;
pub mod en_torch;
pub mod en_gb;
pub mod npc_util;
pub mod en_bom_chu;
pub mod en_bom_bowl_man;
pub mod en_syateki_man;
pub mod en_bom_bowl_pit;
pub mod bg_bowl_wall;
pub mod bg_bom_guard;
pub mod en_wall_tubo;
pub mod en_syateki_itm;
pub mod en_tite;
pub mod en_du;
pub mod bg_spot18_shutter;
pub mod bg_spot18_obj;
pub mod bg_spot16_bombstone;
pub mod bg_bombwall;
pub mod en_hata;
pub mod en_go2;
pub mod bg_spot18_basket;
pub mod bg_spot18_futa;
pub mod en_gm;
pub mod obj_hamishi;
pub mod obj_hsblock;
pub mod en_poh;
pub mod en_po_field;
pub mod en_po_relay;
pub mod en_honotrap;
pub mod en_ice_hono;
pub mod bg_mizu;
pub mod bg_mizu_bwall;
pub mod bg_mizu_movebg;
pub mod bg_mizu_shutter;
pub mod bg_mizu_uzu;
pub mod bg_mizu_water;
pub mod en_blkobj;
pub mod en_stream;
pub mod en_mb;
pub mod en_test;
pub(crate) mod bg_mori;
pub mod bg_mori_hineri;
pub mod bg_mori_bigst;
pub mod bg_mori_elevator;
pub mod bg_mori_kaitenkabe;
pub mod bg_mori_rakkatenjo;
pub mod bg_mori_hashigo;
pub mod bg_mori_hashira4;
pub mod bg_mori_idomizu;
pub mod obj_dekujr;
pub mod obj_blockstop;
pub mod obj_ice_poly;
pub mod en_wallmas;
pub mod en_floormas;
pub mod en_mag;
pub mod en_bb;
pub mod en_po_sisters;
pub mod bg_po_event;
pub mod bg_po_syokudai;
pub mod en_fhg;
pub mod en_fhg_fire;
pub mod boss_ganondrof;
pub mod en_fd;
pub mod en_fd_fire;
pub mod en_fw;
pub mod en_ge1;
pub mod en_ge2;
pub mod en_ge3;
pub mod en_geldb;
pub mod en_daiku;
pub mod en_ik;
pub mod demo_ik;
pub mod en_bw;
pub mod door_killer;
pub mod en_yukabyun;
pub mod boss_fd;
pub mod boss_fd2;
pub mod boss_mo;
pub mod boss_mo_effects;
pub mod boss_sst;
pub mod boss_sst_effects;
pub mod boss_sst_hands;
pub mod boss_tw;
mod boss_tw_blasts;
mod boss_tw_cs;
mod boss_tw_draw;
pub mod boss_tw_effects;
mod boss_tw_sisters;
mod boss_tw_twinrova;
pub mod bg_sst_floor;
pub mod en_vb_ball;
pub mod bg_vb_sima;
pub mod bg_dodoago;
pub mod bg_ddan_jd;
pub mod en_dodojr;
pub mod en_dodongo;
pub mod obj_elevator;
pub mod en_zf;
pub mod en_am;
pub mod en_vm;
pub mod bg_hidan;
pub mod bg_hidan_curtain;
pub mod bg_hidan_dalm;
pub mod bg_hidan_firewall;
pub mod bg_hidan_fslift;
pub mod bg_hidan_fwbig;
pub mod bg_hidan_hamstep;
pub mod bg_hidan_hrock;
pub mod bg_hidan_kousi;
pub mod bg_hidan_kowarerukabe;
pub mod bg_hidan_rock;
pub mod bg_hidan_rsekizou;
pub mod bg_hidan_sekizou;
pub mod bg_hidan_sima;
pub mod bg_hidan_syoku;
pub mod obj_warp2block;
pub mod bg_spot17_bakudankabe;
pub mod bg_spot17_funen;
pub mod efc_erupc;
pub mod bg_gnd_darkmeiro;
pub mod bg_gnd_firemeiro;
pub mod bg_gnd_nisekabe;
pub mod bg_gnd_soulmeiro;
pub mod bg_gnd_iceblock;
pub mod bg_gjyo_bridge;
pub mod bg_heavy_block;
pub mod demo_kekkai;
pub mod en_encount2;
pub mod en_fire_rock;
pub mod bg_ddan_kd;
pub mod en_g_switch;
pub mod en_fish;
pub mod fishing;
pub mod fishing_draw;
pub mod fishing_effects;
pub mod fishing_fish;
pub mod fishing_lure;
pub mod fishing_owner;
pub mod fishing_props;
pub mod en_insect;
pub mod en_boom;
pub mod arms_hook;
pub mod en_diving_game;
pub mod en_jj;
pub mod bg_spot08_bakudankabe;
pub mod bg_spot08_iceblock;
pub mod bg_spot03_taki;
pub mod en_okuta;
pub mod en_fr;
pub mod en_kz;
pub mod en_zo;
pub mod obj_comb;
pub mod bg_spot07_taki;
pub mod item_etcetera;
pub mod item_ocarina;
pub mod bg_spot06_objects;
pub mod en_mk;
pub mod en_ms;
pub mod en_rr;
pub mod en_ru1;
pub mod bg_ganon_otyuka;
pub mod boss_ganon;
pub mod boss_ganon2;
mod boss_ganon2_cs;
pub mod boss_ganon2_draw;
pub mod boss_ganon2_effects;
pub mod demo_gj;
mod boss_ganon_balls;
pub mod boss_ganon_cs;
pub mod boss_ganon_draw;
pub mod boss_ganon_effects;
pub mod en_ganon_mant;
pub mod en_ganon_organ;
pub mod en_brob;
pub mod en_bili;
pub mod en_bubble;
pub mod en_eiyer;
pub mod en_weiyer;
pub mod en_siofuki;
pub mod bg_bdan_objects;
pub mod bg_bdan_switch;
pub mod en_ba;
pub mod en_bx;
pub mod obj_kibako;
pub mod obj_roomtimer;
pub mod en_bigokuta;
pub mod en_vali;
pub mod en_tp;
pub mod en_trap;
pub mod en_kakasi;
pub mod en_kakasi2;
pub mod en_kakasi3;
pub mod en_tubo_trap;
pub mod haka_objects;
pub mod bg_haka_megane;
pub mod bg_haka_meganebg;
pub mod bg_haka_gate;
pub mod bg_haka_huta;
pub mod bg_haka_ship;
pub mod bg_haka_trap;
pub mod bg_haka_tubo;
pub mod bg_haka_water;
pub mod bg_haka_zou;
pub mod jya_objects;
pub mod bg_jya_lift;
pub mod bg_jya_1flift;
pub mod bg_jya_amishutter;
pub mod bg_jya_kanaami;
pub mod bg_jya_zurerukabe;
pub mod bg_jya_block;
pub mod bg_jya_goroiwa;
pub mod bg_jya_bombiwa;
pub mod bg_jya_bombchuiwa;
pub mod bg_jya_megami;
pub mod bg_jya_bigmirror;
pub mod bg_jya_cobra;
pub mod bg_jya_ironobj;
pub mod bg_jya_haheniron;
pub mod mir_ray;
pub mod obj_lightswitch;
pub mod en_tr;
pub mod en_js;
pub mod en_jsjutan;
pub mod en_anubice;
pub mod en_anubice_fire;
pub mod en_anubice_tag;
pub mod en_nb;
pub mod en_zl3;
pub mod bg_zg;
pub mod en_eg;
pub mod bg_menkuri_eye;
pub mod bg_menkuri_kaiten;
pub mod bg_menkuri_nisekabe;
pub mod bg_spot11_bakudankabe;
pub mod bg_spot11_oasis;
pub mod bg_spot12_gate;
pub mod bg_spot12_saku;
pub mod door_gerudo;
pub mod demo_ext;
pub mod en_yabusame_mark;
pub mod en_po_desert;
pub mod bg_spot01_idosoko;
pub mod bg_haka_sgami;
pub mod en_fz;
pub mod en_sb;
pub mod en_ny;
pub mod en_dh;
pub mod en_dha;
pub mod demo_shd;
pub mod en_syateki_niw;
pub mod en_go;
pub mod en_clear_tag;
pub mod en_sda;
pub mod en_nwc;
pub mod en_bird;
pub mod en_lightbox;
pub mod bg_pushbox;
pub mod en_pu_box;
pub mod en_scene_change;
pub mod item_inbox;
pub mod en_arow_trap;
pub mod en_oe2;
pub mod en_vase;
use bg_ydan_hasi::BgYdanHasi;
use dummy_target::DummyTarget;
use player::Player;

/// The profiles of the actors this crate ports.
pub const PROFILES: &[ActorProfile] =
    &[player::PROFILE, en_holl::PROFILE, bg_ydan_hasi::PROFILE, dummy_target::PROFILE, obj_hana::PROFILE, en_ishi::PROFILE, en_kusa::PROFILE, en_kanban::PROFILE, en_ko::PROFILE, en_door::PROFILE, en_wonder_talk2::PROFILE, en_item00::PROFILE, bg_treemouth::PROFILE, en_box::PROFILE, en_wonder_item::PROFILE, en_goroiwa::PROFILE, en_md::PROFILE, en_ossan::PROFILE, en_girla::PROFILE, en_tana::PROFILE, en_elf::PROFILE, en_river_sound::PROFILE, demo_tre_lgt::PROFILE, bg_spot00_hanebasi::PROFILE, en_viewer::PROFILE, object_kankyo::PROFILE, en_dekubaba::PROFILE, en_karebaba::PROFILE, en_firefly::PROFILE, en_nutsball::PROFILE, item_shield::PROFILE, en_dekunuts::PROFILE, en_hintnuts::PROFILE, en_shopnuts::PROFILE, en_dns::PROFILE, en_st::PROFILE, en_goma::PROFILE, en_sw::PROFILE, en_si::PROFILE, door_shutter::PROFILE, bg_ydan_sp::PROFILE, obj_switch::PROFILE, obj_syokudai::PROFILE, elf_msg::PROFILE, elf_msg2::PROFILE, obj_kibako2::PROFILE, obj_lift::PROFILE, bg_ydan_maruta::PROFILE, obj_oshihiki::PROFILE, obj_makeoshihiki::PROFILE, bg_haka::PROFILE, obj_timeblock::PROFILE, obj_bombiwa::PROFILE, en_arrow::PROFILE, en_m_fire1::PROFILE, boss_goma::PROFILE, item_b_heart::PROFILE, door_warp1::PROFILE, demo_effect::PROFILE, demo_kankyo::PROFILE, bg_spot09_obj::PROFILE, bg_spot16_doughnut::PROFILE, demo_sa::PROFILE, obj_bean::PROFILE, en_owl::PROFILE, en_wood02::PROFILE, obj_mure2::PROFILE, obj_mure3::PROFILE, en_a_obj::PROFILE, door_ana::PROFILE, en_encount1::PROFILE, en_part::PROFILE, en_skb::PROFILE, en_peehat::PROFILE, en_hy::PROFILE, en_heishi4::PROFILE, en_dog::PROFILE, en_ma1::PROFILE, en_mu::PROFILE, en_tg::PROFILE, en_niw::PROFILE, en_niw_girl::PROFILE, en_gs::PROFILE, en_butte::PROFILE, obj_mure::PROFILE, en_wonder_talk::PROFILE, bg_toki_hikari::PROFILE, bg_mjin::PROFILE, en_heishi3::PROFILE, en_heishi2::PROFILE, bg_spot15_saku::PROFILE, bg_gate_shutter::PROFILE, en_light::PROFILE, obj_tsubo::PROFILE, bg_spot15_rrbox::PROFILE, en_ta::PROFILE, oceff_wipe::PROFILE, oceff_wipe2::PROFILE, oceff_wipe3::PROFILE, oceff_wipe4::PROFILE, oceff_spot::PROFILE, oceff_storm::PROFILE, en_okarina_effect::PROFILE, shot_sun::PROFILE, en_okarina_tag::PROFILE, en_heishi1::PROFILE, en_ex_ruppy::PROFILE, en_zl4::PROFILE, demo_im::PROFILE, en_cow::PROFILE, en_fu::PROFILE, bg_relay_objects::PROFILE, en_niw_lady::PROFILE, en_attack_niw::PROFILE, en_daiku_kakariko::PROFILE, en_toryo::PROFILE, en_hs2::PROFILE, en_ani::PROFILE, bg_spot01_fusya::PROFILE, bg_spot01_idohashira::PROFILE, bg_spot01_idomizu::PROFILE, bg_spot01_objects2::PROFILE, en_ssh::PROFILE, en_sth::PROFILE, en_cs::PROFILE, obj_makekinsuta::PROFILE, bg_spot02_objects::PROFILE, en_weather_tag::PROFILE, bg_breakwall::PROFILE, en_tk::PROFILE, en_it::PROFILE, en_rd::PROFILE, bg_spot05_soko::PROFILE, en_wf::PROFILE, en_sa::PROFILE, en_skj::PROFILE, en_skjneedle::PROFILE, en_dnt_nomal::PROFILE, en_ex_item::PROFILE, en_crow::PROFILE, en_in::PROFILE, en_ma2::PROFILE, en_ma3::PROFILE, en_horse_link_child::PROFILE, en_horse_normal::PROFILE, en_bom::PROFILE, en_bombf::PROFILE, en_tite::PROFILE, bg_spot18_obj::PROFILE, bg_spot18_shutter::PROFILE, en_du::PROFILE, bg_bombwall::PROFILE, bg_spot16_bombstone::PROFILE, en_hata::PROFILE, en_go2::PROFILE, bg_spot18_basket::PROFILE, bg_spot18_futa::PROFILE, en_gm::PROFILE, obj_hamishi::PROFILE, obj_hsblock::PROFILE, en_poh::PROFILE, en_po_field::PROFILE, bg_ddan_jd::PROFILE, bg_dodoago::PROFILE, en_dodojr::PROFILE, obj_elevator::PROFILE, en_zf::PROFILE, bg_gnd_darkmeiro::PROFILE, en_zl3::PROFILE, bg_zg::PROFILE, en_horse_zelda::PROFILE, en_horse_ganon::PROFILE, demo_gt::PROFILE, boss_ganon2::PROFILE, demo_gj::PROFILE, en_ds::PROFILE, en_zl2::PROFILE, en_zl1::PROFILE, demo_geff::PROFILE, end_title::PROFILE, demo_ec::PROFILE, en_eg::PROFILE, bg_gnd_firemeiro::PROFILE, bg_gnd_nisekabe::PROFILE, bg_gnd_soulmeiro::PROFILE, bg_gnd_iceblock::PROFILE, bg_gjyo_bridge::PROFILE, bg_heavy_block::PROFILE, demo_kekkai::PROFILE, bg_hidan_curtain::PROFILE, en_am::PROFILE, boss_dodongo::PROFILE, en_bdfire::PROFILE, demo_du::PROFILE, demo_go::PROFILE, en_encount2::PROFILE, en_fire_rock::PROFILE, bg_dy_yoseizo::PROFILE, en_dy_extra::PROFILE, en_m_thunder::PROFILE, eff_dust::PROFILE, bg_ddan_kd::PROFILE, en_g_switch::PROFILE, en_vm::PROFILE, en_dodongo::PROFILE, en_fish::PROFILE, en_insect::PROFILE, en_boom::PROFILE, arms_hook::PROFILE, en_diving_game::PROFILE, en_jj::PROFILE, bg_spot08_bakudankabe::PROFILE, bg_spot03_taki::PROFILE, en_okuta::PROFILE, en_kz::PROFILE, en_zo::PROFILE, obj_comb::PROFILE, bg_spot07_taki::PROFILE, item_etcetera::PROFILE, bg_spot06_objects::PROFILE, en_mk::PROFILE, en_ms::PROFILE, bg_bdan_switch::PROFILE, bg_bdan_objects::PROFILE, en_siofuki::PROFILE, en_weiyer::PROFILE, en_eiyer::PROFILE, en_bubble::PROFILE, en_bili::PROFILE, en_brob::PROFILE, en_rr::PROFILE, en_ba::PROFILE, en_bx::PROFILE, obj_kibako::PROFILE, obj_roomtimer::PROFILE, en_ru1::PROFILE, boss_va::PROFILE, item_ocarina::PROFILE, en_ganon_mant::PROFILE, en_bigokuta::PROFILE, en_vali::PROFILE, en_tp::PROFILE, en_trap::PROFILE, en_kakasi::PROFILE, en_kakasi2::PROFILE, en_kakasi3::PROFILE, en_fr::PROFILE, bg_toki_swd::PROFILE, door_toki::PROFILE, en_rl::PROFILE, demo_6k::PROFILE, en_xc::PROFILE, bg_spot00_break::PROFILE, en_horse::PROFILE, bg_umajump::PROFILE, bg_ingate::PROFILE, en_horse_game_check::PROFILE, en_po_relay::PROFILE, en_honotrap::PROFILE, en_mb::PROFILE, en_test::PROFILE, bg_mori_hineri::PROFILE, bg_mori_bigst::PROFILE, bg_mori_elevator::PROFILE, bg_mori_kaitenkabe::PROFILE, bg_mori_rakkatenjo::PROFILE, bg_mori_hashigo::PROFILE, bg_mori_hashira4::PROFILE, bg_mori_idomizu::PROFILE, obj_blockstop::PROFILE, obj_ice_poly::PROFILE, obj_dekujr::PROFILE, en_wallmas::PROFILE, en_floormas::PROFILE, en_bb::PROFILE, en_mag::PROFILE, en_po_sisters::PROFILE, bg_po_event::PROFILE, bg_po_syokudai::PROFILE, boss_ganondrof::PROFILE, en_fhg::PROFILE, en_fhg_fire::PROFILE, bg_hidan_dalm::PROFILE, bg_hidan_firewall::PROFILE, bg_hidan_fslift::PROFILE, bg_hidan_fwbig::PROFILE, bg_hidan_hamstep::PROFILE, bg_hidan_hrock::PROFILE, bg_hidan_kousi::PROFILE, bg_hidan_kowarerukabe::PROFILE, bg_hidan_rock::PROFILE, bg_hidan_rsekizou::PROFILE, bg_hidan_sekizou::PROFILE, bg_hidan_sima::PROFILE, bg_hidan_syoku::PROFILE, obj_warp2block::PROFILE, bg_spot17_bakudankabe::PROFILE, bg_spot17_funen::PROFILE, efc_erupc::PROFILE, en_fd::PROFILE, en_fd_fire::PROFILE, en_fw::PROFILE, en_bw::PROFILE, door_killer::PROFILE, en_yukabyun::PROFILE, boss_fd::PROFILE, boss_fd2::PROFILE, boss_mo::PROFILE, boss_sst::PROFILE, boss_tw::PROFILE, bg_sst_floor::PROFILE, en_vb_ball::PROFILE, bg_vb_sima::PROFILE, bg_ice_objects::PROFILE, bg_ice_shelter::PROFILE, bg_ice_shutter::PROFILE, bg_ice_turara::PROFILE, en_ice_hono::PROFILE, bg_mizu_bwall::PROFILE, bg_mizu_movebg::PROFILE, bg_mizu_shutter::PROFILE, bg_mizu_uzu::PROFILE, bg_mizu_water::PROFILE, en_blkobj::PROFILE, en_stream::PROFILE, bg_spot08_iceblock::PROFILE, en_ru2::PROFILE, en_torch2::PROFILE, en_tubo_trap::PROFILE, bg_haka_sgami::PROFILE, bg_haka_megane::PROFILE, bg_haka_meganebg::PROFILE, bg_haka_gate::PROFILE, bg_haka_huta::PROFILE, bg_haka_ship::PROFILE, bg_haka_trap::PROFILE, bg_haka_tubo::PROFILE, bg_haka_water::PROFILE, bg_haka_zou::PROFILE, bg_jya_lift::PROFILE, bg_jya_1flift::PROFILE, bg_jya_amishutter::PROFILE, bg_jya_kanaami::PROFILE, bg_jya_zurerukabe::PROFILE, bg_jya_block::PROFILE, bg_jya_goroiwa::PROFILE, bg_jya_bombiwa::PROFILE, bg_jya_bombchuiwa::PROFILE, bg_jya_megami::PROFILE, bg_jya_bigmirror::PROFILE, bg_jya_cobra::PROFILE, bg_jya_ironobj::PROFILE, bg_jya_haheniron::PROFILE, mir_ray::PROFILE, obj_lightswitch::PROFILE, en_tr::PROFILE, en_js::PROFILE, en_jsjutan::PROFILE, en_anubice::PROFILE, en_anubice_fire::PROFILE, en_anubice_tag::PROFILE, en_nb::PROFILE, bg_menkuri_eye::PROFILE, bg_menkuri_kaiten::PROFILE, bg_menkuri_nisekabe::PROFILE, bg_spot11_bakudankabe::PROFILE, bg_spot11_oasis::PROFILE, bg_spot12_gate::PROFILE, bg_spot12_saku::PROFILE, door_gerudo::PROFILE, demo_ext::PROFILE, en_yabusame_mark::PROFILE, en_po_desert::PROFILE, bg_spot01_idosoko::PROFILE, en_fz::PROFILE, en_sb::PROFILE, en_ny::PROFILE, en_dh::PROFILE, en_dha::PROFILE, demo_shd::PROFILE, en_syateki_niw::PROFILE, en_ge1::PROFILE, en_ge2::PROFILE, en_ge3::PROFILE, en_geldb::PROFILE, en_daiku::PROFILE, en_ik::PROFILE, demo_ik::PROFILE, en_reeba::PROFILE, en_mm2::PROFILE, arrow_fire::PROFILE, arrow_ice::PROFILE, arrow_light::PROFILE, magic_fire::PROFILE, magic_wind::PROFILE, magic_dark::PROFILE, bg_ganon_otyuka::PROFILE, boss_ganon::PROFILE, en_ganon_organ::PROFILE, en_changer::PROFILE, en_mm::PROFILE, en_dnt_demo::PROFILE, en_dnt_jiji::PROFILE, en_guest::PROFILE, en_hs::PROFILE, en_torch::PROFILE, en_gb::PROFILE, en_takara_man::PROFILE, en_bom_chu::PROFILE, en_bom_bowl_man::PROFILE, en_syateki_man::PROFILE, en_bom_bowl_pit::PROFILE, bg_bowl_wall::PROFILE, bg_bom_guard::PROFILE, en_wall_tubo::PROFILE, en_syateki_itm::PROFILE, fishing::PROFILE, en_go::PROFILE, en_clear_tag::PROFILE, en_sda::PROFILE, en_nwc::PROFILE, en_bird::PROFILE, en_lightbox::PROFILE, bg_pushbox::PROFILE, en_pu_box::PROFILE, en_scene_change::PROFILE, item_inbox::PROFILE, en_arow_trap::PROFILE, en_oe2::PROFILE, en_vase::PROFILE];

/// The constructors `Actor_Spawn` uses for ids this crate ports.
pub fn overlays() -> Overlays {
    let mut o = Overlays::default();
    o.register(oot_game::actor_ctx::ACTOR_PLAYER, Player::init);
    o.register(en_holl::ACTOR_EN_HOLL, en_holl::EnHoll::init);
    o.register(obj_hana::ACTOR_OBJ_HANA, obj_hana::ObjHana::init);
    o.register(en_ishi::ACTOR_EN_ISHI, en_ishi::EnIshi::init);
    o.register(en_kusa::ACTOR_EN_KUSA, en_kusa::EnKusa::init);
    o.register(en_kanban::ACTOR_EN_KANBAN, en_kanban::EnKanban::init);
    o.register(en_ko::ACTOR_EN_KO, en_ko::EnKo::init);
    o.register(en_door::ACTOR_EN_DOOR, en_door::EnDoor::init);
    o.register(en_wonder_talk2::ACTOR_EN_WONDER_TALK2, en_wonder_talk2::EnWonderTalk2::init);
    o.register(en_item00::ACTOR_EN_ITEM00, en_item00::EnItem00::init);
    o.register(bg_treemouth::ACTOR_BG_TREEMOUTH, bg_treemouth::BgTreemouth::init);
    o.register(en_box::ACTOR_EN_BOX, en_box::EnBox::init);
    o.register(en_wonder_item::ACTOR_EN_WONDER_ITEM, en_wonder_item::EnWonderItem::init);
    o.register(en_goroiwa::ACTOR_EN_GOROIWA, en_goroiwa::EnGoroiwa::init);
    o.register(en_md::ACTOR_EN_MD, en_md::EnMd::init);
    o.register(en_ossan::ACTOR_EN_OSSAN, en_ossan::EnOssan::init);
    o.register(en_girla::ACTOR_EN_GIRLA, en_girla::EnGirlA::init);
    o.register(en_tana::ACTOR_EN_TANA, en_tana::EnTana::init);
    o.register(en_elf::ACTOR_EN_ELF, en_elf::EnElf::init);
    o.register(en_river_sound::ACTOR_EN_RIVER_SOUND, en_river_sound::EnRiverSound::init);
    o.register(demo_tre_lgt::ACTOR_DEMO_TRE_LGT, demo_tre_lgt::DemoTreLgt::init);
    o.register(bg_spot00_hanebasi::ACTOR_BG_SPOT00_HANEBASI, bg_spot00_hanebasi::BgSpot00Hanebasi::init);
    o.register(en_viewer::ACTOR_EN_VIEWER, en_viewer::EnViewer::init);
    o.register(object_kankyo::ACTOR_OBJECT_KANKYO, object_kankyo::ObjectKankyo::init);
    o.register(en_dekubaba::ACTOR_EN_DEKUBABA, en_dekubaba::EnDekubaba::init);
    o.register(en_karebaba::ACTOR_EN_KAREBABA, en_karebaba::EnKarebaba::init);
    o.register(en_firefly::ACTOR_EN_FIREFLY, en_firefly::EnFirefly::init);
    o.register(en_nutsball::ACTOR_EN_NUTSBALL, en_nutsball::EnNutsball::init);
    o.register(item_shield::ACTOR_ITEM_SHIELD, item_shield::ItemShield::init);
    o.register(en_dekunuts::ACTOR_EN_DEKUNUTS, en_dekunuts::EnDekunuts::init);
    o.register(en_hintnuts::ACTOR_EN_HINTNUTS, en_hintnuts::EnHintnuts::init);
    o.register(en_shopnuts::ACTOR_EN_SHOPNUTS, en_shopnuts::EnShopnuts::init);
    o.register(en_dns::ACTOR_EN_DNS, en_dns::EnDns::init);
    o.register(en_st::ACTOR_EN_ST, en_st::EnSt::init);
    // Spawned as ACTOR_EN_GOMA; its profile's id (what the actor gets) is ACTOR_BOSS_GOMA.
    o.register(en_goma::ACTOR_EN_GOMA, en_goma::EnGoma::init);
    o.register(en_sw::ACTOR_EN_SW, en_sw::EnSw::init);
    o.register(en_si::ACTOR_EN_SI, en_si::EnSi::init);
    o.register(door_shutter::ACTOR_DOOR_SHUTTER, door_shutter::DoorShutter::init);
    o.register(bg_ydan_sp::ACTOR_BG_YDAN_SP, bg_ydan_sp::BgYdanSp::init);
    o.register(ACTOR_BG_YDAN_HASI, BgYdanHasi::init);
    o.register(bg_ydan_maruta::ACTOR_BG_YDAN_MARUTA, bg_ydan_maruta::BgYdanMaruta::init);
    o.register(obj_switch::ACTOR_OBJ_SWITCH, obj_switch::ObjSwitch::init);
    o.register(obj_syokudai::ACTOR_OBJ_SYOKUDAI, obj_syokudai::ObjSyokudai::init);
    o.register(elf_msg::ACTOR_ELF_MSG, elf_msg::ElfMsg::init);
    o.register(elf_msg2::ACTOR_ELF_MSG2, elf_msg2::ElfMsg2::init);
    o.register(obj_kibako2::ACTOR_OBJ_KIBAKO2, obj_kibako2::ObjKibako2::init);
    o.register(obj_lift::ACTOR_OBJ_LIFT, obj_lift::ObjLift::init);
    o.register(obj_oshihiki::ACTOR_OBJ_OSHIHIKI, obj_oshihiki::ObjOshihiki::init);
    o.register(obj_makeoshihiki::ACTOR_OBJ_MAKEOSHIHIKI, obj_makeoshihiki::ObjMakeoshihiki::init);
    o.register(bg_haka::ACTOR_BG_HAKA, bg_haka::BgHaka::init);
    o.register(obj_timeblock::ACTOR_OBJ_TIMEBLOCK, obj_timeblock::ObjTimeblock::init);
    o.register(obj_bombiwa::ACTOR_OBJ_BOMBIWA, obj_bombiwa::ObjBombiwa::init);
    o.register(en_arrow::ACTOR_EN_ARROW, en_arrow::EnArrow::init);
    o.register(en_m_fire1::ACTOR_EN_M_FIRE1, en_m_fire1::EnMFire1::init);
    o.register(en_goma::ACTOR_BOSS_GOMA, boss_goma::BossGoma::init);
    o.register(boss_goma::ACTOR_ITEM_B_HEART, item_b_heart::ItemBHeart::init);
    o.register(boss_goma::ACTOR_DOOR_WARP1, door_warp1::DoorWarp1::init);
    o.register(demo_effect::ACTOR_DEMO_EFFECT, demo_effect::DemoEffect::init);
    o.register(demo_kankyo::ACTOR_DEMO_KANKYO, demo_kankyo::DemoKankyo::init);
    o.register(bg_spot09_obj::ACTOR_BG_SPOT09_OBJ, bg_spot09_obj::BgSpot09Obj::init);
    o.register(bg_spot16_doughnut::ACTOR_BG_SPOT16_DOUGHNUT, bg_spot16_doughnut::BgSpot16Doughnut::init);
    o.register(demo_sa::ACTOR_DEMO_SA, demo_sa::DemoSa::init);
    o.register(en_ru2::ACTOR_EN_RU2, en_ru2::EnRu2::init);
    o.register(en_torch2::ACTOR_EN_TORCH2, en_torch2::EnTorch2::init);
    o.register(obj_bean::ACTOR_OBJ_BEAN, obj_bean::ObjBean::init);
    o.register(en_owl::ACTOR_EN_OWL, en_owl::EnOwl::init);
    o.register(en_wood02::ACTOR_EN_WOOD02, en_wood02::EnWood02::init);
    o.register(obj_mure2::ACTOR_OBJ_MURE2, obj_mure2::ObjMure2::init);
    o.register(obj_mure3::ACTOR_OBJ_MURE3, obj_mure3::ObjMure3::init);
    o.register(en_a_obj::ACTOR_EN_A_OBJ, en_a_obj::EnAObj::init);
    o.register(door_ana::ACTOR_DOOR_ANA, door_ana::DoorAna::init);
    o.register(en_encount1::ACTOR_EN_ENCOUNT1, en_encount1::EnEncount1::init);
    o.register(en_part::ACTOR_EN_PART, en_part::EnPart::init);
    o.register(en_mm2::ACTOR_EN_MM2, en_mm2::EnMm2::init);
    o.register(en_reeba::ACTOR_EN_REEBA, en_reeba::EnReeba::init);
    o.register(en_skb::ACTOR_EN_SKB, en_skb::EnSkb::init);
    o.register(en_peehat::ACTOR_EN_PEEHAT, en_peehat::EnPeehat::init);
    o.register(en_hy::ACTOR_EN_HY, en_hy::EnHy::init);
    o.register(en_heishi4::ACTOR_EN_HEISHI4, en_heishi4::EnHeishi4::init);
    o.register(en_dog::ACTOR_EN_DOG, en_dog::EnDog::init);
    o.register(en_ma1::ACTOR_EN_MA1, en_ma1::EnMa1::init);
    o.register(en_mu::ACTOR_EN_MU, en_mu::EnMu::init);
    o.register(en_tg::ACTOR_EN_TG, en_tg::EnTg::init);
    o.register(en_niw::ACTOR_EN_NIW, en_niw::EnNiw::init);
    o.register(en_niw_girl::ACTOR_EN_NIW_GIRL, en_niw_girl::EnNiwGirl::init);
    o.register(en_gs::ACTOR_EN_GS, en_gs::EnGs::init);
    o.register(en_butte::ACTOR_EN_BUTTE, en_butte::EnButte::init);
    o.register(obj_mure::ACTOR_OBJ_MURE, obj_mure::ObjMure::init);
    o.register(en_wonder_talk::ACTOR_EN_WONDER_TALK, en_wonder_talk::EnWonderTalk::init);
    o.register(bg_toki_hikari::ACTOR_BG_TOKI_HIKARI, bg_toki_hikari::BgTokiHikari::init);
    o.register(bg_toki_swd::ACTOR_BG_TOKI_SWD, bg_toki_swd::BgTokiSwd::init);
    o.register(door_toki::ACTOR_DOOR_TOKI, door_toki::DoorToki::init);
    o.register(bg_mjin::ACTOR_BG_MJIN, bg_mjin::BgMjin::init);
    o.register(en_heishi3::ACTOR_EN_HEISHI3, en_heishi3::EnHeishi3::init);
    o.register(en_heishi2::ACTOR_EN_HEISHI2, en_heishi2::EnHeishi2::init);
    o.register(bg_spot15_saku::ACTOR_BG_SPOT15_SAKU, bg_spot15_saku::BgSpot15Saku::init);
    o.register(bg_gate_shutter::ACTOR_BG_GATE_SHUTTER, bg_gate_shutter::BgGateShutter::init);
    o.register(en_light::ACTOR_EN_LIGHT, en_light::EnLight::init);
    o.register(obj_tsubo::ACTOR_OBJ_TSUBO, obj_tsubo::ObjTsubo::init);
    o.register(bg_spot15_rrbox::ACTOR_BG_SPOT15_RRBOX, bg_spot15_rrbox::BgSpot15Rrbox::init);
    o.register(en_ta::ACTOR_EN_TA, en_ta::EnTa::init);
    o.register(oceff_wipe::ACTOR_OCEFF_WIPE, oceff_wipe::OceffWipe::init);
    o.register(oceff_wipe2::ACTOR_OCEFF_WIPE2, oceff_wipe2::OceffWipe2::init);
    o.register(oceff_wipe3::ACTOR_OCEFF_WIPE3, oceff_wipe3::OceffWipe3::init);
    o.register(oceff_wipe4::ACTOR_OCEFF_WIPE4, oceff_wipe4::OceffWipe4::init);
    o.register(en_arrow::ACTOR_ARROW_FIRE, arrow_fire::init);
    o.register(en_arrow::ACTOR_ARROW_ICE, arrow_ice::init);
    o.register(en_arrow::ACTOR_ARROW_LIGHT, arrow_light::init);
    o.register(magic_fire::ACTOR_MAGIC_FIRE, magic_fire::MagicFire::init);
    o.register(magic_wind::ACTOR_MAGIC_WIND, magic_wind::MagicWind::init);
    o.register(magic_dark::ACTOR_MAGIC_DARK, magic_dark::MagicDark::init);
    o.register(oceff_spot::ACTOR_OCEFF_SPOT, oceff_spot::OceffSpot::init);
    o.register(oceff_storm::ACTOR_OCEFF_STORM, oceff_storm::OceffStorm::init);
    o.register(en_okarina_effect::ACTOR_EN_OKARINA_EFFECT, en_okarina_effect::EnOkarinaEffect::init);
    o.register(shot_sun::ACTOR_SHOT_SUN, shot_sun::ShotSun::init);
    o.register(en_okarina_tag::ACTOR_EN_OKARINA_TAG, en_okarina_tag::EnOkarinaTag::init);
    o.register(en_heishi1::ACTOR_EN_HEISHI1, en_heishi1::EnHeishi1::init);
    o.register(en_ex_ruppy::ACTOR_EN_EX_RUPPY, en_ex_ruppy::EnExRuppy::init);
    o.register(en_zl4::ACTOR_EN_ZL4, en_zl4::EnZl4::init);
    o.register(demo_im::ACTOR_DEMO_IM, demo_im::DemoIm::init);
    o.register(en_cow::ACTOR_EN_COW, en_cow::EnCow::init);
    o.register(en_fu::ACTOR_EN_FU, en_fu::EnFu::init);
    o.register(bg_relay_objects::ACTOR_BG_RELAY_OBJECTS, bg_relay_objects::BgRelayObjects::init);
    o.register(en_niw_lady::ACTOR_EN_NIW_LADY, en_niw_lady::EnNiwLady::init);
    o.register(en_attack_niw::ACTOR_EN_ATTACK_NIW, en_attack_niw::EnAttackNiw::init);
    o.register(en_daiku_kakariko::ACTOR_EN_DAIKU_KAKARIKO, en_daiku_kakariko::EnDaikuKakariko::init);
    o.register(en_toryo::ACTOR_EN_TORYO, en_toryo::EnToryo::init);
    o.register(en_hs2::ACTOR_EN_HS2, en_hs2::EnHs2::init);
    o.register(en_ani::ACTOR_EN_ANI, en_ani::EnAni::init);
    o.register(bg_spot01_fusya::ACTOR_BG_SPOT01_FUSYA, bg_spot01_fusya::BgSpot01Fusya::init);
    o.register(bg_spot01_idohashira::ACTOR_BG_SPOT01_IDOHASHIRA, bg_spot01_idohashira::BgSpot01Idohashira::init);
    o.register(bg_spot01_idomizu::ACTOR_BG_SPOT01_IDOMIZU, bg_spot01_idomizu::BgSpot01Idomizu::init);
    o.register(bg_spot01_objects2::ACTOR_BG_SPOT01_OBJECTS2, bg_spot01_objects2::BgSpot01Objects2::init);
    o.register(en_ssh::ACTOR_EN_SSH, en_ssh::EnSsh::init);
    o.register(en_sth::ACTOR_EN_STH, en_sth::EnSth::init);
    o.register(en_cs::ACTOR_EN_CS, en_cs::EnCs::init);
    o.register(obj_makekinsuta::ACTOR_OBJ_MAKEKINSUTA, obj_makekinsuta::ObjMakekinsuta::init);
    o.register(bg_spot02_objects::ACTOR_BG_SPOT02_OBJECTS, bg_spot02_objects::BgSpot02Objects::init);
    o.register(en_weather_tag::ACTOR_EN_WEATHER_TAG, en_weather_tag::EnWeatherTag::init);
    o.register(bg_breakwall::ACTOR_BG_BREAKWALL, bg_breakwall::BgBreakwall::init);
    o.register(en_tk::ACTOR_EN_TK, en_tk::EnTk::init);
    o.register(en_it::ACTOR_EN_IT, en_it::EnIt::init);
    o.register(en_rd::ACTOR_EN_RD, en_rd::EnRd::init);
    o.register(bg_spot05_soko::ACTOR_BG_SPOT05_SOKO, bg_spot05_soko::BgSpot05Soko::init);
    o.register(en_wf::ACTOR_EN_WF, en_wf::EnWf::init);
    o.register(en_sa::ACTOR_EN_SA, en_sa::EnSa::init);
    o.register(en_skj::ACTOR_EN_SKJ, en_skj::EnSkj::init);
    o.register(en_skjneedle::ACTOR_EN_SKJNEEDLE, en_skjneedle::EnSkjneedle::init);
    o.register(en_dnt_nomal::ACTOR_EN_DNT_NOMAL, en_dnt_nomal::EnDntNomal::init);
    o.register(en_ex_item::ACTOR_EN_EX_ITEM, en_ex_item::EnExItem::init);
    o.register(en_crow::ACTOR_EN_CROW, en_crow::EnCrow::init);
    o.register(en_in::ACTOR_EN_IN, en_in::EnIn::init);
    o.register(en_ma2::ACTOR_EN_MA2, en_ma2::EnMa2::init);
    o.register(en_ma3::ACTOR_EN_MA3, en_ma3::EnMa3::init);
    o.register(en_horse_link_child::ACTOR_EN_HORSE_LINK_CHILD, en_horse_link_child::EnHorseLinkChild::init);
    o.register(en_horse_normal::ACTOR_EN_HORSE_NORMAL, en_horse_normal::EnHorseNormal::init);
    o.register(en_bom::ACTOR_EN_BOM, en_bom::EnBom::init);
    o.register(en_bombf::ACTOR_EN_BOMBF, en_bombf::EnBombf::init);
    o.register(en_changer::ACTOR_EN_CHANGER, en_changer::EnChanger::init);
    o.register(en_takara_man::ACTOR_EN_TAKARA_MAN, en_takara_man::EnTakaraMan::init);
    o.register(en_mm::ACTOR_EN_MM, en_mm::EnMm::init);
    o.register(en_dnt_demo::ACTOR_EN_DNT_DEMO, en_dnt_demo::EnDntDemo::init);
    o.register(en_dnt_jiji::ACTOR_EN_DNT_JIJI, en_dnt_jiji::EnDntJiji::init);
    o.register(en_guest::ACTOR_EN_GUEST, en_guest::EnGuest::init);
    o.register(en_hs::ACTOR_EN_HS, en_hs::EnHs::init);
    o.register(en_torch::ACTOR_EN_TORCH, en_torch::EnTorch::init);
    o.register(en_gb::ACTOR_EN_GB, en_gb::EnGb::init);
    o.register(en_bom_chu::ACTOR_EN_BOM_CHU, en_bom_chu::EnBomChu::init);
    o.register(en_bom_bowl_man::ACTOR_EN_BOM_BOWL_MAN, en_bom_bowl_man::EnBomBowlMan::init);
    o.register(en_syateki_man::ACTOR_EN_SYATEKI_MAN, en_syateki_man::EnSyatekiMan::init);
    o.register(en_bom_bowl_pit::ACTOR_EN_BOM_BOWL_PIT, en_bom_bowl_pit::EnBomBowlPit::init);
    o.register(bg_bowl_wall::ACTOR_BG_BOWL_WALL, bg_bowl_wall::BgBowlWall::init);
    o.register(bg_bom_guard::ACTOR_BG_BOM_GUARD, bg_bom_guard::BgBomGuard::init);
    o.register(en_wall_tubo::ACTOR_EN_WALL_TUBO, en_wall_tubo::EnWallTubo::init);
    o.register(en_syateki_itm::ACTOR_EN_SYATEKI_ITM, en_syateki_itm::EnSyatekiItm::init);
    o.register(en_tite::ACTOR_EN_TITE, en_tite::EnTite::init);
    o.register(en_du::ACTOR_EN_DU, en_du::EnDu::init);
    o.register(bg_spot18_shutter::ACTOR_BG_SPOT18_SHUTTER, bg_spot18_shutter::BgSpot18Shutter::init);
    o.register(bg_spot18_obj::ACTOR_BG_SPOT18_OBJ, bg_spot18_obj::BgSpot18Obj::init);
    o.register(bg_spot16_bombstone::ACTOR_BG_SPOT16_BOMBSTONE, bg_spot16_bombstone::BgSpot16Bombstone::init);
    o.register(bg_bombwall::ACTOR_BG_BOMBWALL, bg_bombwall::BgBombwall::init);
    o.register(en_hata::ACTOR_EN_HATA, en_hata::EnHata::init);
    o.register(en_go2::ACTOR_EN_GO2, en_go2::EnGo2::init);
    o.register(bg_spot18_basket::ACTOR_BG_SPOT18_BASKET, bg_spot18_basket::BgSpot18Basket::init);
    o.register(bg_spot18_futa::ACTOR_BG_SPOT18_FUTA, bg_spot18_futa::BgSpot18Futa::init);
    o.register(en_gm::ACTOR_EN_GM, en_gm::EnGm::init);
    o.register(obj_hamishi::ACTOR_OBJ_HAMISHI, obj_hamishi::ObjHamishi::init);
    o.register(obj_hsblock::ACTOR_OBJ_HSBLOCK, obj_hsblock::ObjHsblock::init);
    o.register(en_poh::ACTOR_EN_POH, en_poh::EnPoh::init);
    o.register(en_po_field::ACTOR_EN_PO_FIELD, en_po_field::EnPoField::init);
    o.register(en_po_relay::ACTOR_EN_PO_RELAY, en_po_relay::EnPoRelay::init);
    o.register(en_honotrap::ACTOR_EN_HONOTRAP, en_honotrap::EnHonotrap::init);
    o.register(en_mb::ACTOR_EN_MB, en_mb::EnMb::init);
    o.register(en_test::ACTOR_EN_TEST, en_test::EnTest::init);
    o.register(bg_mori_hineri::ACTOR_BG_MORI_HINERI, bg_mori_hineri::BgMoriHineri::init);
    o.register(bg_mori_bigst::ACTOR_BG_MORI_BIGST, bg_mori_bigst::BgMoriBigst::init);
    o.register(bg_mori_elevator::ACTOR_BG_MORI_ELEVATOR, bg_mori_elevator::BgMoriElevator::init);
    o.register(bg_mori_kaitenkabe::ACTOR_BG_MORI_KAITENKABE, bg_mori_kaitenkabe::BgMoriKaitenkabe::init);
    o.register(bg_mori_rakkatenjo::ACTOR_BG_MORI_RAKKATENJO, bg_mori_rakkatenjo::BgMoriRakkatenjo::init);
    o.register(bg_mori_hashigo::ACTOR_BG_MORI_HASHIGO, bg_mori_hashigo::BgMoriHashigo::init);
    o.register(bg_mori_hashira4::ACTOR_BG_MORI_HASHIRA4, bg_mori_hashira4::BgMoriHashira4::init);
    o.register(bg_mori_idomizu::ACTOR_BG_MORI_IDOMIZU, bg_mori_idomizu::BgMoriIdomizu::init);
    o.register(obj_dekujr::ACTOR_OBJ_DEKUJR, obj_dekujr::ObjDekujr::init);
    o.register(obj_blockstop::ACTOR_OBJ_BLOCKSTOP, obj_blockstop::ObjBlockstop::init);
    o.register(obj_ice_poly::ACTOR_OBJ_ICE_POLY, obj_ice_poly::ObjIcePoly::init);
    o.register(en_wallmas::ACTOR_EN_WALLMAS, en_wallmas::EnWallmas::init);
    o.register(en_floormas::ACTOR_EN_FLOORMAS, en_floormas::EnFloormas::init);
    o.register(en_mag::ACTOR_EN_MAG, en_mag::EnMag::init);
    o.register(en_bb::ACTOR_EN_BB, en_bb::EnBb::init);
    o.register(en_po_sisters::ACTOR_EN_PO_SISTERS, en_po_sisters::EnPoSisters::init);
    o.register(bg_po_event::ACTOR_BG_PO_EVENT, bg_po_event::BgPoEvent::init);
    o.register(bg_po_syokudai::ACTOR_BG_PO_SYOKUDAI, bg_po_syokudai::BgPoSyokudai::init);
    o.register(boss_ganondrof::ACTOR_BOSS_GANONDROF, boss_ganondrof::BossGanondrof::init);
    o.register(en_fd::ACTOR_EN_FD, en_fd::EnFd::init);
    o.register(en_fd_fire::ACTOR_EN_FD_FIRE, en_fd_fire::EnFdFire::init);
    o.register(en_fw::ACTOR_EN_FW, en_fw::EnFw::init);
    o.register(en_bw::ACTOR_EN_BW, en_bw::EnBw::init);
    o.register(door_killer::ACTOR_DOOR_KILLER, door_killer::DoorKiller::init);
    o.register(en_yukabyun::ACTOR_EN_YUKABYUN, en_yukabyun::EnYukabyun::init);
    o.register(en_fhg::ACTOR_EN_FHG, en_fhg::EnfHG::init);
    o.register(en_fhg_fire::ACTOR_EN_FHG_FIRE, en_fhg_fire::EnFhgFire::init);
    o.register(boss_fd::ACTOR_BOSS_FD, boss_fd::BossFd::init);
    o.register(boss_fd2::ACTOR_BOSS_FD2, boss_fd2::BossFd2::init);
    o.register(boss_mo::ACTOR_BOSS_MO, boss_mo::BossMo::init);
    o.register(boss_sst::ACTOR_BOSS_SST, boss_sst::BossSst::init);
    o.register(boss_tw::ACTOR_BOSS_TW, boss_tw::BossTw::init);
    o.register(bg_sst_floor::ACTOR_BG_SST_FLOOR, bg_sst_floor::BgSstFloor::init);
    o.register(en_vb_ball::ACTOR_EN_VB_BALL, en_vb_ball::EnVbBall::init);
    o.register(bg_vb_sima::ACTOR_BG_VB_SIMA, bg_vb_sima::BgVbSima::init);
    o.register(bg_ice_objects::ACTOR_BG_ICE_OBJECTS, bg_ice_objects::BgIceObjects::init);
    o.register(bg_ice_shelter::ACTOR_BG_ICE_SHELTER, bg_ice_shelter::BgIceShelter::init);
    o.register(bg_ice_shutter::ACTOR_BG_ICE_SHUTTER, bg_ice_shutter::BgIceShutter::init);
    o.register(bg_ice_turara::ACTOR_BG_ICE_TURARA, bg_ice_turara::BgIceTurara::init);
    o.register(en_ice_hono::ACTOR_EN_ICE_HONO, en_ice_hono::EnIceHono::init);
    o.register(bg_mizu_bwall::ACTOR_BG_MIZU_BWALL, bg_mizu_bwall::BgMizuBwall::init);
    o.register(bg_mizu_movebg::ACTOR_BG_MIZU_MOVEBG, bg_mizu_movebg::BgMizuMovebg::init);
    o.register(bg_mizu_shutter::ACTOR_BG_MIZU_SHUTTER, bg_mizu_shutter::BgMizuShutter::init);
    o.register(bg_mizu_uzu::ACTOR_BG_MIZU_UZU, bg_mizu_uzu::BgMizuUzu::init);
    o.register(bg_mizu_water::ACTOR_BG_MIZU_WATER, bg_mizu_water::BgMizuWater::init);
    o.register(en_blkobj::ACTOR_EN_BLKOBJ, en_blkobj::EnBlkobj::init);
    o.register(en_stream::ACTOR_EN_STREAM, en_stream::EnStream::init);
    o.register(bg_dodoago::ACTOR_BG_DODOAGO, bg_dodoago::BgDodoago::init);
    o.register(bg_ddan_jd::ACTOR_BG_DDAN_JD, bg_ddan_jd::BgDdanJd::init);
    o.register(en_dodojr::ACTOR_EN_DODOJR, en_dodojr::EnDodojr::init);
    o.register(obj_elevator::ACTOR_OBJ_ELEVATOR, obj_elevator::ObjElevator::init);
    o.register(en_zf::ACTOR_EN_ZF, en_zf::EnZf::init);
    o.register(en_am::ACTOR_EN_AM, en_am::EnAm::init);
    o.register(bg_hidan_curtain::ACTOR_BG_HIDAN_CURTAIN, bg_hidan_curtain::BgHidanCurtain::init);
    o.register(bg_hidan_dalm::ACTOR_BG_HIDAN_DALM, bg_hidan_dalm::BgHidanDalm::init);
    o.register(bg_hidan_firewall::ACTOR_BG_HIDAN_FIREWALL, bg_hidan_firewall::BgHidanFirewall::init);
    o.register(bg_hidan_fslift::ACTOR_BG_HIDAN_FSLIFT, bg_hidan_fslift::BgHidanFslift::init);
    o.register(bg_hidan_fwbig::ACTOR_BG_HIDAN_FWBIG, bg_hidan_fwbig::BgHidanFwbig::init);
    o.register(bg_hidan_hamstep::ACTOR_BG_HIDAN_HAMSTEP, bg_hidan_hamstep::BgHidanHamstep::init);
    o.register(bg_hidan_hrock::ACTOR_BG_HIDAN_HROCK, bg_hidan_hrock::BgHidanHrock::init);
    o.register(bg_hidan_kousi::ACTOR_BG_HIDAN_KOUSI, bg_hidan_kousi::BgHidanKousi::init);
    o.register(bg_hidan_kowarerukabe::ACTOR_BG_HIDAN_KOWARERUKABE, bg_hidan_kowarerukabe::BgHidanKowarerukabe::init);
    o.register(bg_hidan_rock::ACTOR_BG_HIDAN_ROCK, bg_hidan_rock::BgHidanRock::init);
    o.register(bg_hidan_rsekizou::ACTOR_BG_HIDAN_RSEKIZOU, bg_hidan_rsekizou::BgHidanRsekizou::init);
    o.register(bg_hidan_sekizou::ACTOR_BG_HIDAN_SEKIZOU, bg_hidan_sekizou::BgHidanSekizou::init);
    o.register(bg_hidan_sima::ACTOR_BG_HIDAN_SIMA, bg_hidan_sima::BgHidanSima::init);
    o.register(bg_hidan_syoku::ACTOR_BG_HIDAN_SYOKU, bg_hidan_syoku::BgHidanSyoku::init);
    o.register(obj_warp2block::ACTOR_OBJ_WARP2BLOCK, obj_warp2block::ObjWarp2block::init);
    o.register(bg_spot17_bakudankabe::ACTOR_BG_SPOT17_BAKUDANKABE, bg_spot17_bakudankabe::BgSpot17Bakudankabe::init);
    o.register(bg_spot17_funen::ACTOR_BG_SPOT17_FUNEN, bg_spot17_funen::BgSpot17Funen::init);
    o.register(efc_erupc::ACTOR_EFC_ERUPC, efc_erupc::EfcErupc::init);
    o.register(bg_gnd_darkmeiro::ACTOR_BG_GND_DARKMEIRO, bg_gnd_darkmeiro::BgGndDarkmeiro::init);
    o.register(bg_gnd_firemeiro::ACTOR_BG_GND_FIREMEIRO, bg_gnd_firemeiro::BgGndFiremeiro::init);
    o.register(bg_gnd_nisekabe::ACTOR_BG_GND_NISEKABE, bg_gnd_nisekabe::BgGndNisekabe::init);
    o.register(bg_gnd_soulmeiro::ACTOR_BG_GND_SOULMEIRO, bg_gnd_soulmeiro::BgGndSoulmeiro::init);
    o.register(bg_gnd_iceblock::ACTOR_BG_GND_ICEBLOCK, bg_gnd_iceblock::BgGndIceblock::init);
    o.register(bg_gjyo_bridge::ACTOR_BG_GJYO_BRIDGE, bg_gjyo_bridge::BgGjyoBridge::init);
    o.register(bg_heavy_block::ACTOR_BG_HEAVY_BLOCK, bg_heavy_block::BgHeavyBlock::init);
    o.register(demo_kekkai::ACTOR_DEMO_KEKKAI, demo_kekkai::DemoKekkai::init);
    o.register(boss_dodongo::ACTOR_BOSS_DODONGO, boss_dodongo::BossDodongo::init);
    o.register(boss_va::ACTOR_BOSS_VA, boss_va::BossVa::init);
    o.register(item_ocarina::ACTOR_ITEM_OCARINA, item_ocarina::ItemOcarina::init);
    o.register(en_bdfire::ACTOR_EN_BDFIRE, en_bdfire::EnBdfire::init);
    o.register(demo_du::ACTOR_DEMO_DU, demo_du::DemoDu::init);
    o.register(demo_go::ACTOR_DEMO_GO, demo_go::DemoGo::init);
    o.register(en_encount2::ACTOR_EN_ENCOUNT2, en_encount2::EnEncount2::init);
    o.register(en_fire_rock::ACTOR_EN_FIRE_ROCK, en_fire_rock::EnFireRock::init);
    o.register(bg_dy_yoseizo::ACTOR_BG_DY_YOSEIZO, bg_dy_yoseizo::BgDyYoseizo::init);
    o.register(en_dy_extra::ACTOR_EN_DY_EXTRA, en_dy_extra::EnDyExtra::init);
    o.register(en_m_thunder::ACTOR_EN_M_THUNDER, en_m_thunder::EnMThunder::init);
    o.register(eff_dust::ACTOR_EFF_DUST, eff_dust::EffDust::init);
    o.register(bg_ddan_kd::ACTOR_BG_DDAN_KD, bg_ddan_kd::BgDdanKd::init);
    o.register(en_g_switch::ACTOR_EN_G_SWITCH, en_g_switch::EnGSwitch::init);
    o.register(en_vm::ACTOR_EN_VM, en_vm::EnVm::init);
    o.register(en_dodongo::ACTOR_EN_DODONGO, en_dodongo::EnDodongo::init);
    o.register(en_fish::ACTOR_EN_FISH, en_fish::EnFish::init);
    o.register(fishing::ACTOR_FISHING, fishing::Fishing::init);
    o.register(en_insect::ACTOR_EN_INSECT, en_insect::EnInsect::init);
    o.register(en_boom::ACTOR_EN_BOOM, en_boom::EnBoom::init);
    o.register(arms_hook::ACTOR_ARMS_HOOK, arms_hook::ArmsHook::init);
    o.register(en_diving_game::ACTOR_EN_DIVING_GAME, en_diving_game::EnDivingGame::init);
    o.register(en_jj::ACTOR_EN_JJ, en_jj::EnJj::init);
    o.register(bg_spot08_iceblock::ACTOR_BG_SPOT08_ICEBLOCK, bg_spot08_iceblock::BgSpot08Iceblock::init);
    o.register(bg_spot08_bakudankabe::ACTOR_BG_SPOT08_BAKUDANKABE, bg_spot08_bakudankabe::BgSpot08Bakudankabe::init);
    o.register(bg_spot03_taki::ACTOR_BG_SPOT03_TAKI, bg_spot03_taki::BgSpot03Taki::init);
    o.register(en_okuta::ACTOR_EN_OKUTA, en_okuta::EnOkuta::init);
    o.register(en_kz::ACTOR_EN_KZ, en_kz::EnKz::init);
    o.register(en_zo::ACTOR_EN_ZO, en_zo::EnZo::init);
    o.register(obj_comb::ACTOR_OBJ_COMB, obj_comb::ObjComb::init);
    o.register(bg_spot07_taki::ACTOR_BG_SPOT07_TAKI, bg_spot07_taki::BgSpot07Taki::init);
    o.register(item_etcetera::ACTOR_ITEM_ETCETERA, item_etcetera::ItemEtcetera::init);
    o.register(bg_spot06_objects::ACTOR_BG_SPOT06_OBJECTS, bg_spot06_objects::BgSpot06Objects::init);
    o.register(en_mk::ACTOR_EN_MK, en_mk::EnMk::init);
    o.register(en_ms::ACTOR_EN_MS, en_ms::EnMs::init);
    o.register(en_rr::ACTOR_EN_RR, en_rr::EnRr::init);
    o.register(en_brob::ACTOR_EN_BROB, en_brob::EnBrob::init);
    o.register(en_ru1::ACTOR_EN_RU1, en_ru1::EnRu1::init);
    o.register(en_ganon_mant::ACTOR_EN_GANON_MANT, en_ganon_mant::EnGanonMant::init);
    o.register(bg_ganon_otyuka::ACTOR_BG_GANON_OTYUKA, bg_ganon_otyuka::BgGanonOtyuka::init);
    o.register(boss_ganon::ACTOR_BOSS_GANON, boss_ganon::BossGanon::init);
    o.register(boss_ganon2::ACTOR_BOSS_GANON2, boss_ganon2::BossGanon2::init);
    o.register(demo_gj::ACTOR_DEMO_GJ, demo_gj::DemoGj::init);
    o.register(en_ganon_organ::ACTOR_EN_GANON_ORGAN, en_ganon_organ::EnGanonOrgan::init);
    o.register(en_bili::ACTOR_EN_BILI, en_bili::EnBili::init);
    o.register(en_bubble::ACTOR_EN_BUBBLE, en_bubble::EnBubble::init);
    o.register(en_eiyer::ACTOR_EN_EIYER, en_eiyer::EnEiyer::init);
    o.register(en_weiyer::ACTOR_EN_WEIYER, en_weiyer::EnWeiyer::init);
    o.register(en_siofuki::ACTOR_EN_SIOFUKI, en_siofuki::EnSiofuki::init);
    o.register(bg_bdan_objects::ACTOR_BG_BDAN_OBJECTS, bg_bdan_objects::BgBdanObjects::init);
    o.register(bg_bdan_switch::ACTOR_BG_BDAN_SWITCH, bg_bdan_switch::BgBdanSwitch::init);
    o.register(en_ba::ACTOR_EN_BA, en_ba::EnBa::init);
    o.register(en_bx::ACTOR_EN_BX, en_bx::EnBx::init);
    o.register(obj_kibako::ACTOR_OBJ_KIBAKO, obj_kibako::ObjKibako::init);
    o.register(obj_roomtimer::ACTOR_OBJ_ROOMTIMER, obj_roomtimer::ObjRoomtimer::init);
    o.register(en_bigokuta::ACTOR_EN_BIGOKUTA, en_bigokuta::EnBigokuta::init);
    o.register(en_vali::ACTOR_EN_VALI, en_vali::EnVali::init);
    o.register(en_tp::ACTOR_EN_TP, en_tp::EnTp::init);
    o.register(en_trap::ACTOR_EN_TRAP, en_trap::EnTrap::init);
    o.register(en_kakasi::ACTOR_EN_KAKASI, en_kakasi::EnKakasi::init);
    o.register(en_kakasi2::ACTOR_EN_KAKASI2, en_kakasi2::EnKakasi2::init);
    o.register(en_kakasi3::ACTOR_EN_KAKASI3, en_kakasi3::EnKakasi3::init);
    o.register(en_fr::ACTOR_EN_FR, en_fr::EnFr::init);
    o.register(en_rl::ACTOR_EN_RL, en_rl::EnRl::init);
    o.register(demo_6k::ACTOR_DEMO_6K, demo_6k::Demo6K::init);
    o.register(en_xc::ACTOR_EN_XC, en_xc::EnXc::init);
    o.register(bg_spot00_break::ACTOR_BG_SPOT00_BREAK, bg_spot00_break::BgSpot00Break::init);
    o.register(oot_game::horse::ACTOR_EN_HORSE, en_horse::EnHorse::init);
    o.register(bg_umajump::ACTOR_BG_UMAJUMP, bg_umajump::BgUmajump::init);
    o.register(bg_ingate::ACTOR_BG_INGATE, bg_ingate::BgInGate::init);
    o.register(en_horse_game_check::ACTOR_EN_HORSE_GAME_CHECK, en_horse_game_check::EnHorseGameCheck::init);
    o.register(en_tubo_trap::ACTOR_EN_TUBO_TRAP, en_tubo_trap::EnTuboTrap::init);
    o.register(bg_haka_sgami::ACTOR_BG_HAKA_SGAMI, bg_haka_sgami::BgHakaSgami::init);
    o.register(bg_haka_megane::ACTOR_BG_HAKA_MEGANE, bg_haka_megane::BgHakaMegane::init);
    o.register(bg_haka_meganebg::ACTOR_BG_HAKA_MEGANEBG, bg_haka_meganebg::BgHakaMeganeBG::init);
    o.register(bg_haka_gate::ACTOR_BG_HAKA_GATE, bg_haka_gate::BgHakaGate::init);
    o.register(bg_haka_huta::ACTOR_BG_HAKA_HUTA, bg_haka_huta::BgHakaHuta::init);
    o.register(bg_haka_ship::ACTOR_BG_HAKA_SHIP, bg_haka_ship::BgHakaShip::init);
    o.register(bg_haka_trap::ACTOR_BG_HAKA_TRAP, bg_haka_trap::BgHakaTrap::init);
    o.register(bg_haka_tubo::ACTOR_BG_HAKA_TUBO, bg_haka_tubo::BgHakaTubo::init);
    o.register(bg_haka_water::ACTOR_BG_HAKA_WATER, bg_haka_water::BgHakaWater::init);
    o.register(bg_haka_zou::ACTOR_BG_HAKA_ZOU, bg_haka_zou::BgHakaZou::init);
    o.register(bg_jya_lift::ACTOR_BG_JYA_LIFT, bg_jya_lift::BgJyaLift::init);
    o.register(bg_jya_1flift::ACTOR_BG_JYA_1FLIFT, bg_jya_1flift::BgJya1flift::init);
    o.register(bg_jya_amishutter::ACTOR_BG_JYA_AMISHUTTER, bg_jya_amishutter::BgJyaAmishutter::init);
    o.register(bg_jya_kanaami::ACTOR_BG_JYA_KANAAMI, bg_jya_kanaami::BgJyaKanaami::init);
    o.register(bg_jya_zurerukabe::ACTOR_BG_JYA_ZURERUKABE, bg_jya_zurerukabe::BgJyaZurerukabe::init);
    o.register(bg_jya_block::ACTOR_BG_JYA_BLOCK, bg_jya_block::BgJyaBlock::init);
    o.register(bg_jya_goroiwa::ACTOR_BG_JYA_GOROIWA, bg_jya_goroiwa::BgJyaGoroiwa::init);
    o.register(bg_jya_bombiwa::ACTOR_BG_JYA_BOMBIWA, bg_jya_bombiwa::BgJyaBombiwa::init);
    o.register(bg_jya_bombchuiwa::ACTOR_BG_JYA_BOMBCHUIWA, bg_jya_bombchuiwa::BgJyaBombchuiwa::init);
    o.register(bg_jya_megami::ACTOR_BG_JYA_MEGAMI, bg_jya_megami::BgJyaMegami::init);
    o.register(bg_jya_bigmirror::ACTOR_BG_JYA_BIGMIRROR, bg_jya_bigmirror::BgJyaBigmirror::init);
    o.register(bg_jya_cobra::ACTOR_BG_JYA_COBRA, bg_jya_cobra::BgJyaCobra::init);
    o.register(bg_jya_ironobj::ACTOR_BG_JYA_IRONOBJ, bg_jya_ironobj::BgJyaIronobj::init);
    o.register(bg_jya_haheniron::ACTOR_BG_JYA_HAHENIRON, bg_jya_haheniron::BgJyaHaheniron::init);
    o.register(mir_ray::ACTOR_MIR_RAY, mir_ray::MirRay::init);
    o.register(obj_lightswitch::ACTOR_OBJ_LIGHTSWITCH, obj_lightswitch::ObjLightswitch::init);
    o.register(en_tr::ACTOR_EN_TR, en_tr::EnTr::init);
    o.register(en_js::ACTOR_EN_JS, en_js::EnJs::init);
    o.register(en_jsjutan::ACTOR_EN_JSJUTAN, en_jsjutan::EnJsjutan::init);
    o.register(en_anubice::ACTOR_EN_ANUBICE, en_anubice::EnAnubice::init);
    o.register(en_anubice_fire::ACTOR_EN_ANUBICE_FIRE, en_anubice_fire::EnAnubiceFire::init);
    o.register(en_anubice_tag::ACTOR_EN_ANUBICE_TAG, en_anubice_tag::EnAnubiceTag::init);
    o.register(en_nb::ACTOR_EN_NB, en_nb::EnNb::init);
    o.register(en_zl3::ACTOR_EN_ZL3, en_zl3::EnZl3::init);
    o.register(bg_zg::ACTOR_BG_ZG, bg_zg::BgZg::init);
    o.register(en_horse_zelda::ACTOR_EN_HORSE_ZELDA, en_horse_zelda::EnHorseCourse::init);
    o.register(en_horse_ganon::ACTOR_EN_HORSE_GANON, en_horse_zelda::EnHorseCourse::init);
    o.register(en_zl2::ACTOR_EN_ZL2, en_zl2::EnZl2::init);
    o.register(en_zl1::ACTOR_EN_ZL1, en_zl1::EnZl1::init);
    o.register(demo_geff::ACTOR_DEMO_GEFF, demo_geff::DemoGeff::init);
    o.register(end_title::ACTOR_END_TITLE, end_title::EndTitle::init);
    o.register(en_ds::ACTOR_EN_DS, en_ds::EnDs::init);
    o.register(demo_gt::ACTOR_DEMO_GT, demo_gt::DemoGt::init);
    o.register(demo_ec::ACTOR_DEMO_EC, demo_ec::DemoEc::init);
    o.register(en_eg::ACTOR_EN_EG, en_eg::EnEg::init);
    o.register(bg_menkuri_eye::ACTOR_BG_MENKURI_EYE, bg_menkuri_eye::BgMenkuriEye::init);
    o.register(bg_menkuri_kaiten::ACTOR_BG_MENKURI_KAITEN, bg_menkuri_kaiten::BgMenkuriKaiten::init);
    o.register(bg_menkuri_nisekabe::ACTOR_BG_MENKURI_NISEKABE, bg_menkuri_nisekabe::BgMenkuriNisekabe::init);
    o.register(bg_spot11_bakudankabe::ACTOR_BG_SPOT11_BAKUDANKABE, bg_spot11_bakudankabe::BgSpot11Bakudankabe::init);
    o.register(bg_spot11_oasis::ACTOR_BG_SPOT11_OASIS, bg_spot11_oasis::BgSpot11Oasis::init);
    o.register(bg_spot12_gate::ACTOR_BG_SPOT12_GATE, bg_spot12_gate::BgSpot12Gate::init);
    o.register(bg_spot12_saku::ACTOR_BG_SPOT12_SAKU, bg_spot12_saku::BgSpot12Saku::init);
    o.register(door_gerudo::ACTOR_DOOR_GERUDO, door_gerudo::DoorGerudo::init);
    o.register(demo_ext::ACTOR_DEMO_EXT, demo_ext::DemoExt::init);
    o.register(en_yabusame_mark::ACTOR_EN_YABUSAME_MARK, en_yabusame_mark::EnYabusameMark::init);
    o.register(en_po_desert::ACTOR_EN_PO_DESERT, en_po_desert::EnPoDesert::init);
    o.register(bg_spot01_idosoko::ACTOR_BG_SPOT01_IDOSOKO, bg_spot01_idosoko::BgSpot01Idosoko::init);
    o.register(en_fz::ACTOR_EN_FZ, en_fz::EnFz::init);
    o.register(en_sb::ACTOR_EN_SB, en_sb::EnSb::init);
    o.register(en_ny::ACTOR_EN_NY, en_ny::EnNy::init);
    o.register(en_dh::ACTOR_EN_DH, en_dh::EnDh::init);
    o.register(en_dha::ACTOR_EN_DHA, en_dha::EnDha::init);
    o.register(demo_shd::ACTOR_DEMO_SHD, demo_shd::DemoShd::init);
    o.register(en_syateki_niw::ACTOR_EN_SYATEKI_NIW, en_syateki_niw::EnSyatekiNiw::init);
    o.register(en_ge1::ACTOR_EN_GE1, en_ge1::EnGe1::init);
    o.register(en_ge2::ACTOR_EN_GE2, en_ge2::EnGe2::init);
    o.register(en_ge3::ACTOR_EN_GE3, en_ge3::EnGe3::init);
    o.register(en_geldb::ACTOR_EN_GELDB, en_geldb::EnGeldB::init);
    o.register(en_daiku::ACTOR_EN_DAIKU, en_daiku::EnDaiku::init);
    o.register(en_ik::ACTOR_EN_IK, en_ik::EnIk::init);
    o.register(demo_ik::ACTOR_DEMO_IK, demo_ik::DemoIk::init);
    o.register(en_go::ACTOR_EN_GO, en_go::EnGo::init);
    o.register(en_clear_tag::ACTOR_EN_CLEAR_TAG, en_clear_tag::EnClearTag::init);
    o.register(en_sda::ACTOR_EN_SDA, en_sda::EnSda::init);
    o.register(en_nwc::ACTOR_EN_NWC, en_nwc::EnNwc::init);
    o.register(en_bird::ACTOR_EN_BIRD, en_bird::EnBird::init);
    o.register(en_lightbox::ACTOR_EN_LIGHTBOX, en_lightbox::EnLightbox::init);
    o.register(bg_pushbox::ACTOR_BG_PUSHBOX, bg_pushbox::BgPushbox::init);
    o.register(en_pu_box::ACTOR_EN_PU_BOX, en_pu_box::EnPubox::init);
    o.register(en_scene_change::ACTOR_EN_SCENE_CHANGE, en_scene_change::EnSceneChange::init);
    o.register(item_inbox::ACTOR_ITEM_INBOX, item_inbox::ItemInbox::init);
    o.register(en_arow_trap::ACTOR_EN_AROW_TRAP, en_arow_trap::EnArowTrap::init);
    o.register(en_oe2::ACTOR_EN_OE2, en_oe2::EnOE2::init);
    o.register(en_vase::ACTOR_EN_VASE, en_vase::EnVase::init);
    o
}

/// The meshes the ported actors need baked (docs/adr/0012-actor-bakes.md), for the importer.
pub fn bakes() -> Vec<oot_game::pack::MeshBake> {
    let mut v = en_kanban::bakes();
    v.extend(en_ko::bakes());
    v.extend(en_door::bakes());
    v.extend(en_item00::bakes());
    v.extend(bg_treemouth::bakes());
    v.extend(en_box::bakes());
    v.extend(demo_tre_lgt::bakes());
    v.extend(en_md::bakes());
    v.extend(en_ossan::bakes());
    v.extend(en_tana::bakes());
    v.extend(en_elf::bakes());
    v.extend(bg_spot00_hanebasi::bakes());
    v.extend(en_viewer::bakes());
    v.extend(object_kankyo::bakes());
    v.extend(player::bakes());
    v.extend(en_shopnuts::bakes());
    v.extend(en_st::bakes());
    v.extend(en_goma::bakes());
    v.extend(boss_goma::bakes());
    v.extend(boss_dodongo::bakes());
    v.extend(boss_va::bakes());
    v.extend(en_bigokuta::bakes());
    v.extend(en_bdfire::bakes());
    v.extend(demo_6k::bakes());
    v.extend(demo_gt::bakes());
    v.extend(en_ds::bakes());
    v.extend(demo_ec::bakes());
    v.extend(en_horse_zelda::bakes());
    v.extend(demo_du::bakes());
    v.extend(bg_dy_yoseizo::bakes());
    v.extend(en_dy_extra::bakes());
    v.extend(en_m_thunder::bakes());
    v.extend(eff_dust::bakes());
    v.extend(door_warp1::bakes());
    v.extend(demo_effect::bakes());
    v.extend(demo_kankyo::bakes());
    v.extend(bg_spot16_doughnut::bakes());
    v.extend(demo_sa::bakes());
    v.extend(en_ru2::bakes());
    v.extend(en_torch2::bakes());
    v.extend(en_owl::bakes());
    v.extend(en_wood02::bakes());
    v.extend(en_a_obj::bakes());
    v.extend(en_part::bakes());
    v.extend(en_mm2::bakes());
    v.extend(en_reeba::bakes());
    v.extend(en_skb::bakes());
    v.extend(en_peehat::bakes());
    v.extend(en_sw::bakes());
    v.extend(door_shutter::bakes());
    v.extend(bg_ydan_sp::bakes());
    v.extend(bg_ydan_hasi::bakes());
    v.extend(obj_switch::bakes());
    v.extend(obj_syokudai::bakes());
    v.extend(obj_oshihiki::bakes());
    v.extend(obj_timeblock::bakes());
    // z_kankyo.c's rain and lightning bolts.
    v.extend(oot_game::weather::bakes());
    v.extend(oot_game::env_draw::bakes());
    v.extend(oot_game::lens::bakes());
    v.extend(oot_game::farores_wind::bakes());
    v.extend(oot_game::sandstorm::bakes());
    // The effects (z_effect_soft_sprite.c's overlays and z_effect.c's).
    v.extend(oot_game::effect::bakes());
    // z_actor.c's shadows (ActorShadow_Draw's lists).
    v.extend(oot_game::shadow::bakes());
    // The circle transition (z_fbdemo_circle.c).
    v.extend(oot_game::transition::bakes());
    // z_actor.c's target reticle.
    v.extend(oot_game::target::bakes());
    // The message box's sprites (docs/adr/0017-interface-sprites.md).
    v.extend(oot_game::message::bakes().iter().map(|b| b.mesh_bake()));
    // The HUD's.
    v.extend(oot_game::interface::bakes().iter().map(|b| b.mesh_bake()));
    v.extend(oot_game::map::bakes());
    // The pause menu's (docs/adr/0047-the-pause-menu.md).
    v.extend(oot_game::kaleido::gfx::mesh_bakes());
    v.extend(en_arrow::bakes());
    v.extend(en_hy::bakes());
    v.extend(en_heishi4::bakes());
    v.extend(en_dog::bakes());
    v.extend(en_ma1::bakes());
    v.extend(en_mu::bakes());
    v.extend(en_tg::bakes());
    v.extend(en_niw::bakes());
    v.extend(en_niw_girl::bakes());
    v.extend(en_gs::bakes());
    v.extend(en_butte::bakes());
    v.extend(bg_toki_hikari::bakes());
    v.extend(bg_toki_swd::bakes());
    v.extend(bg_mjin::bakes());
    v.extend(en_heishi2::bakes());
    v.extend(en_light::bakes());
    v.extend(en_ta::bakes());
    v.extend(oceff_wipe::bakes());
    v.extend(oceff_wipe2::bakes());
    v.extend(oceff_wipe3::bakes());
    v.extend(oceff_wipe4::bakes());
    v.extend(arrow_fire::bakes());
    v.extend(arrow_ice::bakes());
    v.extend(arrow_light::bakes());
    v.extend(magic_fire::bakes());
    v.extend(magic_wind::bakes());
    v.extend(magic_dark::bakes());
    v.extend(oceff_spot::bakes());
    v.extend(oceff_storm::bakes());
    v.extend(en_zl4::bakes());
    v.extend(demo_im::bakes());
    v.extend(en_cow::bakes());
    v.extend(en_fu::bakes());
    v.extend(en_niw_lady::bakes());
    v.extend(en_daiku_kakariko::bakes());
    v.extend(en_toryo::bakes());
    v.extend(en_hs2::bakes());
    v.extend(en_ani::bakes());
    v.extend(bg_spot01_idomizu::bakes());
    v.extend(en_ssh::bakes());
    v.extend(en_sth::bakes());
    v.extend(en_cs::bakes());
    v.extend(bg_spot02_objects::bakes());
    v.extend(en_tk::bakes());
    v.extend(en_rd::bakes());
    v.extend(en_wf::bakes());
    v.extend(en_sa::bakes());
    v.extend(en_holl::bakes());
    v.extend(en_skj::bakes());
    v.extend(en_dnt_nomal::bakes());
    v.extend(en_ex_item::bakes());
    v.extend(en_crow::bakes());
    v.extend(en_in::bakes());
    // En_Ma2's and En_Ma3's (one model, object_ma2's gMalonAdultSkel).
    v.extend(en_ma2::bakes());
    v.extend(en_horse_link_child::bakes());
    v.extend(en_horse_normal::bakes());
    v.extend(en_bom::bakes());
    v.extend(en_bombf::bakes());
    v.extend(en_takara_man::bakes());
    v.extend(en_mm::bakes());
    v.extend(en_dnt_jiji::bakes());
    v.extend(en_guest::bakes());
    v.extend(en_hs::bakes());
    v.extend(en_gb::bakes());
    v.extend(en_syateki_man::bakes());
    v.extend(bg_bowl_wall::bakes());
    v.extend(en_bom_bowl_man::bakes());
    v.extend(en_bom_chu::bakes());
    v.extend(en_tite::bakes());
    v.extend(en_du::bakes());
    v.extend(en_hata::bakes());
    v.extend(en_go2::bakes());
    v.extend(en_gm::bakes());
    v.extend(obj_hamishi::bakes());
    v.extend(obj_hsblock::bakes());
    v.extend(en_poh::bakes());
    v.extend(en_po_field::bakes());
    v.extend(en_po_relay::bakes());
    v.extend(en_honotrap::bakes());
    v.extend(en_mb::bakes());
    v.extend(en_test::bakes());
    v.extend(bg_mori_hineri::bakes());
    v.extend(bg_mori_bigst::bakes());
    v.extend(bg_mori_elevator::bakes());
    v.extend(bg_mori_kaitenkabe::bakes());
    v.extend(bg_mori_rakkatenjo::bakes());
    v.extend(bg_mori_hashigo::bakes());
    v.extend(bg_mori_hashira4::bakes());
    v.extend(bg_mori_idomizu::bakes());
    v.extend(obj_dekujr::bakes());
    v.extend(en_mag::bakes());
    v.extend(obj_ice_poly::bakes());
    v.extend(en_wallmas::bakes());
    v.extend(en_bb::bakes());
    v.extend(en_po_sisters::bakes());
    v.extend(bg_po_event::bakes());
    v.extend(boss_ganondrof::bakes());
    v.extend(en_fd::bakes());
    v.extend(en_fd_fire::bakes());
    v.extend(en_fw::bakes());
    v.extend(en_ge1::bakes());
    v.extend(en_ge2::bakes());
    v.extend(en_ge3::bakes());
    v.extend(en_geldb::bakes());
    v.extend(en_ik::bakes());
    v.extend(demo_ik::bakes());
    v.extend(en_bw::bakes());
    v.extend(door_killer::bakes());
    v.extend(en_yukabyun::bakes());
    v.extend(en_fhg::bakes());
    v.extend(en_fhg_fire::bakes());
    v.extend(boss_fd::bakes());
    v.extend(boss_fd2::bakes());
    v.extend(boss_mo::bakes());
    v.extend(boss_sst::bakes());
    v.extend(boss_tw::bakes());
    v.extend(bg_sst_floor::bakes());
    v.extend(en_vb_ball::bakes());
    v.extend(bg_vb_sima::bakes());
    v.extend(bg_ice_shelter::bakes());
    v.extend(bg_mizu_bwall::bakes());
    v.extend(bg_mizu_movebg::bakes());
    v.extend(bg_mizu_water::bakes());
    v.extend(bg_haka_gate::bakes());
    v.extend(bg_haka_tubo::bakes());
    v.extend(bg_haka_water::bakes());
    v.extend(en_blkobj::bakes());
    v.extend(en_stream::bakes());
    v.extend(en_zf::bakes());
    v.extend(en_am::bakes());
    v.extend(en_g_switch::bakes());
    v.extend(bg_hidan_curtain::bakes());
    v.extend(bg_hidan::bakes());
    v.extend(bg_spot17_bakudankabe::bakes());
    v.extend(bg_spot17_funen::bakes());
    v.extend(efc_erupc::bakes());
    v.extend(bg_hidan_fwbig::bakes());
    v.extend(bg_gnd_darkmeiro::bakes());
    v.extend(bg_gjyo_bridge::bakes());
    v.extend(demo_kekkai::bakes());
    v.extend(en_vm::bakes());
    v.extend(en_fish::bakes());
    v.extend(fishing::bakes());
    v.extend(en_insect::bakes());
    v.extend(en_boom::bakes());
    v.extend(arms_hook::bakes());
    v.extend(en_diving_game::bakes());
    v.extend(en_jj::bakes());
    v.extend(bg_spot03_taki::bakes());
    v.extend(en_kz::bakes());
    v.extend(en_zo::bakes());
    v.extend(bg_spot07_taki::bakes());
    v.extend(bg_spot06_objects::bakes());
    v.extend(en_mk::bakes());
    v.extend(en_siofuki::bakes());
    v.extend(en_eiyer::bakes());
    v.extend(en_bili::bakes());
    v.extend(en_rr::bakes());
    v.extend(en_ba::bakes());
    v.extend(en_bx::bakes());
    v.extend(en_ru1::bakes());
    v.extend(en_ganon_mant::bakes());
    v.extend(bg_ganon_otyuka::bakes());
    v.extend(boss_ganon::bakes());
    v.extend(boss_ganon2::bakes());
    v.extend(en_ganon_organ::bakes());
    v.extend(en_vali::bakes());
    v.extend(en_tp::bakes());
    v.extend(en_fr::bakes());
    v.extend(en_rl::bakes());
    v.extend(en_xc::bakes());
    v.extend(en_horse::bakes());
    v.extend(en_fz::bakes());
    v.extend(en_sb::bakes());
    v.extend(en_ny::bakes());
    v.extend(en_dh::bakes());
    v.extend(en_dha::bakes());
    v.extend(demo_shd::bakes());
    v.extend(bg_jya_bombchuiwa::bakes());
    v.extend(bg_jya_megami::bakes());
    v.extend(bg_jya_cobra::bakes());
    v.extend(mir_ray::bakes());
    v.extend(obj_lightswitch::bakes());
    v.extend(en_tr::bakes());
    v.extend(en_js::bakes());
    v.extend(en_jsjutan::bakes());
    v.extend(en_anubice_fire::bakes());
    v.extend(en_nb::bakes());
    v.extend(zelda2::bakes());
    v.extend(en_zl2::bakes());
    v.extend(en_zl1::bakes());
    v.extend(demo_geff::bakes());
    v.extend(end_title::bakes());
    v.extend(bg_menkuri_eye::bakes());
    v.extend(bg_spot11_oasis::bakes());
    v.extend(demo_ext::bakes());
    v.extend(en_po_desert::bakes());
    v.extend(en_go::bakes());
    v.extend(en_clear_tag::bakes());
    v.extend(en_sda::bakes());
    v.extend(en_nwc::bakes());
    v.extend(en_bird::bakes());
    v
}

/// `ACTOR_ARMS_HOOK` (`actor_table.h`: 0x0066): the hookshot's tip.
pub const ACTOR_ARMS_HOOK: i16 = 0x0066;

/// `Actor_GetProjectileActor`: the first hookshot tip or arrow in the item-action list (newest
/// first) other than `me`, within `radius` of `ref_actor`, still flying, whose next ten frames'
/// path (`speed × 10` along its yaw, `velocity.y + gravity × 10` up) crosses `ref_actor`'s
/// cylinder (`colChkInfo`'s radius and height: `CollisionCheck_CylSideVsLineSeg`). @bug (game):
/// the "still flying" check reads every projectile as a hookshot (`ArmsHook`'s `timer`, at 0x210);
/// for an arrow that's the top half of `unk_210.x`, so an arrow at x 0 (to 16 bits) is skipped.
pub fn actor_get_projectile_actor(play: &PlayState, ref_actor: &Actor, me: Option<ActorHandle>, radius: f32) -> Option<ActorHandle> {
    use eng_math::{cos_s, sin_s};
    use oot_game::actor_ctx::ACTORCAT_ITEMACTION;
    play.actors.category(ACTORCAT_ITEMACTION).iter().copied().find(|&h| {
        if Some(h) == me {
            return false;
        }
        let Some(a) = play.actors.get(h) else { return false };
        let p = a.base();
        if p.id != ACTOR_ARMS_HOOK && p.id != en_arrow::ACTOR_EN_ARROW {
            return false;
        }
        // ((ArmsHook*)actor)->timer == 0.
        let any = a.as_any();
        let timer_zero = match (any.downcast_ref::<arms_hook::ArmsHook>(), any.downcast_ref::<en_arrow::EnArrow>()) {
            (Some(hook), _) => hook.timer == 0,
            (_, Some(arrow)) => arrow.unk_210.x.to_bits() >> 16 == 0,
            _ => true,
        };
        if ref_actor.world_pos.distance(p.world_pos) > radius || timer_zero {
            return false;
        }
        let delta = Vec3::new((p.speed_xz * 10.0) * sin_s(p.world_rot.y), p.velocity.y + (p.gravity * 10.0), (p.speed_xz * 10.0) * cos_s(p.world_rot.y));
        let (mut sp90, mut sp84) = (Vec3::ZERO, Vec3::ZERO);
        let c = &ref_actor.col_chk_info;
        oot_game::collision_check::cyl_side_vs_line_seg(c.cyl_radius as f32, c.cyl_height as f32, 0.0, ref_actor.world_pos, p.world_pos, p.world_pos + delta, &mut sp90, &mut sp84) != 0
    })
}

/// `Player_IsBurningStickInRange(play, pos, xzRange, yRange)`: Link's lit Deku Stick's tip within
/// `xz_range` across of `pos` and 0 to `y_range` above it.
pub(crate) fn player_is_burning_stick_in_range(play: &PlayState, pos: Vec3, xz_range: f32, y_range: f32) -> bool {
    play.player.and_then(|h| play.actors.downcast::<Player>(h)).is_some_and(|p| p.is_burning_stick_in_range(pos, xz_range, y_range))
}

/// `Gfx_DrawDListOpa`: `file`'s display list `symbol` (baked with `Gfx_SetupDL_25Opa` in the
/// pack) at `Actor_Draw`'s model matrix.
pub(crate) fn gfx_draw_dlist_opa(out: &mut oot_game::play::DrawOut, file: &str, symbol: &str, rs: &oot_game::play::RenderState) {
    let m = oot_game::play::actor_draw_matrix(rs);
    out.opa.push(eng_gfx::DrawCmd::new(eng_gfx::MeshKey::named(oot_game::pack::keys::mesh(file, symbol)), m));
}

/// The game's assets for play from `pack`, with this crate's actors.
pub fn game_assets(pack: GamePack) -> anyhow::Result<Arc<GameAssets>> {
    Ok(Arc::new(GameAssets::load(pack, overlays())?))
}

/// `Play_Init` for `save.entrance_index` (see `oot_game::play_scene`).
pub fn play_entrance(assets: Arc<GameAssets>, data: Arc<GameData>, rules: Arc<PlayerRules>, save: SaveContext) -> anyhow::Result<PlayState> {
    PlayState::play_init(assets, data, rules, save)
}

/// A play state on `col` with Player (adult or child) standing at `pos`, facing `yaw`, and
/// both cameras behind it.
pub fn new_play(data: Arc<GameData>, rules: Arc<PlayerRules>, col: CollisionContext, adult: bool, pos: Vec3, yaw: i16) -> PlayState {
    let mut play = PlayState::new(data.clone(), rules, col, (pos, yaw), adult);
    let mut p = Player::new(&data, adult, pos, yaw);
    // Player_InitCommon's: the sword's trail.
    p.melee_weapon_effect_index = play.effect_add(oot_game::effect::EffectInit::Blure(oot_game::effect::blure::EffectBlureInit::Two(player::D_8085470C)));
    play.spawn(Box::new(p));
    play.respawn_player = Some(respawn_player);
    play.reset_cameras();
    play.reset_blending();
    play
}

/// The animations in objects without a skeleton, with the skeleton their actor plays them on,
/// for the importer.
pub fn foreign_anims() -> Vec<oot_game::pack::ForeignAnim> {
    let mut v = en_viewer::foreign_anims();
    v.extend(en_gm::foreign_anims());
    v.extend(en_ossan::foreign_anims());
    v.extend(en_zl3::foreign_anims());
    v.extend(en_zl2::foreign_anims());
    v.extend(boss_ganon::foreign_anims());
    v.extend(demo_ec::foreign_anims());
    v.extend(boss_ganon2::foreign_anims());
    v
}

/// Rebuilds Player at the play state's spawn, keeping its age (the sandbox's void-out).
fn respawn_player(play: &mut PlayState) {
    let (pos, yaw) = play.spawn;
    let data = play.data.clone();
    if let Some(p) = play.player.and_then(|h| play.actors.downcast_mut::<Player>(h)) {
        let (adult, trail) = (p.adult, p.melee_weapon_effect_index);
        *p = Player::new(&data, adult, pos, yaw);
        p.melee_weapon_effect_index = trail;
    }
}

/// Typed access to the ported actors in a play state.
pub trait PlayExt {
    /// `GET_PLAYER(play)`.
    fn player(&self) -> &Player;
    fn player_mut(&mut self) -> &mut Player;
    /// The dummy targets, oldest first.
    fn targets(&self) -> Vec<ActorHandle>;
    fn target(&self, i: usize) -> &Actor;
    fn target_mut(&mut self, i: usize) -> &mut Actor;
    /// The `Bg_Ydan_Hasi` platforms, oldest first.
    fn platforms(&self) -> Vec<ActorHandle>;
    fn platform(&self, i: usize) -> &BgYdanHasi;
    /// Moves Player to `pos` facing `yaw`, standing, with the cameras behind it (a test or
    /// sandbox start somewhere other than the entrance's spawn).
    fn place_player(&mut self, pos: Vec3, yaw: i16);
    /// Adds a dummy Z-target standing at `pos`.
    fn spawn_target(&mut self, pos: Vec3) -> ActorHandle;
    /// Adds a dummy whose touch hurts Link with `effect` (`HIT_SPECIAL_EFFECT_*`).
    fn spawn_hurting_target(&mut self, pos: Vec3, effect: u8) -> ActorHandle;
    /// Adds a `Bg_Ydan_Hasi` floating block (params `0xFF00`, as Master Quest's room 5 places it)
    /// with `header` (`gDTSlidingPlatformCol`) at `home` facing `yaw`, through its init
    /// (`BgYdanHasi_Init`, as `Actor_Spawn` would run it: the sandbox's course has no object
    /// banks), floating on the collision's `waterBoxes[1]`, with its collision built for the next
    /// frame.
    fn spawn_platform(&mut self, header: Arc<CollisionHeader>, home: Vec3, yaw: i16) -> ActorHandle;
}

impl PlayExt for PlayState {
    fn player(&self) -> &Player {
        self.player.and_then(|h| self.actors.downcast::<Player>(h)).expect("Player")
    }
    fn player_mut(&mut self) -> &mut Player {
        let h = self.player.expect("Player");
        self.actors.downcast_mut::<Player>(h).expect("Player")
    }
    fn targets(&self) -> Vec<ActorHandle> {
        let mut v: Vec<ActorHandle> = self.actors.category(ACTORCAT_ENEMY).iter().copied().filter(|&h| self.actors.actor(h).is_some_and(|a| a.id == ACTOR_SANDBOX_DUMMY_TARGET)).collect();
        v.reverse();
        v
    }
    fn target(&self, i: usize) -> &Actor {
        self.actors.actor(self.targets()[i]).unwrap()
    }
    fn target_mut(&mut self, i: usize) -> &mut Actor {
        let h = self.targets()[i];
        self.actors.actor_mut(h).unwrap()
    }
    fn platforms(&self) -> Vec<ActorHandle> {
        let mut v: Vec<ActorHandle> = self.actors.category(ACTORCAT_BG).iter().copied().filter(|&h| self.actors.actor(h).is_some_and(|a| a.id == ACTOR_BG_YDAN_HASI)).collect();
        v.reverse();
        v
    }
    fn platform(&self, i: usize) -> &BgYdanHasi {
        self.actors.downcast::<BgYdanHasi>(self.platforms()[i]).unwrap()
    }
    fn place_player(&mut self, pos: Vec3, yaw: i16) {
        let data = self.data.clone();
        let p = self.player_mut();
        let a = &mut p.actor;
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
    fn spawn_hurting_target(&mut self, pos: Vec3, effect: u8) -> ActorHandle {
        let h = self.spawn(Box::new(DummyTarget::hurting(pos, effect))).expect("spawn");
        self.reset_blending();
        h
    }
    fn spawn_target(&mut self, pos: Vec3) -> ActorHandle {
        let h = self.spawn(Box::new(DummyTarget::new(pos))).expect("spawn");
        self.reset_blending();
        h
    }
    fn spawn_platform(&mut self, header: Arc<CollisionHeader>, home: Vec3, yaw: i16) -> ActorHandle {
        // Actor_Spawn's copy of the profile and the placement.
        let mut a = Actor::new(home, yaw);
        bg_ydan_hasi::PROFILE.apply(&mut a);
        a.params = 0xFF00u16 as i16;
        let p = BgYdanHasi::init_with(a, self, Some(header));
        let h = self.spawn(Box::new(p)).expect("spawn");
        self.col.dyna.update_context();
        self.reset_blending();
        h
    }
}
