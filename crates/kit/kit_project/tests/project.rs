//! Projects written, read back, and checked.

use std::path::PathBuf;

use kit_project::{Age, Facing, Project, Spawn, TimeOfDay};

struct Dir(PathBuf);

impl Dir {
    fn new(tag: &str) -> Dir {
        let d = std::env::temp_dir().join(format!("kit_project_{tag}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("level/textures")).unwrap();
        std::fs::write(d.join("level/level.json"), "{}").unwrap();
        std::fs::write(d.join("level/textures/grass.png"), "png").unwrap();
        Dir(d)
    }
    fn project(&self) -> Project {
        Project::create(&self.0.join("world"), "My world", "yard", &self.0.join("level")).unwrap()
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn a_new_project_reads_back_and_has_nothing_wrong() {
    let d = Dir::new("new");
    let mut p = d.project();
    assert_eq!(p.check(), vec![]);
    assert!(p.model_folder("yard").unwrap().join("textures/grass.png").is_file());
    p.info.start.link = Age::Adult;
    p.info.start.time = TimeOfDay::new(18, 30).unwrap();
    let yard = p.places.get_mut("yard").unwrap();
    yard.like = Some("spot04".into());
    yard.spawns.insert("start".into(), Spawn { at: [10.0, 0.0, -20.5], facing: Facing(90.0), walks_in: false, room: 0 });
    p.write().unwrap();
    assert_eq!(Project::read(&p.folder).unwrap(), p);
    // Not over something that's there.
    assert!(Project::create(&p.folder, "Another", "yard", &d.0.join("level")).unwrap_err().to_string().contains("isn't empty"));
}

#[test]
fn what_is_left_out_has_a_default() {
    let d = Dir::new("short");
    let p = d.project();
    std::fs::write(p.folder.join("project.json"), r#"{ "format": 1, "name": "Short", "start": { "place": "yard" } }"#).unwrap();
    std::fs::write(p.folder.join("places/yard/place.json"), "{}").unwrap();
    let p = Project::read(&p.folder).unwrap();
    assert_eq!((p.info.start.spawn.as_str(), p.info.start.link, p.info.start.time.to_string()), ("start", Age::Child, "10:00".into()));
    assert_eq!(p.check(), vec![]);
}

/// Adding a place to a project doesn't lay the others' files out anew.
#[test]
fn a_file_that_says_the_same_is_left_alone() {
    let d = Dir::new("layout");
    let file = d.project().folder.join("places/yard/place.json");
    let mine = "{\n\n  \"like\": \"spot04\",    \"spawns\": { \"start\": { \"at\": [1, 2, 3] } }\n}";
    std::fs::write(&file, mine).unwrap();
    let mut p = Project::read(&d.0.join("world")).unwrap();
    p.write().unwrap();
    assert_eq!(std::fs::read_to_string(&file).unwrap(), mine);
    p.places.get_mut("yard").unwrap().like = Some("spot01".into());
    p.write().unwrap();
    assert!(std::fs::read_to_string(&file).unwrap().contains("spot01"));
}

#[test]
fn problems_say_where_and_what() {
    let d = Dir::new("wrong");
    let mut p = d.project();
    p.info.start.place = "yrad".into();
    p.places.get_mut("yard").unwrap().model = "modle".into();
    let said: Vec<String> = p.check().iter().map(ToString::to_string).collect();
    assert_eq!(said.len(), 2, "{said:?}");
    assert!(said[0].starts_with("project.json: ") && said[0].contains("did you mean \"yard\"?"), "{}", said[0]);
    assert!(said[1].starts_with("places/yard/place.json: ") && said[1].contains("places/yard/modle"), "{}", said[1]);
    p.places.get_mut("yard").unwrap().model = "../../elsewhere".into();
    assert!(p.check()[1].what.contains("inside the place's own"));
}

#[test]
fn a_file_that_cannot_be_read_says_the_file_and_the_line() {
    let d = Dir::new("typo");
    let p = d.project();
    let file = p.folder.join("places/yard/place.json");
    std::fs::write(&file, "{\n  \"mucis\": \"spot04\"\n}").unwrap();
    let e = format!("{:#}", Project::read(&p.folder).unwrap_err());
    assert!(e.contains("place.json") && e.contains("mucis") && e.contains("line 2"), "{e}");
    std::fs::write(&file, "{}").unwrap();
    std::fs::write(p.folder.join("project.json"), r#"{ "format": 99, "world": {} }"#).unwrap();
    let e = format!("{:#}", Project::read(&p.folder).unwrap_err());
    assert!(e.contains("newer version"), "{e}");
}
