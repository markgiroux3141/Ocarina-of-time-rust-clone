//! The original's people, who are where the story wants them and stand and speak as it has got: each
//! made into one thing for every way they stand, there while the story is at that point.

use std::collections::{BTreeMap, BTreeSet};

use kit_project::conversation::{Choice, Conversation, Gesture, Line};
use kit_project::{Facing, FactInfo, Thing};
use kit_world::face_reaction::*;
use kit_world::item_names::MASKS;
use kit_world::scene::ActorEntry;
use serde_json::{Value as Json, json};

use crate::{Here, at, original};

/// The points of the story the Kokiri know (`KokiriForestQuestState`), the first three a child's.
const POINTS: usize = 5;
const START: usize = 0;
const EMERALD: usize = 1;
const LETTER: usize = 2;
const WITHERED: usize = 3;
const SAVED: usize = 4;

/// When a person of these `layers` is there who's there at `points` of the story. `None`: always.
fn story(points: &BTreeSet<usize>, layers: &BTreeSet<usize>) -> Option<String> {
    let mut any = Vec::new();
    let mut whole = 0;
    for (age, first, of) in [("child", 0, &[START, EMERALD, LETTER][..]), ("adult", 2, &[WITHERED, SAVED])] {
        let time = match [first, first + 1].map(|l| layers.contains(&l)) {
            [true, true] => "",
            [true, false] => " and day",
            [false, true] => " and night",
            _ => continue,
        };
        let at: Vec<usize> = of.iter().copied().filter(|p| points.contains(p)).collect();
        let story = match at[..] {
            [] => continue,
            _ if at.len() == of.len() => "",
            [START] => " and not has kokiris_emerald",
            [EMERALD] => " and has kokiris_emerald and not has zeldas_letter",
            [LETTER] => " and has kokiris_emerald and has zeldas_letter",
            [EMERALD, LETTER] => " and has kokiris_emerald",
            [START, EMERALD] => " and not (has kokiris_emerald and has zeldas_letter)",
            [WITHERED] => " and not has forest_medallion",
            [SAVED] => " and has forest_medallion",
            _ => " and not (has kokiris_emerald and not has zeldas_letter)",
        };
        whole += (time.is_empty() && story.is_empty()) as usize;
        any.push(format!("{age}{time}{story}"));
    }
    (whole < 2).then(|| any.join(" or "))
}

/// What's said about Link's mask, by the way.
pub(crate) fn about_masks(set: usize) -> Vec<Line> {
    let ids = MASK_REACTION_SET_TEXT_IDS[set];
    MASKS.iter().zip(&ids[1..]).filter(|(_, id)| **id != 0).map(|(m, &id)| Line { when: format!("wears {m}").parse().ok(), says: original(id), aside: true, ..Default::default() }).collect()
}

/// A line of the original's, said while `when` holds.
pub(crate) fn said(when: &str, text: u16) -> Line {
    Line { when: (!when.is_empty()).then(|| when.parse().ok()).flatten(), says: original(text), ..Default::default() }
}

/// The same with what they do as they say it, by box.
fn moved(when: &str, text: u16, gestures: &[(u8, &str)]) -> Line {
    Line { gestures: gestures.iter().map(|&(at, does)| Gesture { at, does: does.into() }).collect(), ..said(when, text) }
}

/// A person whose place says what they do: their name and prefab, when they're there, their settings,
/// and their conversation.
pub(crate) struct Person {
    pub id: &'static str,
    pub prefab: &'static str,
    /// On top of their layers' times.
    pub when: Option<&'static str>,
    pub settings: Vec<(&'static str, Json)>,
    pub talks: (&'static str, Conversation),
    pub loose: Option<&'static str>,
    /// How far in front of where the original places them they stand.
    pub ahead: f32,
}

impl Person {
    const NOBODY: Person = Person { id: "", prefab: "", when: None, settings: vec![], talks: ("", Conversation { lines: vec![] }), loose: None, ahead: 0.0 };
}

/// Mido has turned Link away from the Great Deku Tree (`EVENTCHKINF_MIDO_DENIED_DEKU_TREE_ACCESS`), and
/// has gone home after the goodbye (`EVENTCHKINF_1C`).
const REFUSED: &str = "mido_refused";
const WENT_HOME: &str = "mido_went_home";

/// `En_Md` in the scene `file`: `EnMd_Init`, `EnMd_ShouldSpawn`, `EnMd_GetTextId` and `EnMd_UpdateTalkState`.
/// `path` is his.
pub(crate) fn mido(file: &str, path: Option<&String>, facts: &mut BTreeMap<String, FactInfo>) -> Option<Vec<Person>> {
    let walks = path.map(|p| ("walks", p.as_str().into()));
    let guards = |seen: i32| [("guards", true.into()), ("seen_within", seen.into())].into_iter().chain(walks.clone()).collect::<Vec<_>>();
    let new = |when, settings, talks| Person { id: "mido", prefab: "people/mido", when, settings, talks, ..Person::NOBODY };
    let mut fact = |f: &str| {
        facts.insert(f.into(), FactInfo::default());
    };
    Some(match file {
        "spot04" => {
            [REFUSED, WENT_HOME].into_iter().for_each(&mut fact);
            let mut lines = about_masks(MASK_REACTION_SET_MIDO);
            lines.extend([
                Line { does: Some("leave".into()), sets: [(WENT_HOME.into(), 1)].into(), ..moved("has kokiris_emerald", 0x1045, &[(1, "halt")]) },
                moved("me.stepped_aside", 0x1034, &[(1, "halt")]),
                Line { does: Some("step_aside".into()), ..moved("wears deku_shield and wears kokiri_sword", 0x1033, &[(1, "halt"), (2, "wonder"), (6, "scold"), (8, "halt_again")]) },
                Line { once: true, sets: [(REFUSED.into(), 1)].into(), ..moved("", 0x102F, &[(1, "halt"), (3, "wonder"), (6, "get_annoyed"), (12, "halt_again")]) },
                moved("", 0x1030, &[(1, "halt")]),
            ]);
            let talks = ("mido", Conversation { lines });
            vec![new(Some("not has kokiris_emerald"), guards(400), talks.clone()), new(Some("has kokiris_emerald and not has zeldas_letter"), guards(100), talks)]
        }
        "kokiri_home4" => {
            fact(WENT_HOME);
            let lines = vec![said("has zeldas_letter", 0x1028), moved("", 0x1046, &[(1, "start")])];
            vec![new(Some("child and (has zeldas_letter or mido_went_home)"), vec![], ("mido_at_home", Conversation { lines }))]
        }
        "spot10" => {
            let saved = "has forest_medallion";
            let lines = vec![
                Line { does: Some("step_aside".into()), ..said("me.heard and not me.stepped_aside", 0x1067) },
                Line { once: true, ..said(saved, 0x1070) },
                said(saved, 0x1071),
                said("me.stepped_aside", 0x1068),
                Line { once: true, ..said("", 0x1060) },
                said("", 0x1061),
            ];
            let mut settings = guards(400);
            settings.push(("hears", "sarias_song".into()));
            vec![new(None, settings, ("mido_in_the_woods", Conversation { lines }))]
        }
        _ => return None,
    })
}

/// `En_Sa` in the scene `file`: `EnSa_GetType`, `EnSa_GetTextId`, `EnSa_UpdateTalkState` and `EnSa_Idle`.
pub(crate) fn saria(file: &str, facts: &mut BTreeMap<String, FactInfo>) -> Option<Person> {
    let mut lines = about_masks(MASK_REACTION_SET_SARIA);
    lines.push(said("has sarias_song", 0x10AD));
    let new = |when, settings: &[(&'static str, Json)], name, lines, loose| Person {
        id: "saria",
        prefab: "people/saria",
        when: Some(when),
        settings: [("seen_within", 400.into())].into_iter().chain(settings.iter().cloned()).collect(),
        talks: (name, Conversation { lines }),
        loose,
        ..Person::NOBODY
    };
    Some(match file {
        "spot04" => {
            facts.insert(REFUSED.into(), FactInfo::default());
            let out = (1, "hands_from_behind");
            lines.extend([
                Line { once: true, ..moved(REFUSED, 0x1031, &[(1, "startled"), (3, "hands_on_hips"), (3, "frown"), (5, "hands_off_hips"), (5, "close_mouth")]) },
                moved(REFUSED, 0x1032, &[out]),
                Line { once: true, ..moved("", 0x1002, &[(1, "hand_out"), (1, "smile"), (3, "hands_to_face"), (3, "smile"), (6, "close_mouth")]) },
                moved("", 0x1003, &[out]),
            ]);
            new("not has kokiris_emerald", &[("hands_behind_back", "saria.talked".into())], "saria", lines, Some("doesn't run up to greet Link: cutscenes aren't in the kit yet"))
        }
        "kokiri_home5" => {
            lines.extend([Line { once: true, ..said("", 0x1047) }, said("", 0x1048)]);
            new("child and has fairy_ocarina and not has zeldas_letter", &[("turns", "now_and_then".into())], "saria_at_home", lines, None)
        }
        "spot05" => {
            lines.push(said("", 0x1048));
            new("has zeldas_letter", &[("plays", true.into())], "saria_in_the_meadow", lines, Some("doesn't teach Link her song: cutscenes aren't in the kit yet"))
        }
        _ => return None,
    })
}

/// The shops' keepers by `OSSAN_TYPE_*` (`sShopkeeperStores`, `sShopkeeperTalkOwner`,
/// `sShopkeeperPositionOffsets`), but the Happy Mask Shop's, who lends: none of his masks is sold.
pub(crate) fn shopkeeper(ty: i16) -> Option<Person> {
    let new = |id: &'static str, prefab, ahead, sells: Json, lines: Vec<Line>| Person {
        id: "shopkeeper",
        prefab,
        settings: vec![("sells", sells)],
        talks: (id, Conversation { lines }),
        ahead,
        ..Person::NOBODY
    };
    let potions = json!(["bottle_with_fish", "bottle_with_bugs", "bottle_with_blue_fire", "bottle_with_fairy", "bottle_with_poe", "deku_nuts_5", "bottle_of_green_potion", "bottle_of_red_potion"]);
    let chus = |n: u8| json!({ "item": format!("bombchus_{n}"), "left": 1 });
    let costs = |item: &str, price: i16| json!({ "item": item, "price": price });
    Some(match ty {
        0 => new(
            "kokiri_shopkeeper",
            "people/kokiri_shopkeeper",
            33.0,
            json!(["recovery_heart", "arrows_10", "deku_nuts_5", "deku_stick", "arrows_30", "deku_seeds_30", "deku_shield", "deku_nuts_10"]),
            vec![said("", 0x10BA)],
        ),
        1 => Person {
            when: Some("adult"),
            loose: Some("says the same whichever door Link came in by"),
            ..new("kakariko_potion_shopkeeper", "people/potion_shopkeeper", 31.0, potions, vec![said("", 0x5046)])
        },
        2 => Person {
            when: Some("has gorons_ruby"),
            ..new("bombchu_shopkeeper", "people/bombchu_shopkeeper", 31.0, json!([chus(20), chus(20), chus(10), chus(10), chus(20), chus(20), chus(10), chus(10)]), vec![said("", 0x7076)])
        },
        3 => new("market_potion_shopkeeper", "people/potion_shopkeeper", 31.0, potions, vec![said("", 0x504E)]),
        4 => Person {
            loose: Some("doesn't take anything off the Hylian Shield's price for Zelda's letter"),
            ..new(
                "bazaar_shopkeeper",
                "people/bazaar_shopkeeper",
                0.0,
                json!(["arrows_30", "arrows_50", costs("bombs_5", 35), "recovery_heart", "deku_stick", "arrows_10", "hylian_shield", "deku_nuts_5"]),
                vec![said("adult", 0x9D), said("", 0x9C)],
            )
        },
        7 => new(
            "zora_shopkeeper",
            "people/zora_shopkeeper",
            36.0,
            json!([costs("bottle_of_red_potion", 50), "arrows_50", "arrows_10", "arrows_30", "bottle_with_fish", "deku_nuts_5", "zora_tunic", "recovery_heart"]),
            vec![said("child", 0x403A), said("", 0x403B)],
        ),
        8 => Person {
            loose: Some("sells his bombs to whoever has a bag for them: they're never only on display"),
            ..new(
                "goron_shopkeeper",
                "people/goron_shopkeeper",
                15.0,
                json!(["recovery_heart", "recovery_heart", "bombs_10", "bombs_30", costs("bottle_of_red_potion", 40), "goron_tunic", "bombs_5", "bombs_20"]),
                vec![said("child and has gorons_ruby", 0x3028), said("child and has gorons_bracelet", 0x302D), said("child", 0x300F), said("has fire_medallion", 0x305B), said("", 0x3057)],
            )
        },
        _ => return None,
    })
}

/// `sOsAnimeLookup[type][forestQuestState]`, by `sAnimationInfo`'s numbers.
const OS_ANIME_LOOKUP: [[u8; POINTS]; 13] = [
    [8, 9, 9, 14, 11],
    [2, 12, 2, 13, 13],
    [11, 11, 11, 15, 9],
    [0, 16, 16, 17, 18],
    [19, 19, 20, 10, 9],
    [3, 3, 3, 3, 3],
    [4, 22, 22, 4, 23],
    [24, 16, 16, 25, 16],
    [26, 15, 15, 26, 15],
    [3, 3, 3, 27, 27],
    [2, 2, 2, 2, 22],
    [14, 14, 14, 14, 14],
    [5, 5, 5, 5, 5],
];

/// `D_80A9A62C`.
const EYE_HEIGHTS: [[i8; POINTS]; 13] = [
    [0, 0, 0, -30, -20],
    [0, 0, 0, -20, -10],
    [0, 0, 0, -30, -20],
    [-10, 10, 10, -10, -30],
    [0, 0, 0, -10, -20],
    [0, 0, 0, -20, -20],
    [0, 0, 0, -10, -20],
    [10, 10, 10, -60, -20],
    [-10, -10, -20, -30, -30],
    [-10, -10, -10, -40, -40],
    [0, 0, 0, -10, -20],
    [-10, -10, -20, -30, -30],
    [0, 0, 0, -20, -20],
];

/// `func_80A98ECC`'s, for the poses that aren't busy: 0 `func_80A97EB0`, 1 `func_80A97E18`, 2
/// `func_80A97F20`.
const TURNS: [[usize; POINTS]; 13] = [
    [0, 2, 2, 0, 0],
    [1, 2, 2, 2, 1],
    [0, 0, 0, 0, 1],
    [1, 0, 0, 0, 0],
    [0, 0, 0, 0, 1],
    [0, 0, 0, 0, 0],
    [2, 2, 2, 2, 2],
    [0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0],
    [1, 1, 1, 1, 1],
    [0, 0, 0, 0, 0],
    [1, 1, 1, 1, 1],
];

/// The Kokiri by `ENKO_TYPE`: what they and their conversation are called.
const KOKIRI: [&str; 13] = [
    "rock_boy",
    "fairy_admirer",
    "jumping_boy",
    "guard_boy",
    "grass_boy",
    "awning_girl",
    "training_girl",
    "brother_of_icons",
    "brother_of_maps",
    "twin_at_home",
    "twin_shopping",
    "brother_of_views",
    "fado",
];

/// `EnKo_CanSpawn`: the points of the story `ty` is in the place at, and `func_80A99048`'s of child 7.
fn points_of(ty: usize, rot_z: i16, file: &str) -> BTreeSet<usize> {
    let (always, but_withered, withered) = match file {
        "spot04" => (&[][..], &[0, 1, 2, 3, 4, 5, 6, 12][..], &[][..]),
        "kokiri_home" => (&[7, 8, 11][..], &[][..], &[][..]),
        "kokiri_home3" => (&[9][..], &[][..], &[1][..]),
        "kokiri_home4" => (&[][..], &[][..], &[0, 4][..]),
        "kokiri_home5" => (&[][..], &[][..], &[6][..]),
        "kokiri_shop" => (&[10][..], &[][..], &[5][..]),
        _ => (&[][..], &[][..], &[][..]),
    };
    let there = |p: usize| match p {
        WITHERED => always.contains(&ty) || withered.contains(&ty),
        _ => always.contains(&ty) || but_withered.contains(&ty),
    };
    let turn = |p: usize| ty != 7 || rot_z == (p == WITHERED) as i16;
    (0..POINTS).filter(|&p| there(p) && turn(p)).collect()
}

/// `En_Ko`: a Kokiri, one thing for each way it stands, with when it's there.
pub(crate) fn kokiri(a: &ActorEntry, here: &Here, layers: &BTreeSet<usize>, conversations: &mut BTreeMap<String, Conversation>) -> Vec<Thing> {
    let ty = (a.params & 0xFF) as usize;
    let Some(&id) = KOKIRI.get(ty) else { return vec![] };
    let prefab = match ty {
        12 => "people/fado",
        1 | 5 | 6 | 9 | 10 => "people/kokiri_girl",
        _ => "people/kokiri_boy",
    };
    let mut layers = layers.clone();
    let mut points = points_of(ty, a.rot[2], here.file);
    // The forest's two of an adult's go by the story themselves.
    if here.file == "spot04" {
        points.retain(|&p| p < WITHERED || layers.contains(&if p == SAVED { 3 } else { 2 }));
        if points.last() >= Some(&WITHERED) {
            layers.extend([2, 3]);
        }
    }
    let mut ways: Vec<(Thing, BTreeSet<usize>)> = Vec::new();
    for p in points {
        if !layers.iter().any(|&l| (l < 2) == (p < WITHERED)) {
            continue;
        }
        let mut t = Thing { id: id.into(), prefab: prefab.into(), at: at(a), facing: Facing::from_game_angle(a.rot[1]), when: None, rooms: vec![], settings: BTreeMap::new() };
        let mut set = |name: &str, v: Json| drop(t.settings.insert(name.into(), v));
        set("talks", id.into());
        let anim = OS_ANIME_LOOKUP[ty][p];
        let pose = kit_play::en_ko::POSES.iter().find(|x| x.1 == anim).map_or("", |x| x.0);
        if pose != kit_play::en_ko::POSES[0].0 {
            set("pose", pose.into());
        }
        if TURNS[ty][p] != 0 {
            set("turns", kit_play::en_ko::TURNS[TURNS[ty][p]].into());
        }
        if EYE_HEIGHTS[ty][p] != 0 {
            set("looks_from", EYE_HEIGHTS[ty][p].into());
        }
        // `D_80A9A730`.
        if matches!((ty, p), (5 | 8 | 9 | 11, _) | (0 | 2 | 3 | 4 | 7, WITHERED)) {
            set("falls", false.into());
        }
        if ty == 5 {
            set("up_high", true.into());
        }
        // `func_80A98DB4`: only outside.
        if here.file == "spot04" {
            set("seen_within", json!(if ty == 5 { 240 } else { 180 }));
        }
        // `func_80A995CC`: child 3 is in the way until Link has the emerald.
        if ty == 3 && p == START {
            set("guards", true.into());
        }
        if ty == 3
            && p != START
            && let Some(end) = here.paths.get(&((a.params as u16 >> 8) as usize)).and_then(|p| here.points.get(p)).and_then(|p| p.last())
        {
            t.at = *end;
        }
        match ways.iter_mut().find(|w| w.0 == t) {
            Some(w) => drop(w.1.insert(p)),
            None => ways.push((t, [p].into())),
        }
    }
    if !ways.is_empty() {
        conversations.insert(id.into(), kokiri_talk(ty));
    }
    ways.into_iter().map(|(t, points)| Thing { when: story(&points, &layers).and_then(|w| w.parse().ok()), ..t }).collect()
}

/// `EnKo_GetTextId`, `EnKo_GetTextIdChild`, `EnKo_GetTextIdAdult` and `EnKo_UpdateTalkState`.
fn kokiri_talk(ty: usize) -> Conversation {
    const LETTER: &str = "child and has zeldas_letter";
    const EMERALD: &str = "child and has kokiris_emerald";
    /// Said once: the next has its turn then.
    const FIRST: &str = "first";
    const CHILD_FIRST: &str = "child first";
    const SAVED: &str = "has forest_medallion";
    let of: &[(&str, u16)] = match ty {
        0 => &[(LETTER, 0x1025), (EMERALD, 0x1042), ("child", 0x1004), (SAVED, 0x1072), (FIRST, 0x1055), ("", 0x1056)],
        1 => &[(LETTER, 0x1023), (EMERALD, 0x1043), (CHILD_FIRST, 0x1005), ("child", 0x1006), (SAVED, 0x1073), ("", 0x105A)],
        2 => &[(LETTER, 0x1022), ("child", 0x1007), (SAVED, 0x1074), (FIRST, 0x105D), ("", 0x105E)],
        3 => &[(LETTER, 0x1021), (EMERALD, 0x1044), (CHILD_FIRST, 0x1008), ("child", 0x1009), (SAVED, 0x1075), ("", 0x105B)],
        4 => &[(LETTER, 0x1097), (EMERALD, 0x1042), (CHILD_FIRST, 0x100A), ("child", 0x100B), (SAVED, 0x1076), ("", 0x105F)],
        5 => &[(LETTER, 0x10B0), (EMERALD, 0x1043), (CHILD_FIRST, 0x100C), ("child", 0x100D), ("", 0x1057)],
        6 => &[(LETTER, 0x10B5), (EMERALD, 0x1043), (CHILD_FIRST, 0x100E), ("child", 0x1019), (SAVED, 0x1077), (FIRST, 0x1058), ("", 0x1059)],
        7 => &[("child", 0x1035), (SAVED, 0x1079), ("", 0x104E)],
        8 => &[("child", 0x1038), (SAVED, 0x107A), (FIRST, 0x104F), ("", 0x1050)],
        9 => &[(EMERALD, 0x104B), ("child", 0x103C), (SAVED, 0x107B), ("", 0x1051)],
        10 => &[(EMERALD, 0x104C), ("child", 0x103D), (SAVED, 0x107C), ("", 0x1052)],
        11 => &[("child", 0x103E), (SAVED, 0x107C), (FIRST, 0x1053), ("", 0x1054)],
        _ => &[(LETTER, 0x10DA), (EMERALD, 0x10D9), (CHILD_FIRST, 0x10D7), ("child", 0x10D8), ("", 0x10B9)],
    };
    let answers: &[(&str, u16)] = match ty {
        7 => &[("yellow", 0x1036), ("blue", 0x1037)],
        8 => &[("map", 0x1039), ("items", 0x103A), ("neither", 0x103B)],
        11 => &[("yes", 0x103F), ("no", 0x1040)],
        _ => &[],
    };
    let mut lines = about_masks(match ty {
        1 | 5 | 6 | 9 | 10 => MASK_REACTION_SET_KOKIRI_2,
        12 => MASK_REACTION_SET_FADO,
        _ => MASK_REACTION_SET_KOKIRI_1,
    });
    lines.extend(of.iter().map(|&(when, text)| Line {
        choices: if when == "child" { answers.iter().map(|(then, _)| Choice { then: Some(then.to_string()), ..Default::default() }).collect() } else { vec![] },
        once: when.ends_with(FIRST),
        ..said(when.strip_suffix(FIRST).unwrap_or(when).trim(), text)
    }));
    lines.extend(answers.iter().map(|&(id, text)| Line { id: Some(id.into()), ..said("", text) }));
    Conversation { lines }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_story_says_when() {
        let w = |p: &[usize], l: &[usize]| story(&p.iter().copied().collect(), &l.iter().copied().collect()).unwrap_or_default();
        assert_eq!(w(&[0, 1, 2, 3, 4], &[0, 1, 2, 3]), "");
        assert_eq!(w(&[1, 2], &[0, 1]), "child and has kokiris_emerald");
        assert_eq!(w(&[0, 4], &[0, 1, 2]), "child and not has kokiris_emerald or adult and day and has forest_medallion");
    }
}
