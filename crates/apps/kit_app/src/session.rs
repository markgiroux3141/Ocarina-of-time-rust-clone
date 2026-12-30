//! A project being played: started, and kept up with as its files change.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::SystemTime;

use anyhow::{Context, Result, bail};
use glam::Vec3;
use kit_play::PlayExt;
use kit_project::{Age, Facing, Problem, Project, Spawn, TimeOfDay};
use kit_world::audio::GameAudio;
use kit_world::facts::Facts;
use kit_world::pack::GamePack;
use kit_world::place_model;
use kit_world::places::{self, World};
use kit_world::play::PlayState;

use crate::save::{self, Saved};

/// What to play, and what to have other than as the project says.
#[derive(Debug, Clone, Default)]
pub struct Start {
    pub folder: PathBuf,
    /// Start here rather than where a new game does.
    pub place: Option<String>,
    pub spawn: Option<String>,
    pub at: Option<(Vec3, Facing)>,
    pub link: Option<Age>,
    pub time: Option<TimeOfDay>,
    pub all_items: bool,
    /// An asset pack other than the current one.
    pub pack: Option<PathBuf>,
    /// Carry on with the saved game.
    pub carry_on: bool,
    /// Where games are saved, other than the player's saves.
    pub saves: Option<PathBuf>,
}

pub struct Session {
    pub start: Start,
    pub project: Project,
    pub world: World,
    pub play: PlayState,
    /// Why the files as they are now can't be played: what's being played is from before.
    pub stuck: Option<String>,
    changed: Option<SystemTime>,
    /// How often the game has been saved, as of the last one written to its file.
    saves: u32,
}

/// The original's assets, from the pack made of the player's own ROM.
pub fn open_pack(path: Option<&Path>) -> Result<GamePack> {
    if let Some(p) = path {
        return GamePack::open(p);
    }
    match kit_world::pack::default_pack_path() {
        Ok(p) if kit_world::pack::is_current(&p, None) => GamePack::open(&p),
        _ => bail!("there's no up-to-date asset pack: run scripts\\run\\import.bat, which makes one from your ROM"),
    }
}

/// The project's files, with what `start` has otherwise.
fn read(start: &Start) -> Result<Project> {
    /// The spawn `--at` makes.
    const HERE: &str = "here";
    let mut p = Project::read(&start.folder)?;
    let new = &mut p.info.start;
    if let Some(place) = &start.place {
        if new.place != *place {
            // The spawn was the other place's: this one's first.
            new.spawn = p.places.get(place).map_or(kit_project::DEFAULT_SPAWN, |p| p.first_spawn()).into();
        }
        new.place = place.clone();
    }
    if let Some(s) = &start.spawn {
        // Where a new game starts has none called that: the place that does.
        if start.place.is_none() && !p.places.get(&new.place).is_some_and(|q| q.has_spawn(s))
            && let Some((of, _)) = p.places.iter().find(|(_, q)| q.has_spawn(s))
        {
            new.place = of.clone();
        }
        new.spawn = s.clone();
    }
    let model = p.model_folder(&p.info.start.place);
    let new = &mut p.info.start;
    if let (Some((at, facing)), Some(model), Some(place)) = (start.at, model, p.places.get_mut(&new.place)) {
        let built = match &place.original {
            None => place_model::room_at(&model, at),
            Some(o) => place_model::original_room_at(&open_pack(start.pack.as_deref())?, o, at),
        };
        let room = built.unwrap_or_else(|| place.room_at(at.to_array()));
        place.spawns.insert(HERE.into(), Spawn { at: at.to_array(), facing, walks_in: false, room });
        new.spawn = HERE.into();
    }
    if let Some(l) = start.link {
        new.link = l;
    }
    if let Some(t) = start.time {
        new.time = t;
    }
    new.all_items |= start.all_items;
    Ok(p)
}

/// The project's files and everything wrong with them.
pub fn load(start: &Start) -> Result<(Project, World)> {
    let project = read(start)?;
    let world = World::load(open_pack(start.pack.as_deref())?, kit_play::overlays(), &project)?;
    Ok((project, world))
}

impl Session {
    pub fn new(start: Start) -> Result<Session> {
        let changed = places::changed(&start.folder);
        let (project, world) = load(&start)?;
        let play = new_game(&project, &world).with_context(|| world.problems.iter().map(|p| format!("{p}\n")).collect::<String>())?;
        let mut s = Session { start, project, world, play, stuck: None, changed, saves: 0 };
        if s.start.carry_on {
            s.carry_on()?;
        }
        Ok(s)
    }

    /// The saved game, from where it was saved.
    pub fn carry_on(&mut self) -> Result<()> {
        let saved = Saved::read(&save::path(&self.start.folder, self.start.saves.as_deref())?)?;
        let link = saved.link(&self.world, self.world.new_game(&self.project.info.start)?)?;
        self.play = enter(&self.world, link, Facts::saved(saved.facts))?;
        self.saves = 0;
        Ok(())
    }

    /// Writes the game to its file if it has just been saved (the pause menu's save).
    pub fn keep_save(&mut self) -> Result<()> {
        if self.play.sram.writes == self.saves {
            return Ok(());
        }
        self.saves = self.play.sram.writes;
        let saved = Saved::of(&self.world, &self.play).context("this can't be saved: Link isn't in one of the project's places")?;
        saved.write(&save::path(&self.start.folder, self.start.saves.as_deref())?)
    }

    /// What each update leaves to do: a game saved is written to its file; one given up starts
    /// again where it was saved, or anew.
    pub fn after_update(&mut self) -> Result<()> {
        self.keep_save()?;
        if !self.play.given_up {
            return Ok(());
        }
        if save::path(&self.start.folder, self.start.saves.as_deref())?.is_file() { self.carry_on() } else { self.restart() }
    }

    /// The place Link is in.
    pub fn place(&self) -> &str {
        self.world.place(self.play.scene_id).unwrap_or_default()
    }

    pub fn problems(&self) -> &[Problem] {
        &self.world.problems
    }

    /// A new game again.
    pub fn restart(&mut self) -> Result<()> {
        self.play = new_game(&self.project, &self.world)?;
        self.saves = 0;
        Ok(())
    }

    /// Link at the other age, where he stands.
    pub fn change_age(&mut self) -> Result<()> {
        let p = self.play.player();
        let (pos, yaw, adult) = (p.actor.world_pos, p.actor.shape_rot.y, p.adult);
        let spawn = self.play.save.entrance_index;
        let mut new = self.project.info.start.clone();
        new.link = if adult { Age::Child } else { Age::Adult };
        let mut save = self.world.new_game(&new)?;
        save.entrance_index = spawn;
        (save.day_time, save.skybox_time) = (self.play.save.day_time, self.play.save.skybox_time);
        self.play = enter(&self.world, save, self.play.facts.clone())?;
        self.saves = 0;
        self.play.place_player(pos, yaw);
        Ok(())
    }

    /// The project's files as they are now, if they've changed: Link stays where he stands. True if
    /// what's drawn is out of date.
    pub fn keep_up(&mut self) -> bool {
        // Not while he's in the pause menu, which holds on to the play state.
        if self.play.pause_ctx.state != kit_world::kaleido::PAUSE_STATE_OFF {
            return false;
        }
        let changed = places::changed(&self.start.folder);
        if changed == self.changed {
            return false;
        }
        self.changed = changed;
        match self.reload() {
            Ok(()) => {
                self.stuck = None;
                true
            }
            Err(e) => {
                // Half written, or a mistake: played on as it was until the files change again.
                self.stuck = Some(format!("{e:#}"));
                false
            }
        }
    }

    fn reload(&mut self) -> Result<()> {
        let (project, world) = load(&self.start)?;
        let place = self.place().to_string();
        let of = project.places.get(&place).with_context(|| format!("the place \"{place}\" is gone"))?;
        // Any that's in the room he's in.
        let spawn = of.spawns.iter().find(|(_, s)| s.room == self.room()).map_or(of.first_spawn(), |(n, _)| n);
        let Some(entrance) = world.entrance(&place, spawn) else {
            let of_it = format!("places/{place}/");
            bail!("{}", world.problems.iter().find(|p| p.file.starts_with(&of_it)).map_or_else(|| format!("can't enter \"{place}\""), |p| p.to_string()));
        };
        let p = self.play.player();
        let (pos, yaw) = (p.actor.world_pos, p.actor.shape_rot.y);
        let floor = floor_under(&self.play, pos);
        self.play.assets = Some(world.assets.clone());
        // The scripts begin again, and say again what's still wrong.
        self.play.troubles.clear();
        self.play.reload_scene(entrance);
        if floor_under(&self.play, pos) == floor {
            self.play.place_player(pos, yaw);
        } else if let Some(y) = nearest_floor(&self.play, pos) {
            // The ground has moved: he goes with it, rather than under it.
            self.play.place_player(Vec3 { y, ..pos }, yaw);
        }
        // Else there's no ground there any more: he's back at the entrance.
        (self.project, self.world) = (project, world);
        Ok(())
    }

    fn room(&self) -> u8 {
        self.play.room_ctx.cur.num as u8
    }

    /// Where Link stands, as a spawn in `place.json`.
    pub fn here(&self) -> String {
        let a = &self.play.player().actor;
        let [x, y, z] = a.world_pos.round().to_array();
        let room = Some(self.room()).filter(|r| *r != 0).map_or(String::new(), |r| format!(", \"room\": {r}"));
        format!("\"name\": {{ \"at\": [{x}, {y}, {z}], \"facing\": {}{room} }}", Facing::from_game_angle(a.shape_rot.y).0.round() % 360.0)
    }
}

/// The height of the floor under `pos`.
fn floor_under(play: &PlayState, pos: Vec3) -> Option<f32> {
    let (y, floor) = play.col.entity_raycast_down(pos + Vec3::Y);
    floor.map(|_| y)
}

/// The floor at `pos`, above or below, nearest its height.
fn nearest_floor(play: &PlayState, pos: Vec3) -> Option<f32> {
    let above = std::iter::successors(floor_under(play, Vec3 { y: 32000.0, ..pos }), |&y| floor_under(play, Vec3 { y: y - 2.0, ..pos }));
    above.min_by(|a, b| (a - pos.y).abs().total_cmp(&(b - pos.y).abs()))
}

fn new_game(project: &Project, world: &World) -> Result<PlayState> {
    enter(world, world.new_game(&project.info.start)?, world.new_facts(&project.info.start))
}

pub(crate) fn enter(world: &World, save: kit_world::save::SaveContext, facts: Facts) -> Result<PlayState> {
    let g = world.assets.clone();
    let (data, rules) = (Arc::new(g.pack.game_data()?), Arc::new(g.pack.player_rules()?));
    let audio = GameAudio::boot(g.audio.clone(), g.audio_tables.clone());
    PlayState::play_init_knowing(g, data, rules, save, audio, kit_world::env::WEATHER_MODE_CLEAR, facts)
}
