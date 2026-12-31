//! Game framework ported from the decomp's `src/code`, kept apart from rendering: `PlayState`
//! and the frame (`z_play.c`), the actor system and the actor base (`z_actor.c`), SkelAnime for
//! Link (`z_skelanime.c`), the camera (`z_camera.c`), the target context, environment lights
//! (`z_kankyo.c`), foot IK (`z_player_lib.c`), what
//! collision surface types mean, per-frame room logic, the scene draw configs, Player's draw
//! rules, the game data tables, and the synthetic test course. Actors (the overlays) are in
//! `kit_play`.
//!
//! Everything the game needs from the ROM comes from the asset pack (`pack`): scenes and rooms
//! (`scene`), game tables, meshes, skeletons, animations and collision.
//!
//! Everything runs at the game's 20 Hz logic rate (`eng_math::GAME_HZ`). Units are the game's
//! world units; Link's model is drawn at actor scale 0.01.

pub mod actor;
pub mod afar;
pub mod actor_ctx;
pub mod actor_schema;
pub mod actor_table;
pub mod audio;
pub mod camera;
pub mod clock;
pub mod collision_check;
pub mod conversation;
pub mod copies;
pub mod course;
pub mod creature;
pub mod cutscene;
pub mod data;
pub mod draw;
pub mod effect;
pub mod elf_message;
pub mod env;
pub mod env_draw;
pub mod lens;
pub mod face_reaction;
pub mod facts;
pub mod farores_wind;
pub mod file_select;
pub mod flames;
pub mod footik;
pub mod game_over;
pub mod game_state;
pub mod get_item;
pub mod gbi;
pub mod horse;
pub mod interface;
pub mod item;
pub mod kaleido;
pub mod letterbox;
pub mod magic;
pub mod lights;
pub mod looks;
pub mod map;
pub mod message;
pub mod message_text;
pub mod item_names;
pub mod npc;
pub mod object_ctx;
pub mod onepoint;
pub mod own_items;
pub mod own_songs;
pub mod pack;
pub mod path;
pub mod place_model;
pub mod places;
pub mod play;
pub mod play_scene;
pub mod player_lib;
pub mod quake;
pub mod room;
pub mod sandstorm;
pub mod rumble;
pub mod save;
pub mod scene;
pub mod scene_table;
pub mod shadow;
pub mod shop;
pub mod sfx_source;
pub mod skelanime;
pub mod skelanime_std;
pub mod skel_curve;
pub mod skin;
pub mod skybox;
pub mod spawn;
pub mod sram;
pub mod sprite;
pub mod surface;
pub mod sys_matrix;
pub mod target;
pub mod things;
pub mod timer;
pub mod title_card;
pub mod weather;
pub mod transition;
pub mod view;
