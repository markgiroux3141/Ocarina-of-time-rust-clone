//! Dev sandbox: the spikes' play mode. Link from the ROM on the synthetic test course or a
//! real scene, with the debug views, and the scripted headless runs that are the behaviour
//! regression suite (`scripts/golden.py`): contact sheets (`--sheet`), per-frame JSON traces
//! (`--trace`) and screenshots (`--screenshot`), all written to the git-ignored `out/`.

use std::path::PathBuf;

use anyhow::Result;
use clap::Parser;
use eng_input::pad::{BTN_A, BTN_B, BTN_Z, PadState};
use eng_render::{Renderer, Target};
use glam::Vec3;
use oot::{Assets, Options, SceneGfx, draw_frame, load_assets, new_play, new_play_at};
use oot_actors::PlayExt;
use oot_game::play::{PlayState, RenderFrame, scripted_input};

#[derive(Parser)]
#[command(about = "Dev sandbox: the test course or a scene, with scripted headless runs (contact sheets, traces, screenshots)")]
struct Cli {
    /// Load this scene from the ROM instead of the test course (e.g. spot04 = Kokiri
    /// Forest, spot00 = Hyrule Field, ydan = Deku Tree): rooms, lights, fog and collision.
    #[arg(long)]
    scene: Option<String>,
    /// Spawn point (index into the scene's spawn list).
    #[arg(long, default_value_t = 0)]
    spawn: usize,
    /// Time of day as HH:MM (`gSaveContext.save.dayTime`; a new save starts at 10:00).
    #[arg(long, default_value = "10:00")]
    time: String,
    /// Draw the scene's collision (coloured by surface class) instead of its rooms.
    #[arg(long)]
    collision: bool,
    /// Headless: fixed camera `eye_x,eye_y,eye_z,at_x,at_y,at_z` instead of the game camera.
    #[arg(long, value_delimiter = ',', allow_negative_numbers = true)]
    view: Vec<f32>,
    /// Use spike 03's follow camera instead of z_camera.c's (F3 toggles in the window).
    #[arg(long)]
    follow_camera: bool,
    /// Turn off foot IK (func_8008F87C) to compare (F4 toggles in the window).
    #[arg(long)]
    no_foot_ik: bool,
    /// Place a dummy Z-target this many units in front of the spawn (0 = none).
    #[arg(long, default_value_t = 0.0)]
    target: f32,
    /// The dummy targets hurt Link when he touches them: none (a plain hit), fire, ice,
    /// electric or knockback.
    #[arg(long)]
    target_hurts: Option<String>,
    /// Place Link at `x,y,z,yaw` (yaw in binary angle units) instead of the spawn or the
    /// script's start; works in scenes too.
    #[arg(long, value_delimiter = ',', allow_hyphen_values = true)]
    at: Vec<f32>,
    /// With --entrance: also spawn an actor, its object loaded first: `id,params,x,y,z,yaw` (the id
    /// and the params in decimal or 0x hex, the yaw in binary angle units), after --room and --at.
    /// Can be given more than once.
    #[arg(long, allow_hyphen_values = true)]
    spawn_actor: Vec<String>,
    /// With --entrance: after entering, change to this room as walking into it would (a debug
    /// start, the game's --room), before --at.
    #[arg(long)]
    room: Option<i8>,
    /// With --entrance: these switch flags set (hex, comma-separated), the game's --switch.
    #[arg(long, value_delimiter = ',')]
    switch: Vec<String>,
    /// With --entrance: these rooms cleared (comma-separated) before --room, the game's --clear.
    #[arg(long, value_delimiter = ',')]
    clear: Vec<i8>,
    /// Headless: contact sheet frame stride.
    #[arg(long, default_value_t = 2)]
    step: usize,
    /// Headless: run exactly this many game frames of the script (padding with idle frames or
    /// cutting it short; 0 = the script's own length).
    #[arg(long, default_value_t = 0)]
    frames: usize,
    /// Start as child Link.
    #[arg(long)]
    child: bool,
    /// Play a custom level: a folder the overworld editor (or `overworld build`) wrote, with
    /// level.json and textures/. Reloaded whenever it's rebuilt; --at places Link.
    #[arg(long)]
    level: Option<PathBuf>,
    /// With --level: enter it by Play_Init as a scene of its own (as the game's --level does),
    /// not in the spikes' view.
    #[arg(long)]
    in_game: bool,
    /// Headless: run a built-in script and write a contact sheet PNG.
    #[arg(long)]
    sheet: Option<PathBuf>,
    /// Headless: run a built-in script and write a per-frame JSON trace.
    #[arg(long)]
    trace: Option<PathBuf>,
    /// Script for --sheet / --trace: run-roll, ledge, pit, stairs, walls, turn, idle, still,
    /// forward, hold, crawl, tour, climb50, climb70, climb100, hang, ramp-stand, target, parallel, sword,
    /// swim, tread, platform, cup (C-Up: a house's viewpoint toggle), door (walk to a door and
    /// press A), open (press A where Link stands); with --entrance ENTR_KOKIRI_FOREST_3 also `house` (steers Link into his house and back
    /// out through the exits); with --entrance ENTR_LINKS_HOUSE_0 --child --preset deku-tree-open
    /// also `playthrough` (GAME-02's scripted run from Link's bed into the Deku Tree), and with
    /// --entrance ENTR_LINKS_HOUSE_0 --child (a new save) `sword-chest` (GAME-03's run through the
    /// crawlspace and past the boulder to the Kokiri Sword's chest), `mido-shop` (on to 40
    /// rupees, the Deku Shield from the Kokiri shop, both worn, and past Mido) and
    /// `new-save-deku-tree` (on into the meadow, the Deku Tree's talk answered yes, and into
    /// his mouth); with --entrance ENTR_DEKU_TREE_0 --child --preset deku-tree-inside also
    /// `deku-baba` (GAME-05's run: a Deku Baba's bite, then its stem cut, from a start by it on
    /// the top floor), `combat` (a withered Deku Baba and a Keese, the shield) and `scrub` (from a
    /// start in room 4: a Mad Scrub's nut bounced back, the scrub caught and killed); with
    /// --preset deku-tree-slingshot-owned `pause` (GAME-05 5b's run: the pause menu, the slingshot
    /// onto C-Right, the map page, closed), and with any items `pause-pages` (the menu opened, its
    /// pages turned right four times, closed). Or `pad:` and steps typed in, each its held
    /// buttons and its frames (`pad:n10,u28,zd4,a1`): u d l r the stick, z a b, s for R, x c v the C buttons, m Start, q L, n nothing.
    #[arg(long, default_value = "run-roll")]
    script: String,
    /// Headless: one screenshot after the script, from the chase camera.
    #[arg(long)]
    screenshot: Option<PathBuf>,
    /// Headless: draw the collision wireframe over the mesh.
    #[arg(long)]
    wire: bool,
    /// A pack file or loose folder to use instead of the default pack.
    #[arg(long)]
    pack: Option<PathBuf>,
    /// Play from the tests' Master Quest pack (`oot import --mq-fixture`), and put the preset's
    /// flags as Master Quest's rooms have them ("mq:" before its name): the routes written in
    /// those rooms need it.
    #[arg(long, conflicts_with = "pack")]
    mq_fixture: bool,
    /// Enter by `Play_Init`: an `ENTR_*` name or index, or with no value the entrance to
    /// --scene at --spawn. Every placement spawns (ported or a placeholder), the room context
    /// loads and changes rooms, exits lead to other scenes. Without it a scene is the spikes'
    /// view: every room drawn and Player alone.
    #[arg(long, num_args = 0..=1, default_missing_value = "")]
    entrance: Option<String>,
    /// The game from its start: the title screen, then the file select, on --sram (or an SRAM in
    /// memory); with it also the `title` script: Start on the title screen, file 1 named and opened by
    /// way of the options, a copy and an erase.
    #[arg(long)]
    title: bool,
    /// Draw markers where unported actors (placeholders) are (P toggles in the window).
    #[arg(long)]
    placeholders: bool,
    /// A debug save preset for --entrance: deku-tree-open (the Deku Tree met and his mouth
    /// open), deku-tree-dead (also the tree dead, with the Kokiri Emerald), or
    /// sword-and-40-rupees (the Kokiri Sword worn and 40 rupees, for the shop).
    #[arg(long)]
    preset: Option<String>,
    /// Enter as the file select starts a new file: `ENTR_LINKS_HOUSE_0`, child, with the opening
    /// (`SaveContext::file_select_new`).
    #[arg(long)]
    new_file: bool,
    /// With --entrance: the save's cutscene index (0xFFF0 is layer 4, ...), as this debug ROM's
    /// map select can start a scene's cutscene layer.
    #[arg(long)]
    cutscene: Option<String>,
    /// Play file N (1 to 3) of the SRAM image (--sram; without it a fresh one, whose files are
    /// empty), as the file select loads it; with --new-file, a new file made in it.
    #[arg(long)]
    file: Option<usize>,
    /// The SRAM image to play on: read at the start (fresh if there's no file), written at the
    /// end of a headless run, and after each save in the window. Without it the SRAM is in
    /// memory: the sandbox never touches the game's save file.
    #[arg(long)]
    sram: Option<PathBuf>,
    /// Headless: also a screenshot after each of these frames, next to --screenshot
    /// (`<name>_<frame>.png`).
    #[arg(long, value_delimiter = ',')]
    shots_at: Vec<usize>,
    /// A sequence to play instead of the first scene's own (`gSequenceTable`'s index, 30 = the
    /// title theme): `Environment_ForcePlaySequence`.
    #[arg(long)]
    music: Option<u8>,
    /// Headless: run the audio library offline alongside (3 retraces a game frame) and write
    /// what the game's side did to it: the sequence commands (`Audio_QueueSeqCmd`) and the
    /// library's commands, by frame, with what each player plays.
    #[arg(long)]
    audio_log: Option<PathBuf>,
    /// Headless: run the audio library offline alongside and write the run's sound as a WAV.
    #[arg(long)]
    wav: Option<PathBuf>,
    /// In the window: no sound.
    #[arg(long)]
    no_audio: bool,
    #[arg(long, default_value_t = 1280)]
    width: u32,
    #[arg(long, default_value_t = 720)]
    height: u32,
}

fn options(cli: &Cli) -> Options {
    Options {
        scene: cli.scene.clone(),
        spawn: cli.spawn,
        time: cli.time.clone(),
        collision: cli.collision,
        view: cli.view.clone(),
        follow_camera: cli.follow_camera,
        no_foot_ik: cli.no_foot_ik,
        // The target script places a dummy 200 ahead unless --target says otherwise.
        target: if cli.target == 0.0 && cli.script == "target" { 200.0 } else { cli.target },
        target_hurts: cli.target_hurts.as_deref().map(|s| oot::parse_hit_effect(s).expect("--target-hurts")),
        at: cli.at.clone(),
        child: cli.child,
        pack: cli.pack.clone(),
        entrance: cli.entrance.clone(),
        placeholders: cli.placeholders,
        preset: cli.preset.clone(),
        new_file: cli.new_file,
        room: None,
        switches: cli.switch.iter().map(|s| oot::parse_switch_flag(s).expect("--switch")).collect(),
        clears: cli.clear.clone(),
        audio: !cli.no_audio,
        music: cli.music,
        audio_log: cli.audio_log.is_some(),
        level: cli.level.clone(),
        level_in_game: cli.in_game,
        file: cli.file,
        sram: cli.sram.clone(),
        cutscene: cli.cutscene.as_deref().map(|s| oot::parse_cutscene(s).expect("--cutscene")),
        title: cli.title,
        save_file: false,
    }
}

// ---------------------------------------------------------------------------------------
// Scripts for the headless modes.

fn stick(x: i8, y: i8) -> PadState {
    PadState { button: 0, stick_x: x, stick_y: y }
}

fn script(name: &str) -> Result<(Vec<PadState>, Option<(Vec3, i16)>)> {
    let rep = |p: PadState, n: usize| vec![p; n];
    let mut s = Vec::new();
    let start;
    match name {
        // The brief's example: stand, full stick forward for 40 frames, then A.
        "run-roll" => {
            s.extend(rep(stick(0, 0), 6));
            s.extend(rep(stick(0, 80), 40));
            s.push(PadState { button: BTN_A, stick_x: 0, stick_y: 80 });
            s.extend(rep(stick(0, 80), 14));
            s.extend(rep(stick(0, 0), 20));
            start = Some((Vec3::new(-300.0, 0.0, 800.0), -0x8000));
        }
        "ledge" => {
            s.extend(rep(stick(0, 0), 4));
            s.extend(rep(stick(0, 80), 26));
            s.extend(rep(stick(0, 0), 30));
            start = Some((Vec3::new(-700.0, 150.0, -700.0), 0x4000));
        }
        "pit" => {
            s.extend(rep(stick(0, 80), 14));
            s.extend(rep(stick(0, 0), 46));
            start = Some((Vec3::new(600.0, 0.0, -300.0), -0x8000));
        }
        "stairs" => {
            s.extend(rep(stick(0, 80), 50));
            start = Some((Vec3::new(150.0, 0.0, -300.0), -0x8000));
        }
        "walls" => {
            s.extend(rep(stick(0, 80), 60));
            start = Some((Vec3::new(-300.0, 0.0, 600.0), -0x8000));
        }
        "turn" => {
            s.extend(rep(stick(-26, 0), 12));
            s.extend(rep(stick(80, 0), 12));
            s.extend(rep(stick(0, -80), 16));
            start = Some((Vec3::new(-300.0, 0.0, 900.0), -0x8000));
        }
        "idle" => {
            s.extend(rep(stick(0, 0), 120));
            start = None;
        }
        // Run into the 50 / 70 / 100 high ledges (climb classes 2, 3, 4).
        "climb50" | "climb70" | "climb100" => {
            s.extend(rep(stick(0, 80), 45));
            s.extend(rep(stick(0, 0), 15));
            let z = match name { "climb50" => 550.0, "climb70" => 700.0, _ => 850.0 };
            start = Some((Vec3::new(560.0, 0.0, z), 0x4000));
        }
        // Walk slowly off the plateau, hang, then climb back up.
        "hang" => {
            s.extend(rep(stick(0, 30), 32));
            s.extend(rep(stick(0, 0), 16));
            s.extend(rep(stick(0, 80), 40));
            start = Some((Vec3::new(-540.0, 150.0, -700.0), 0x4000));
        }
        // Z-targeting a dummy 200 ahead: lock on, sidestep left, side hop, backflip, let go.
        "target" => {
            let z = |p: PadState| PadState { button: p.button | BTN_Z, ..p };
            s.push(stick(0, 0));
            s.push(z(stick(0, 0)));
            s.extend(rep(stick(0, 0), 12));
            s.extend(rep(stick(-80, 0), 24));
            s.push(PadState { button: BTN_A, stick_x: -80, stick_y: 0 });
            s.extend(rep(stick(0, 0), 16));
            s.push(stick(0, -80));
            s.push(PadState { button: BTN_A, stick_x: 0, stick_y: -80 });
            s.extend(rep(stick(0, 0), 20));
            s.push(z(stick(0, 0)));
            s.extend(rep(stick(0, 0), 6));
            start = None;
        }
        // Parallel mode: hold Z with nothing to target, strafe left, walk back, release.
        "parallel" => {
            let z = |p: PadState| PadState { button: p.button | BTN_Z, ..p };
            s.push(stick(0, 0));
            s.extend(rep(z(stick(0, 0)), 4));
            s.extend(rep(z(stick(-80, 0)), 16));
            s.extend(rep(z(stick(0, -80)), 16));
            s.extend(rep(stick(0, 0), 8));
            start = None;
        }
        // B three times, 15 frames apart (draw the sword and slash, then two more slashes: each
        // press comes after the combo's window, unk_844's 8 frames from B's release, so each
        // is a first slash), then A puts it away.
        "sword" => {
            let b = PadState { button: BTN_B, stick_x: 0, stick_y: 0 };
            s.extend(rep(stick(0, 0), 2));
            for _ in 0..3 {
                s.push(b);
                s.extend(rep(stick(0, 0), 14));
            }
            s.extend(rep(stick(0, 0), 10));
            s.push(PadState { button: BTN_A, stick_x: 0, stick_y: 0 });
            s.extend(rep(stick(0, 0), 16));
            start = None;
        }
        // The charged spin attack: B (the sword out, a slash), held on through the slash's 8
        // frames (Player_ActionHandler_8: the charge, Player_Action_80844E68, `unk_858` up 0.02 a
        // frame past its start), let go at 75: the big spin past 0.85, and En_M_Thunder's effect
        // with magic (the charge's glow, the spin's trail).
        "spin" => {
            let b = PadState { button: BTN_B, stick_x: 0, stick_y: 0 };
            s.extend(rep(stick(0, 0), 2));
            s.extend(rep(b, 75));
            s.extend(rep(stick(0, 0), 40));
            start = None;
        }
        // Run down the pool's ramp into deep water, tread water, dive holding A, rise and
        // surface, then swim back up the ramp and out.
        "swim" => {
            let a = PadState { button: BTN_A, stick_x: 0, stick_y: 0 };
            s.extend(rep(stick(0, 80), 30));
            s.extend(rep(stick(0, 0), 36));
            s.extend(rep(a, 50));
            s.extend(rep(stick(0, 0), 70));
            s.extend(rep(stick(0, -80), 80));
            start = Some((Vec3::new(-450.0, 0.0, 800.0), -0x4000));
        }
        // Ride the moving platform (Bg_Ydan_Hasi) across the channel, then run off its far
        // edge and jump to the bank.
        "platform" => {
            s.extend(rep(stick(0, 0), 44));
            s.extend(rep(stick(0, 80), 24));
            s.extend(rep(stick(0, 0), 12));
            start = Some((Vec3::new(650.0, 10.0, -200.0), 0x4000));
        }
        // Tread water, then swim a lap (for scenes, with --at).
        "tread" => {
            s.extend(rep(stick(0, 0), 60));
            s.extend(rep(stick(0, 80), 40));
            s.extend(rep(stick(80, 40), 20));
            start = None;
        }
        // Standing across ramp A (20.6°), for foot IK.
        "ramp-stand" => {
            s.extend(rep(stick(0, 0), 20));
            start = Some((Vec3::new(-700.0, 80.0, -300.0), 0x4000));
        }
        // The pause menu (GAME-05 5b): Start, its pages turned right four times (R), Start.
        "pause-pages" => {
            let press = |b: u16| PadState { button: b, stick_x: 0, stick_y: 0 };
            s.extend(rep(stick(0, 0), 60));
            s.push(press(eng_input::pad::BTN_START));
            s.extend(rep(stick(0, 0), 40));
            for _ in 0..4 {
                s.push(press(eng_input::pad::BTN_R));
                s.extend(rep(stick(0, 0), 25));
            }
            s.push(press(eng_input::pad::BTN_START));
            s.extend(rep(stick(0, 0), 20));
            start = None;
        }
        // `pad:u40,n5,zd12`: each step its held letters and its frames. u d l r the stick's ways,
        // z a b s (R) the buttons, x c v C-Left, C-Down and C-Right, n nothing.
        _ if name.starts_with("pad:") => {
            for step in name[4..].split(',') {
                let digits = step.trim_start_matches(|c: char| c.is_ascii_alphabetic());
                let held = &step[..step.len() - digits.len()];
                let mut p = stick(0, 0);
                for c in held.chars() {
                    match c {
                        'u' => p.stick_y = 80,
                        'd' => p.stick_y = -80,
                        'l' => p.stick_x = -80,
                        'r' => p.stick_x = 80,
                        'z' => p.button |= BTN_Z,
                        'a' => p.button |= BTN_A,
                        'b' => p.button |= eng_input::pad::BTN_B,
                        's' => p.button |= eng_input::pad::BTN_R,
                        'x' => p.button |= eng_input::pad::BTN_CLEFT,
                        'c' => p.button |= eng_input::pad::BTN_CDOWN,
                        'v' => p.button |= eng_input::pad::BTN_CRIGHT,
                        'm' => p.button |= eng_input::pad::BTN_START,
                        'q' => p.button |= eng_input::pad::BTN_L,
                        'n' => {}
                        c => panic!("--script {name}: no pad letter {c:?}"),
                    }
                }
                s.extend(rep(p, digits.parse().unwrap_or_else(|_| panic!("--script {name}: {step:?} has no frame count"))));
            }
            start = None;
        }
        // A few frames standing at the spawn (for screenshots).
        "still" => {
            s.extend(rep(stick(0, 0), 8));
            start = None;
        }
        // Stand, press C-Up (a house's fixed / pivot camera toggle), stand.
        "cup" => {
            s.extend(rep(stick(0, 0), 30));
            s.push(PadState { button: eng_input::pad::BTN_CUP, stick_x: 0, stick_y: 0 });
            s.extend(rep(stick(0, 0), 20));
            start = None;
        }
        // Stand (facing a door), press A, and wait for the door and its camera.
        "open" => {
            s.extend(rep(stick(0, 0), 30));
            s.push(PadState { button: BTN_A, stick_x: 0, stick_y: 0 });
            s.extend(rep(stick(0, 0), 100));
            start = None;
        }
        // Walk forward (to a door), press A, and wait for the door and its camera.
        "door" => {
            s.extend(rep(stick(0, 60), 12));
            s.extend(rep(stick(0, 0), 2));
            s.push(PadState { button: BTN_A, stick_x: 0, stick_y: 0 });
            s.extend(rep(stick(0, 0), 90));
            start = None;
        }
        // Run, curve left, curve right, then stop and let the camera recentre.
        "tour" => {
            s.extend(rep(stick(0, 80), 20));
            s.extend(rep(stick(-60, 60), 25));
            s.extend(rep(stick(60, 60), 25));
            s.extend(rep(stick(0, 0), 50));
            start = None;
        }
        // Walk forward from the spawn, then stand.
        "forward" => {
            s.extend(rep(stick(0, 80), 40));
            s.extend(rep(stick(0, 0), 10));
            start = None;
        }
        // Hold the stick forward the whole run (--frames long): up a ladder, along a path.
        "hold" => {
            s.extend(rep(stick(0, 80), 20000));
            start = None;
        }
        // Walk to a crawlspace in front, tap A at its mouth ("Enter"), and crawl on through.
        "crawl" => {
            s.extend(rep(stick(0, 50), 60));
            for _ in 0..10 {
                s.push(PadState { button: BTN_A, stick_x: 0, stick_y: 50 });
                s.extend(rep(stick(0, 50), 3));
            }
            s.extend(rep(stick(0, 80), 20000));
            start = None;
        }
        other => anyhow::bail!("unknown script {other}"),
    }
    Ok((s, start))
}

/// The `house` script: from Link's porch (`ENTR_KOKIRI_FOREST_3`), in through the door and back out,
/// steering at each frame like a player would.
struct HouseWalk {
    phase: usize,
    wait: usize,
}

impl HouseWalk {
    /// The next frame's pad, or `None` when done.
    fn next(&mut self, w: &PlayState) -> Option<PadState> {
        use oot_game::transition::{TRANS_MODE_OFF, TRANS_TRIGGER_OFF};
        let idle = PadState::default();
        let settled = w.transition.trigger == TRANS_TRIGGER_OFF && w.transition.mode == TRANS_MODE_OFF && format!("{:?}", w.player().action) != "ExitWalk";
        let target = |name: &str| oot_actors::script::exit_to(w, name).map(|(_, c)| oot_actors::script::stick_towards(w, c, 60.0));
        loop {
            match self.phase {
                // Arrive: the fade in and the start mode's walk.
                0 | 2 => {
                    if settled {
                        self.wait += 1;
                        if self.wait > 10 {
                            self.phase += 1;
                            self.wait = 0;
                            continue;
                        }
                    }
                    return Some(idle);
                }
                // Walk into the exit.
                1 | 3 => {
                    if w.transition.trigger != TRANS_TRIGGER_OFF {
                        self.phase += 1;
                        self.wait = w.scene_changes as usize;
                        continue;
                    }
                    let name = if self.phase == 1 { "ENTR_LINKS_HOUSE_1" } else { "ENTR_KOKIRI_FOREST_3" };
                    return Some(target(name).unwrap_or(idle));
                }
                // Wait for the scene change, then settle.
                4 => {
                    if w.scene_changes as usize > self.wait {
                        self.phase = 5;
                        self.wait = 0;
                        continue;
                    }
                    return Some(idle);
                }
                5 => {
                    if settled {
                        self.wait += 1;
                        if self.wait > 10 {
                            return None;
                        }
                    }
                    return Some(idle);
                }
                _ => return None,
            }
        }
    }
}

/// The script's play state: the script's start, or `--at`, or the spawn or entrance.
fn script_play(a: &Assets, cli: &Cli) -> Result<PlayState> {
    let route = oot_actors::playthrough::Route::from_script(&cli.script);
    if let Some(r) = route
        && (a.entrance.is_none()
            || cli.preset.as_deref() != r.preset()
            || !cli.child
            || cli.new_file != r.new_file()
            || cli.cutscene.as_deref().map(|c| oot::parse_cutscene(c).ok()).flatten() != r.cutscene()
            || (!r.new_file() && a.day_time != r.day_time()))
    {
        if r.new_file() {
            anyhow::bail!("the {} script needs --new-file --child", r.script());
        }
        let preset = r
            .preset()
            .map(|p| match p.strip_prefix("mq:") {
                Some(p) => format!(" --mq-fixture --preset {p}"),
                None => format!(" --preset {p}"),
            })
            .unwrap_or_default();
        let cutscene = r.cutscene().map(|c| format!(" --cutscene 0x{c:04X}")).unwrap_or_default();
        let time = r.time().map(|(h, m)| format!(" --time {h:02}:{m:02}")).unwrap_or_default();
        anyhow::bail!("the {} script needs --entrance {} --child{preset}{cutscene}{time}", r.script(), r.entrance());
    }
    if cli.script == "title" && !cli.title {
        anyhow::bail!("the title script needs --title");
    }
    let start = if cli.script == "house" || cli.script == "title" || route.is_some() { None } else { script(&cli.script)?.1 };
    let mut w = new_play(a, cli.child);
    if let (Some((p, y)), None) = (start, &cli.scene) {
        w = new_play_at(a, cli.child, p, y, true);
    }
    // A route's debug start (the Deku Baba's; in its room, the Mad Scrub's), unless --at puts
    // Link elsewhere.
    if let Some(r) = route
        && cli.at.is_empty()
    {
        r.debug_start(&mut w);
    }
    for &room in &a.start_clears {
        w.flags.set_clear(room);
    }
    for &flag in &a.start_switches {
        w.flags.set_switch(flag);
    }
    if let Some(room) = cli.room
        && a.entrance.is_some()
        && w.room_request(room)
    {
        // Room_RequestNewRoom, a frame for it to load, then Room_FinishRoomChange.
        w.tick_with(oot_game::play::scripted_input(PadState::default(), PadState::default()));
        w.room_change_done();
        // Again: the room change clears the temporary ones (0x38 and up).
        for &flag in &a.start_switches {
            w.flags.set_switch(flag);
        }
    }
    if let [x, y, z, yaw] = cli.at[..] {
        if a.entrance.is_some() {
            // Entered by Play_Init: every actor stays; Player moves.
            w.place_player(Vec3::new(x, y, z), yaw as i32 as i16);
        } else {
            // (The spikes placed no targets with --at.)
            w = new_play_at(a, cli.child, Vec3::new(x, y, z), yaw as i32 as i16, false);
        }
    }
    for s in &cli.spawn_actor {
        spawn_actor(&mut w, s)?;
    }
    Ok(w)
}

/// `--spawn-actor`: `Actor_Spawn` of `id,params,x,y,z,yaw`, its object spawned first when the scene
/// hasn't got it.
fn spawn_actor(w: &mut PlayState, arg: &str) -> Result<()> {
    let int = |s: &str| -> Result<i64> {
        let (neg, digits) = s.trim().strip_prefix('-').map_or((false, s.trim()), |d| (true, d));
        let v = digits.strip_prefix("0x").map_or_else(|| digits.parse(), |h| i64::from_str_radix(h, 16))?;
        Ok(if neg { -v } else { v })
    };
    let parts: Vec<&str> = arg.split(',').collect();
    let [id, params, x, y, z, yaw] = parts[..] else { anyhow::bail!("--spawn-actor takes id,params,x,y,z,yaw: {arg}") };
    let id = int(id)? as i16;
    let object = w.assets.as_ref().and_then(|a| a.actors.get(id)?.init.as_ref()).map(|i| i.object_id);
    let Some(object) = object else { anyhow::bail!("--spawn-actor: no actor {id:#x} (it needs --entrance)") };
    if w.object_ctx.get_index(object).is_none() {
        w.object_ctx.spawn(object);
    }
    let pos = Vec3::new(x.trim().parse()?, y.trim().parse()?, z.trim().parse()?);
    if let Err(e) = w.actor_spawn(id, pos, [0, int(yaw)? as i16, 0], int(params)? as i16) {
        anyhow::bail!("--spawn-actor: {arg}: {e:?}");
    }
    Ok(())
}

/// The audio side of a headless run, with what each player played by frame.
struct RunAudio {
    offline: oot_game::audio::offline::OfflineAudio,
    /// (frame, the four players' `seqId`s, `None` off) whenever they change.
    players: Vec<(usize, [Option<u8>; 4])>,
}

impl RunAudio {
    fn frame(&mut self, w: &mut PlayState, frame: usize) {
        self.offline.frame(w);
        let now = [0, 1, 2, 3].map(|p| self.offline.playing(p));
        if self.players.last().is_none_or(|(_, p)| *p != now) {
            self.players.push((frame, now));
        }
    }
}

fn run_script(
    mut w: PlayState,
    cli: &Cli,
    mut audio: Option<&mut RunAudio>,
    on_frame: &mut dyn FnMut(&mut PlayState, usize, &RenderFrame) -> Result<()>,
) -> Result<(PlayState, Vec<RenderFrame>, Vec<serde_json::Value>)> {
    let house = cli.script == "house";
    let mut title = (cli.script == "title").then(oot_actors::title_walk::TitleWalk::default);
    // The playthroughs steer themselves (oot_actors::playthrough) and mark each step in the trace.
    let mut playthrough = oot_actors::playthrough::Route::from_script(&cli.script).map(oot_actors::playthrough::Playthrough::for_route);
    let mut s = if house || title.is_some() || playthrough.is_some() { Vec::new() } else { script(&cli.script)?.0 };
    if cli.frames > 0 && !house && title.is_none() && playthrough.is_none() {
        s.resize(cli.frames, stick(0, 0));
    }
    let mut snaps = Vec::new();
    let mut trace: Vec<serde_json::Value> = Vec::new();
    let mut prev = PadState::default();
    let mut walk = HouseWalk { phase: 0, wait: 0 };
    let mut reset: Option<usize> = None;
    // Scene changes by frame, for the trace; the house walk and its phases ends the run.
    for i in 0.. {
        let cur = if let Some(run) = &mut playthrough {
            if cli.frames > 0 && i >= cli.frames {
                break;
            }
            let pad = run.next(&w);
            // A step is done on the state after the last frame.
            if let (Some(step), Some(t)) = (run.take_done(), trace.last_mut()) {
                t["step"] = serde_json::json!(step.name());
            }
            // The console's reset (Route::Save): the file loaded before this frame runs.
            if let Some(file) = run.take_reset() {
                w.console_reset(file, None)?;
                reset = Some(file);
            }
            match pad {
                Some(p) => p,
                None => break,
            }
        } else if let Some(walk) = &mut title {
            if cli.frames > 0 && i >= cli.frames {
                break;
            }
            match walk.next(&w)? {
                Some(p) => p,
                None => break,
            }
        } else if house {
            if i >= 2000 {
                anyhow::bail!("the house walk didn't finish (phase {})", walk.phase);
            }
            if cli.frames > 0 && i >= cli.frames {
                break;
            }
            match walk.next(&w) {
                Some(p) => p,
                None => break,
            }
        } else {
            match s.get(i) {
                Some(p) => *p,
                None => break,
            }
        };
        let cur = &cur;
        w.tick_with(scripted_input(prev, *cur));
        if let Some(a) = audio.as_deref_mut() {
            a.frame(&mut w, i + 1);
        }
        prev = *cur;
        if let Some(fs) = &w.file_select {
            // The file select (GAME-14): its modes, its cursor and what it shows.
            trace.push(serde_json::json!({
                "frame": i + 1,
                "input": { "x": cur.stick_x, "y": cur.stick_y, "buttons": cur.names() },
                "file_select": {
                    "menu_mode": fs.menu_mode,
                    "config_mode": fs.config_mode,
                    "select_mode": fs.select_mode,
                    "button": [fs.button_index, fs.confirm_button_index],
                    "timer": fs.action_timer,
                    "title": [fs.title_label, fs.next_title_label],
                    "warning": fs.warning_label,
                    "rot": fs.window_rot,
                    "key": [fs.char_index, fs.kbd_button, fs.new_file_name_char_count],
                    "names": fs.file_names,
                    "file_alpha": fs.file_button_alpha,
                    "sky": fs.zreg11,
                    "fill": fs.screen_fill_alpha,
                    "settings": [w.save.sound_setting, w.save.z_target_setting],
                    "quads": fs.gfx.quads.len(),
                    "sram_writes": w.sram.writes,
                },
            }));
            let snap = w.current_frame();
            on_frame(&mut w, i + 1, &snap)?;
            snaps.push(snap);
            continue;
        }
        let targets = w.targets();
        let p = w.player();
        trace.push(serde_json::json!({
            "frame": i + 1,
            "input": { "x": cur.stick_x, "y": cur.stick_y, "buttons": cur.names() },
            "action": format!("{:?}", p.action),
            "decomp_action": p.action.decomp_name(),
            "pos": [p.actor.world_pos.x, p.actor.world_pos.y, p.actor.world_pos.z],
            "linear_velocity": p.linear_velocity,
            "velocity_y": p.actor.velocity.y,
            "current_yaw": p.current_yaw,
            "shape_yaw": p.actor.shape_rot.y,
            "grounded": p.grounded(),
            "anim": w.data.anim_name(p.skel.animation),
            "anim_frame": p.skel.cur_frame,
            "walk_phase": p.unk_868,
            // The index of the locked-on target among the dummy targets, as the spikes wrote it.
            "target": p.focus_actor.and_then(|h| targets.iter().position(|&t| t == h)),
            "parallel": p.state1 & oot_actors::player::STATE1_17 != 0,
            "locked_on": p.state1 & oot_actors::player::STATE1_4 != 0,
            "root_joint": p.skel.joint[0],
            "root_rot": p.skel.joint[1],
            "y_offset": p.actor.shape_y_offset,
            "camera": { "eye": w.game_camera.eye.to_array(), "at": w.game_camera.at.to_array(), "dist": w.game_camera.dist, "fov": w.game_camera.fov, "input_yaw": w.game_camera.input_dir_yaw() },
        }));
        if w.assets.is_some() {
            // Play_Init runs: the scene, the rooms and the transition.
            let t = trace.last_mut().unwrap();
            t["scene"] = serde_json::json!(w.scene.as_ref().map(|s| s.short_name().to_string()));
            t["room"] = serde_json::json!([w.room_ctx.cur.num, w.room_ctx.prev.num]);
            t["transition"] = serde_json::json!({ "trigger": w.transition.trigger, "mode": w.transition.mode, "type": w.transition.ty, "next_entrance": w.transition.next_entrance_index, "fill": w.screen_fill() });
            t["entrance"] = serde_json::json!(w.save.entrance_index);
            t["actors"] = serde_json::json!(w.actors.total());
            let c = &w.game_camera;
            t["camera"]["setting"] = serde_json::json!(c.setting);
            t["camera"]["mode"] = serde_json::json!(c.mode);
            t["camera"]["bg_cam"] = serde_json::json!(c.bg_cam_index);
            t["viewpoint"] = serde_json::json!(w.viewpoint);
            // While time passes (GAME-06 milestone 3): the time and the sky's, and nightFlag.
            if w.env_statics.time_speed != 0 {
                t["clock"] = serde_json::json!([w.save.day_time, w.save.skybox_time, w.save.night_flag]);
            }
            // While a script runs or Link is in a cutscene mode (GAME-03 milestone 4): the
            // script, its state and frame, the active camera and Player's csMode.
            if w.cs_ctx.state != oot_game::cutscene::CS_STATE_IDLE || p.cs_mode != 0 {
                let cam = w.active_camera();
                t["cutscene"] = serde_json::json!({
                    "script": w.cs_ctx.segment.as_ref().map(|s| s.name.clone()),
                    "state": w.cs_ctx.state,
                    "frames": w.cs_ctx.frames,
                    "cs_mode": p.cs_mode,
                    "cam": w.active_cam_id,
                    "eye": cam.eye.to_array(),
                    "at": cam.at.to_array(),
                    "fov": cam.fov,
                });
            }
            // While paused (GAME-05 milestone 5b): the pause menu's state, main state, page, item
            // cursor (point, special position), the equip's flying icon and the C buttons' items.
            let pc = &w.pause_ctx;
            if pc.is_paused() {
                t["pause"] = serde_json::json!({
                    "state": pc.state,
                    "main": pc.main_state,
                    "page": pc.page_index,
                    "cursor": [pc.cursor_point[0], pc.cursor_special_pos],
                    "equip_anim": [pc.equip_anim_x, pc.equip_anim_y, pc.regs.wreg90, pc.equip_anim_alpha],
                    "c_items": &w.save.equips.button_items[1..],
                    "update_rate": w.r_update_rate,
                });
                // The save prompt (GAME-05 milestone 5c): its state, choice and pitch, and the
                // SRAM's writes.
                if pc.state == oot_game::kaleido::PAUSE_STATE_SAVE_PROMPT {
                    t["pause"]["save"] = serde_json::json!({
                        "prompt": pc.save_prompt_state,
                        "choice": pc.prompt_choice,
                        "pitch": pc.prompt_pitch,
                        "sram_writes": w.sram.writes,
                    });
                }
            }
            // The frame after the console's reset: the file loaded, and what it holds.
            if let Some(file) = reset.take() {
                t["reset"] = serde_json::json!({
                    "file": file,
                    "health": w.save.health,
                    "c_items": &w.save.equips.button_items[1..],
                    "saved_scene": w.save.saved_scene_id,
                });
            }
        }
        let snap = w.current_frame();
        on_frame(&mut w, i + 1, &snap)?;
        snaps.push(snap);
    }
    if let Some(t) = &title {
        println!("title: {}", t.steps(&w));
    }
    if let Some(run) = &playthrough {
        if let Some(f) = &run.failure {
            // The trace so far, to see where it stopped.
            if let Some(p) = &cli.trace {
                if let Some(d) = p.parent() {
                    std::fs::create_dir_all(d)?;
                }
                std::fs::write(p, serde_json::to_string_pretty(&serde_json::json!({ "script": cli.script, "failure": f, "frames": trace }))?)?;
                println!("{} ({} frames, stopped)", p.display(), trace.len());
            }
            anyhow::bail!("the playthrough stopped: {f}");
        }
        let steps: Vec<String> = run.steps.iter().map(|(s, f)| format!("{} at frame {f}", s.name())).collect();
        println!("{}: {}; texts {:x?}; drop {:?}; boulder waits {:?}", run.route.script(), steps.join(", "), run.texts, run.drop, run.boulder_waits);
    }
    Ok((w, snaps, trace))
}

fn headless(cli: &Cli) -> Result<()> {
    let mut a = load_assets(&options(cli))?;
    let (device, queue) = eng_render::headless_device()?;
    let mut r = Renderer::new(&device, &queue);
    let mut scene = SceneGfx::new(&a);
    // Screenshots during the run (the play state is only whole then: scenes change).
    let shot_path = |frame: usize| -> Option<PathBuf> {
        let p = cli.screenshot.as_ref()?;
        let stem = p.file_stem()?.to_string_lossy().to_string();
        Some(p.with_file_name(format!("{stem}_{frame}.png")))
    };
    let mut shots: Vec<(usize, PathBuf)> = cli.shots_at.iter().filter_map(|&f| shot_path(f).map(|p| (f, p))).collect();
    // A route that hears the ocarina runs the audio side (the scene's audio spec waits for it, and
    // the ocarina's playback counts its tasks).
    let route_audio = oot_actors::playthrough::Route::from_script(&cli.script).is_some_and(|r| r.needs_audio());
    let mut audio = if cli.audio_log.is_some() || cli.wav.is_some() || route_audio {
        let data = a.pack.audio_data()?;
        Some(RunAudio { offline: oot_game::audio::offline::OfflineAudio::new(&data, cli.wav.is_some()), players: Vec::new() })
    } else {
        None
    };
    // The depths Environment_GraphCallback reads, for the screenshots' lens flares and lights' halos:
    // a frame whose flares read the sun's, or the one before a shot with a glowing light, is drawn
    // small for the depths alone (they're draws only: the run's trace is the same without).
    let shooting = cli.screenshot.is_some();
    let probe_target = Target::new(&device, 320, 240);
    let (mut w, snaps, trace) = {
        let w = script_play(&a, cli)?;
        run_script(w, cli, audio.as_mut(), &mut |w, frame, snap| {
            let glows = shots.iter().any(|(f, _)| *f == frame + 1) && !w.glow_probes().is_empty();
            if shooting && (!w.env_draw.lens_flares.is_empty() || glows) {
                let depths = draw_frame(&mut r, &device, &queue, &probe_target, &mut a, &mut scene, w, snap, false);
                w.environment_graph_callback(&depths.unwrap_or_default());
            }
            if let Some(k) = shots.iter().position(|(f, _)| *f == frame) {
                let (_, p) = shots.remove(k);
                let t = Target::new(&device, cli.width, cli.height);
                draw_frame(&mut r, &device, &queue, &t, &mut a, &mut scene, w, snap, cli.wire);
                let px = t.read_rgba(&device, &queue)?;
                eng_app::save_png(&p, cli.width, cli.height, &px)?;
                println!("{}", p.display());
            }
            Ok(())
        })?
    };
    if let Some(run) = &audio {
        write_audio(cli, &w, run)?;
    }
    if let Some(p) = &cli.sram {
        oot::write_sram(p, &w.sram)?;
        println!("{} ({} writes)", p.display(), w.sram.writes);
    }
    if let Some(p) = &cli.trace {
        if let Some(d) = p.parent() {
            std::fs::create_dir_all(d)?;
        }
        std::fs::write(p, serde_json::to_string_pretty(&serde_json::json!({ "script": cli.script, "place": a.place, "frames": trace }))?)?;
        println!("{} ({} frames)", p.display(), trace.len());
    }
    if let Some(p) = &cli.screenshot {
        if !w.glow_probes().is_empty() {
            let depths = draw_frame(&mut r, &device, &queue, &probe_target, &mut a, &mut scene, &w, snaps.last().unwrap(), false);
            w.environment_graph_callback(&depths.unwrap_or_default());
        }
        let t = Target::new(&device, cli.width, cli.height);
        draw_frame(&mut r, &device, &queue, &t, &mut a, &mut scene, &w, snaps.last().unwrap(), cli.wire);
        let px = t.read_rgba(&device, &queue)?;
        eng_app::save_png(p, cli.width, cli.height, &px)?;
        println!("{}", p.display());
    }
    if let Some(p) = &cli.sheet {
        // Every `step` frames, 6 columns.
        let picks: Vec<usize> = (0..snaps.len()).step_by(cli.step.max(1)).collect();
        let (tw, th, cols) = (360u32, 270u32, 6u32);
        let rows = (picks.len() as u32).div_ceil(cols);
        let (sw, sh) = (tw * cols, th * rows);
        let mut sheet = vec![0u8; (sw * sh * 4) as usize];
        let t = Target::new(&device, tw, th);
        for (k, &i) in picks.iter().enumerate() {
            draw_frame(&mut r, &device, &queue, &t, &mut a, &mut scene, &w, &snaps[i], cli.wire);
            let px = t.read_rgba(&device, &queue)?;
            let (cx, cy) = (k as u32 % cols, k as u32 / cols);
            for y in 0..th {
                let dst = (((cy * th + y) * sw + cx * tw) * 4) as usize;
                let src = (y * tw * 4) as usize;
                sheet[dst..dst + (tw * 4) as usize].copy_from_slice(&px[src..src + (tw * 4) as usize]);
            }
        }
        eng_app::save_png(p, sw, sh, &sheet)?;
        let labels: Vec<String> = picks.iter().map(|&i| format!("{}:{}", i + 1, trace[i]["action"].as_str().unwrap_or(""))).collect();
        println!("{} ({} cells, left to right): {}", p.display(), picks.len(), labels.join(" "));
    }
    Ok(())
}

/// `--audio-log` and `--wav`.
fn write_audio(cli: &Cli, w: &PlayState, run: &RunAudio) -> Result<()> {
    let mkdir = |p: &PathBuf| -> Result<()> {
        if let Some(d) = p.parent() {
            std::fs::create_dir_all(d)?;
        }
        Ok(())
    };
    if let Some(p) = &cli.audio_log {
        mkdir(p)?;
        let log = w.audio.log.clone().unwrap_or_default();
        let op = |o: &eng_audio::GameOp| match *o {
            eng_audio::GameOp::Cmd(a, d) => format!("cmd {a:08X} {d:08X}"),
            eng_audio::GameOp::Schedule => "schedule".to_string(),
            eng_audio::GameOp::ResetCmdQueue => "reset cmd queue".to_string(),
            eng_audio::GameOp::ResetSpec(s) => format!("reset spec {s}"),
            eng_audio::GameOp::SetAudRand(v) => format!("sAudioRandom {v:08X}"),
        };
        let mut actor_numbers = std::collections::HashMap::new();
        let sfx_pos = |n: &mut std::collections::HashMap<oot_game::audio::sfx::SfxPos, usize>, p: oot_game::audio::sfx::SfxPos| match p {
            oot_game::audio::sfx::SfxPos::Default => "default".to_string(),
            oot_game::audio::sfx::SfxPos::FaroresWind => "farores wind".to_string(),
            oot_game::audio::sfx::SfxPos::Source(i) => format!("source {i}"),
            oot_game::audio::sfx::SfxPos::EffectSsPos(i) => format!("effect {i} pos"),
            oot_game::audio::sfx::SfxPos::EffectSsVec(i) => format!("effect {i} vec"),
            oot_game::audio::sfx::SfxPos::Actor(_) | oot_game::audio::sfx::SfxPos::ActorVec(..) => {
                let k = n.len();
                format!("actor {}", n.entry(p).or_insert(k))
            }
        };
        let json = serde_json::json!({
            "script": cli.script,
            "seq_cmds": log.seq_cmds.iter().map(|(f, c)| serde_json::json!([f, format!("{c:08X}")])).collect::<Vec<_>>(),
            "ops": log.ops.iter().map(|(f, o)| serde_json::json!([f, op(o)])).collect::<Vec<_>>(),
            "players": run.players.iter().map(|(f, p)| serde_json::json!([f, p])).collect::<Vec<_>>(),
            // Audio_PlaySfxGeneral's requests: the frame, the id, its name (the 0x800 bit is
            // the id's own: a name without it is the same row), and where: no position, a sound
            // source, or an actor's projectedPos (actors numbered as they first appear here).
            "sfx": log.sfx.iter().map(|(f, id, pos)| serde_json::json!([f, format!("{id:04X}"), w.audio.tables.sfx_name(*id).unwrap_or(""), sfx_pos(&mut actor_numbers, *pos)])).collect::<Vec<_>>(),
        });
        std::fs::write(p, serde_json::to_string_pretty(&json)?)?;
        println!("{} ({} sequence commands, {} sound effects, {} library commands)", p.display(), log.seq_cmds.len(), log.sfx.len(), log.ops.len());
    }
    if let Some(p) = &cli.wav {
        mkdir(p)?;
        let r = &run.offline.renderer;
        std::fs::write(p, eng_audio::wav::wav_bytes(&r.out, 2, r.output_rate()))?;
        println!("{} ({:.1} s)", p.display(), r.out.len() as f64 / 2.0 / r.output_rate() as f64);
    }
    Ok(())
}

fn main() -> Result<()> {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("warn")).init();
    let mut cli = Cli::parse();
    if cli.mq_fixture {
        cli.pack = Some(oot_game::pack::mq_pack_path()?);
        cli.preset = cli.preset.map(|p| if p.starts_with("mq:") { p } else { format!("mq:{p}") });
    }
    let cli = cli;
    if cli.sheet.is_some() || cli.trace.is_some() || cli.screenshot.is_some() || cli.audio_log.is_some() || cli.wav.is_some() {
        return headless(&cli);
    }
    oot::run_window(&options(&cli), "OoT clone: sandbox", cli.width, cli.height)
}
