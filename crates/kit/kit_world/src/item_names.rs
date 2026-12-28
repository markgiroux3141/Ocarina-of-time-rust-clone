//! What a project calls the items: the ones Link can be given (a chest's), the ones that can be
//! dropped (a pot's), and the ones a condition can ask whether he has.

use crate::item::*;
use crate::save::SaveContext;

/// What Link is given, by name, with its `GetItemID` (`GI_*`).
const GIVEN: &[(&str, i16)] = &[
    ("bombs_5", 0x01),
    ("bombs_10", 0x66),
    ("bombs_20", 0x67),
    ("bombs_30", 0x68),
    ("deku_nuts_5", 0x02),
    ("deku_nuts_10", 0x64),
    ("bombchus_5", 0x6A),
    ("bombchus_10", 0x03),
    ("bombchus_20", 0x6B),
    ("deku_stick", 0x07),
    ("deku_sticks_5", 0x61),
    ("deku_sticks_10", 0x62),
    ("arrows_5", 0x49),
    ("arrows_10", 0x4A),
    ("arrows_30", 0x4B),
    ("deku_seeds_5", 0x3C),
    ("deku_seeds_30", 0x69),
    ("magic_bean", 0x16),
    ("bow", 0x04),
    ("slingshot", 0x05),
    ("boomerang", 0x06),
    ("hookshot", 0x08),
    ("longshot", 0x09),
    ("lens_of_truth", 0x0A),
    ("hammer", 0x0D),
    ("fairy_ocarina", 0x3B),
    ("ocarina_of_time", 0x0C),
    ("fire_arrows", 0x58),
    ("ice_arrows", 0x59),
    ("light_arrows", 0x5A),
    ("dins_fire", 0x5C),
    ("farores_wind", 0x5D),
    ("nayrus_love", 0x5E),
    ("bottle", 0x0F),
    ("bottle_of_red_potion", 0x10),
    ("bottle_of_green_potion", 0x11),
    ("bottle_of_blue_potion", 0x12),
    ("bottle_of_milk", 0x14),
    ("bottle_with_letter", 0x15),
    ("zeldas_letter", 0x0B),
    ("weird_egg", 0x47),
    ("cucco", 0x19),
    ("keaton_mask", 0x1A),
    ("skull_mask", 0x17),
    ("spooky_mask", 0x18),
    ("bunny_hood", 0x1B),
    ("goron_mask", 0x51),
    ("zora_mask", 0x52),
    ("gerudo_mask", 0x53),
    ("mask_of_truth", 0x1C),
    ("pocket_egg", 0x1D),
    ("pocket_cucco", 0x1E),
    ("cojiro", 0x0E),
    ("odd_mushroom", 0x1F),
    ("odd_potion", 0x20),
    ("poachers_saw", 0x21),
    ("broken_gorons_sword", 0x22),
    ("prescription", 0x23),
    ("eyeball_frog", 0x24),
    ("eye_drops", 0x25),
    ("claim_check", 0x26),
    ("kokiri_sword", 0x27),
    ("giants_knife", 0x28),
    ("biggorons_sword", 0x57),
    ("deku_shield", 0x29),
    ("hylian_shield", 0x2A),
    ("mirror_shield", 0x2B),
    ("goron_tunic", 0x2C),
    ("zora_tunic", 0x2D),
    ("iron_boots", 0x2E),
    ("hover_boots", 0x2F),
    ("quiver_40", 0x30),
    ("quiver_50", 0x31),
    ("bomb_bag_20", 0x32),
    ("bomb_bag_30", 0x33),
    ("bomb_bag_40", 0x34),
    ("bullet_bag_40", 0x60),
    ("bullet_bag_50", 0x7B),
    ("deku_sticks_up_to_20", 0x77),
    ("deku_sticks_up_to_30", 0x78),
    ("deku_nuts_up_to_30", 0x79),
    ("deku_nuts_up_to_40", 0x7A),
    ("gorons_bracelet", 0x54),
    ("silver_gauntlets", 0x35),
    ("golden_gauntlets", 0x36),
    ("silver_scale", 0x37),
    ("golden_scale", 0x38),
    ("adults_wallet", 0x45),
    ("giants_wallet", 0x46),
    ("stone_of_agony", 0x39),
    ("gerudos_card", 0x3A),
    ("skull_token", 0x5B),
    ("heart_container", 0x3D),
    ("heart_piece", 0x3E),
    ("small_key", 0x42),
    ("boss_key", 0x3F),
    ("dungeon_map", 0x41),
    ("compass", 0x40),
    ("small_magic_jar", 0x43),
    ("large_magic_jar", 0x44),
    ("recovery_heart", 0x48),
    ("green_rupee", 0x4C),
    ("blue_rupee", 0x4D),
    ("red_rupee", 0x4E),
    ("purple_rupee", 0x55),
    ("huge_rupee", 0x56),
    ("ice_trap", 0x7C),
];

/// What can be dropped, by name, with its `ITEM00_*`.
const DROPPED: &[(&str, i16)] = &[
    ("green_rupee", 0x00),
    ("blue_rupee", 0x01),
    ("red_rupee", 0x02),
    ("purple_rupee", 0x14),
    ("huge_rupee", 0x13),
    ("recovery_heart", 0x03),
    ("fairy", 0x12),
    ("bombs_5", 0x04),
    ("arrow", 0x05),
    ("arrows_5", 0x08),
    ("arrows_10", 0x09),
    ("arrows_30", 0x0A),
    ("deku_nuts_5", 0x0C),
    ("deku_stick", 0x0D),
    ("deku_seeds_5", 0x10),
    ("small_magic_jar", 0x0F),
    ("large_magic_jar", 0x0E),
    ("small_key", 0x11),
    ("heart_piece", 0x06),
    ("heart_container", 0x07),
];

/// The original's mixtures (`sDropTable`): what's dropped by chance, sixteen entries each. A few come
/// to nothing now and then.
const MIXES: &[(&str, i16)] = &[
    ("mix_rupees", 0),
    ("mix_magic", 1),
    ("mix_child", 2),
    ("mix_nuts", 3),
    ("mix_bombs", 4),
    ("mix_hearts", 5),
    ("mix_arrows", 6),
    ("mix_adult", 7),
    ("only_arrows", 8),
    ("only_magic", 9),
    ("mostly_bombs", 10),
    ("three_hearts", 11),
    ("many_rupees", 12),
    ("mix_deku", 13),
    ("mix_life", 14),
    ("seeds_or_heart", SEEDS_OR_HEART),
];
/// The one that isn't in the table: what the grass that grows back drops.
pub const SEEDS_OR_HEART: i16 = 15;

/// The masks Link can have on, from `PLAYER_MASK_KEATON` (1) on.
pub const MASKS: [&str; 8] = ["keaton_mask", "skull_mask", "spooky_mask", "bunny_hood", "goron_mask", "zora_mask", "gerudo_mask", "mask_of_truth"];

/// How to tell that Link has something.
enum Has {
    /// Any of these in the inventory.
    Item(&'static [u8]),
    /// Equipment of this type, owned (`EQUIP_INV_*`).
    Worn(usize, u16),
    /// An upgrade this far or further.
    Upgrade(usize, u32),
    /// A song, a medallion or a stone (`QUEST_*`).
    Quest(u32),
    /// A small key to spend.
    Key,
    /// What only a dungeon has: a bit of `dungeonItems`.
    Dungeon(u32),
}

const HAS: &[(&str, Has)] = &[
    ("bombs", Has::Item(&[ITEM_BOMB])),
    ("bombchus", Has::Item(&[ITEM_BOMBCHU])),
    ("deku_nuts", Has::Item(&[ITEM_DEKU_NUT])),
    ("deku_sticks", Has::Item(&[ITEM_DEKU_STICK])),
    ("magic_beans", Has::Item(&[ITEM_MAGIC_BEAN])),
    ("bow", Has::Item(&[ITEM_BOW])),
    ("slingshot", Has::Item(&[ITEM_SLINGSHOT])),
    ("boomerang", Has::Item(&[ITEM_BOOMERANG])),
    ("hookshot", Has::Item(&[ITEM_HOOKSHOT, ITEM_LONGSHOT])),
    ("longshot", Has::Item(&[ITEM_LONGSHOT])),
    ("lens_of_truth", Has::Item(&[ITEM_LENS_OF_TRUTH])),
    ("hammer", Has::Item(&[ITEM_HAMMER])),
    ("ocarina", Has::Item(&[ITEM_OCARINA_FAIRY, ITEM_OCARINA_OF_TIME])),
    ("fairy_ocarina", Has::Item(&[ITEM_OCARINA_FAIRY])),
    ("ocarina_of_time", Has::Item(&[ITEM_OCARINA_OF_TIME])),
    ("fire_arrows", Has::Item(&[ITEM_ARROW_FIRE])),
    ("ice_arrows", Has::Item(&[ITEM_ARROW_ICE])),
    ("light_arrows", Has::Item(&[ITEM_ARROW_LIGHT])),
    ("dins_fire", Has::Item(&[ITEM_DINS_FIRE])),
    ("farores_wind", Has::Item(&[ITEM_FARORES_WIND])),
    ("nayrus_love", Has::Item(&[ITEM_NAYRUS_LOVE])),
    (
        "bottle",
        Has::Item(&[
            ITEM_BOTTLE_EMPTY,
            ITEM_BOTTLE_POTION_RED,
            ITEM_BOTTLE_POTION_GREEN,
            ITEM_BOTTLE_POTION_BLUE,
            ITEM_BOTTLE_FAIRY,
            ITEM_BOTTLE_FISH,
            ITEM_BOTTLE_MILK_FULL,
            ITEM_BOTTLE_RUTOS_LETTER,
            ITEM_BOTTLE_BLUE_FIRE,
            ITEM_BOTTLE_BUG,
            ITEM_BOTTLE_BIG_POE,
            ITEM_BOTTLE_MILK_HALF,
            ITEM_BOTTLE_POE,
        ]),
    ),
    ("empty_bottle", Has::Item(&[ITEM_BOTTLE_EMPTY])),
    ("bottle_of_red_potion", Has::Item(&[ITEM_BOTTLE_POTION_RED])),
    ("bottle_of_green_potion", Has::Item(&[ITEM_BOTTLE_POTION_GREEN])),
    ("bottle_of_blue_potion", Has::Item(&[ITEM_BOTTLE_POTION_BLUE])),
    ("bottle_of_milk", Has::Item(&[ITEM_BOTTLE_MILK_FULL, ITEM_BOTTLE_MILK_HALF])),
    ("bottle_with_letter", Has::Item(&[ITEM_BOTTLE_RUTOS_LETTER])),
    ("bottle_with_fairy", Has::Item(&[ITEM_BOTTLE_FAIRY])),
    ("bottle_with_fish", Has::Item(&[ITEM_BOTTLE_FISH])),
    ("bottle_with_bugs", Has::Item(&[ITEM_BOTTLE_BUG])),
    ("bottle_with_blue_fire", Has::Item(&[ITEM_BOTTLE_BLUE_FIRE])),
    ("bottle_with_poe", Has::Item(&[ITEM_BOTTLE_POE, ITEM_BOTTLE_BIG_POE])),
    ("bottle_with_big_poe", Has::Item(&[ITEM_BOTTLE_BIG_POE])),
    ("weird_egg", Has::Item(&[ITEM_WEIRD_EGG])),
    ("cucco", Has::Item(&[ITEM_CHICKEN])),
    // Shown to a soldier, it makes room for the masks.
    ("zeldas_letter", Has::Item(&[ITEM_ZELDAS_LETTER, ITEM_MASK_KEATON, ITEM_MASK_SKULL, ITEM_MASK_SPOOKY, ITEM_MASK_BUNNY_HOOD, ITEM_MASK_GORON, ITEM_MASK_ZORA, ITEM_MASK_GERUDO, ITEM_MASK_TRUTH, ITEM_SOLD_OUT])),
    ("keaton_mask", Has::Item(&[ITEM_MASK_KEATON])),
    ("skull_mask", Has::Item(&[ITEM_MASK_SKULL])),
    ("spooky_mask", Has::Item(&[ITEM_MASK_SPOOKY])),
    ("bunny_hood", Has::Item(&[ITEM_MASK_BUNNY_HOOD])),
    ("goron_mask", Has::Item(&[ITEM_MASK_GORON])),
    ("zora_mask", Has::Item(&[ITEM_MASK_ZORA])),
    ("gerudo_mask", Has::Item(&[ITEM_MASK_GERUDO])),
    ("mask_of_truth", Has::Item(&[ITEM_MASK_TRUTH])),
    ("pocket_egg", Has::Item(&[ITEM_POCKET_EGG])),
    ("pocket_cucco", Has::Item(&[ITEM_POCKET_CUCCO])),
    ("cojiro", Has::Item(&[ITEM_COJIRO])),
    // The rest of the trade, in its order between Cojiro (0x2F) and the claim check (0x37).
    ("odd_mushroom", Has::Item(&[0x30])),
    ("odd_potion", Has::Item(&[0x31])),
    ("poachers_saw", Has::Item(&[ITEM_POACHERS_SAW])),
    ("broken_gorons_sword", Has::Item(&[0x33])),
    ("prescription", Has::Item(&[0x34])),
    ("eyeball_frog", Has::Item(&[0x35])),
    ("eye_drops", Has::Item(&[0x36])),
    ("claim_check", Has::Item(&[ITEM_CLAIM_CHECK])),
    ("kokiri_sword", Has::Worn(EQUIP_TYPE_SWORD, EQUIP_INV_SWORD_KOKIRI)),
    ("master_sword", Has::Worn(EQUIP_TYPE_SWORD, EQUIP_INV_SWORD_MASTER)),
    ("biggorons_sword", Has::Worn(EQUIP_TYPE_SWORD, EQUIP_INV_SWORD_BIGGORON)),
    ("deku_shield", Has::Worn(EQUIP_TYPE_SHIELD, EQUIP_INV_SHIELD_DEKU)),
    ("hylian_shield", Has::Worn(EQUIP_TYPE_SHIELD, EQUIP_INV_SHIELD_HYLIAN)),
    ("mirror_shield", Has::Worn(EQUIP_TYPE_SHIELD, EQUIP_INV_SHIELD_MIRROR)),
    ("goron_tunic", Has::Worn(EQUIP_TYPE_TUNIC, EQUIP_INV_TUNIC_GORON)),
    ("zora_tunic", Has::Worn(EQUIP_TYPE_TUNIC, EQUIP_INV_TUNIC_ZORA)),
    ("iron_boots", Has::Worn(EQUIP_TYPE_BOOTS, EQUIP_INV_BOOTS_IRON)),
    ("hover_boots", Has::Worn(EQUIP_TYPE_BOOTS, EQUIP_INV_BOOTS_HOVER)),
    ("gorons_bracelet", Has::Upgrade(UPG_STRENGTH, 1)),
    ("silver_gauntlets", Has::Upgrade(UPG_STRENGTH, 2)),
    ("golden_gauntlets", Has::Upgrade(UPG_STRENGTH, 3)),
    ("silver_scale", Has::Upgrade(UPG_SCALE, 1)),
    ("golden_scale", Has::Upgrade(UPG_SCALE, 2)),
    ("adults_wallet", Has::Upgrade(UPG_WALLET, 1)),
    ("giants_wallet", Has::Upgrade(UPG_WALLET, 2)),
    ("bomb_bag", Has::Upgrade(UPG_BOMB_BAG, 1)),
    ("forest_medallion", Has::Quest(0x00)),
    ("fire_medallion", Has::Quest(0x01)),
    ("water_medallion", Has::Quest(0x02)),
    ("spirit_medallion", Has::Quest(0x03)),
    ("shadow_medallion", Has::Quest(0x04)),
    ("light_medallion", Has::Quest(0x05)),
    ("minuet_of_forest", Has::Quest(0x06)),
    ("bolero_of_fire", Has::Quest(0x07)),
    ("serenade_of_water", Has::Quest(0x08)),
    ("requiem_of_spirit", Has::Quest(0x09)),
    ("nocturne_of_shadow", Has::Quest(0x0A)),
    ("prelude_of_light", Has::Quest(0x0B)),
    ("zeldas_lullaby", Has::Quest(0x0C)),
    ("eponas_song", Has::Quest(0x0D)),
    ("sarias_song", Has::Quest(0x0E)),
    ("suns_song", Has::Quest(0x0F)),
    ("song_of_time", Has::Quest(0x10)),
    ("song_of_storms", Has::Quest(0x11)),
    ("kokiris_emerald", Has::Quest(0x12)),
    ("gorons_ruby", Has::Quest(0x13)),
    ("zoras_sapphire", Has::Quest(0x14)),
    ("stone_of_agony", Has::Quest(0x15)),
    ("gerudos_card", Has::Quest(0x16)),
    ("small_key", Has::Key),
    ("boss_key", Has::Dungeon(0)),
    ("dungeon_map", Has::Dungeon(2)),
    ("compass", Has::Dungeon(1)),
];

/// The `GetItemID` of what's given by this name.
pub fn given(name: &str) -> Option<i16> {
    GIVEN.iter().find(|g| g.0 == name).map(|g| g.1)
}

/// The `ITEM00_*` of what's dropped by this name.
pub fn dropped(name: &str) -> Option<i16> {
    DROPPED.iter().find(|d| d.0 == name).map(|d| d.1)
}

/// The mixture called `name`.
pub fn mix(name: &str) -> Option<i16> {
    MIXES.iter().find(|m| m.0 == name).map(|m| m.1)
}

/// What the mixture `n` is called.
pub fn mix_name(n: i16) -> Option<&'static str> {
    MIXES.iter().find(|m| m.1 == n).map(|m| m.0)
}

/// What an `ITEM00_*` is called.
pub fn drop_name(n: i16) -> Option<&'static str> {
    DROPPED.iter().find(|d| d.1 == n).map(|d| d.0)
}

/// What a `GetItemID` is called.
pub fn given_name(n: i16) -> Option<&'static str> {
    GIVEN.iter().find(|g| g.1 == n).map(|g| g.0)
}

pub fn mixes() -> Vec<&'static str> {
    MIXES.iter().map(|m| m.0).collect()
}

pub fn has(save: &SaveContext, name: &str) -> bool {
    let i = &save.inventory;
    match HAS.iter().find(|h| h.0 == name).map(|h| &h.1) {
        Some(Has::Item(any)) => i.items.iter().any(|x| any.contains(x)),
        Some(&Has::Worn(of, which)) => save.check_owned_equip(of, which),
        Some(&Has::Upgrade(of, from)) => save.cur_upg_value(of) >= from,
        Some(&Has::Quest(q)) => save.check_quest_item(q),
        Some(&Has::Dungeon(bit)) => i.dungeon_items.get(save.map_index as usize).is_some_and(|&d| d as u32 & 1 << bit != 0),
        Some(Has::Key) => i.dungeon_keys.get(save.map_index as usize).is_some_and(|&k| k > 0),
        None => false,
    }
}

/// What Link can wear besides the masks: a sword on B, a shield, a tunic and boots.
pub fn worn() -> Vec<&'static str> {
    HAS.iter().filter(|h| matches!(h.1, Has::Worn(..))).map(|h| h.0).collect()
}

/// All he can wear: what a condition's `wears` can ask for.
pub fn wearable() -> Vec<&'static str> {
    MASKS.into_iter().chain(worn()).collect()
}

/// Whether he wears `name`, one of `worn`'s.
pub fn wears(save: &SaveContext, name: &str) -> bool {
    HAS.iter().any(|h| h.0 == name && matches!(h.1, Has::Worn(of, which) if save.cur_equip_value(of) == which + 1))
}

/// All the names, for `kit_project::Catalogue`: given, asked after, dropped.
pub fn names() -> [Vec<&'static str>; 3] {
    [GIVEN.iter().map(|x| x.0).collect(), HAS.iter().map(|x| x.0).collect(), DROPPED.iter().map(|x| x.0).collect()]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The names are ours; the numbers are the original's tables'.
    #[test]
    fn the_numbers_are_the_originals() {
        let table = |t: &[(i32, &'static str)], n: i16| t.iter().find(|x| x.0 == n as i32).map(|x| x.1);
        for (name, n) in [("hookshot", "GI_HOOKSHOT"), ("small_key", "GI_SMALL_KEY"), ("boss_key", "GI_BOSS_KEY"), ("dungeon_map", "GI_DUNGEON_MAP"), ("compass", "GI_COMPASS"), ("ice_trap", "GI_ICE_TRAP"), ("cojiro", "GI_COJIRO"), ("huge_rupee", "GI_RUPEE_GOLD")] {
            assert_eq!(table(crate::actor_schema::GI_NAMES, given(name).unwrap()), Some(n));
        }
        for (name, n) in [("small_key", "ITEM00_SMALL_KEY"), ("fairy", "ITEM00_FLEXIBLE"), ("heart_piece", "ITEM00_HEART_PIECE")] {
            assert_eq!(table(crate::actor_schema::ITEM00_NAMES, dropped(name).unwrap()), Some(n));
        }
        for t in [GIVEN, DROPPED] {
            for (i, (n, id)) in t.iter().enumerate() {
                assert!(kit_project::is_id(n) && !t[..i].iter().any(|x| x.0 == *n || x.1 == *id), "{n}");
            }
        }
    }

    #[test]
    fn link_has_what_he_was_given() {
        let all = SaveContext::debug(0, true, 0);
        let new = SaveContext::new(0, false, 0);
        for i in ["bow", "hookshot", "bottle", "song_of_time", "mirror_shield", "bomb_bag"] {
            assert!(has(&all, i) && !has(&new, i), "{i}");
        }
        for (gi, name) in [("longshot", "hookshot"), ("silver_gauntlets", "gorons_bracelet"), ("small_key", "small_key"), ("boss_key", "boss_key"), ("dungeon_map", "dungeon_map"), ("compass", "compass"), ("kokiri_sword", "kokiri_sword")] {
            let mut s = new.clone();
            assert!(!has(&s, name));
            let item = match given(gi).unwrap() {
                0x09 => ITEM_LONGSHOT,
                0x35 => ITEM_STRENGTH_SILVER_GAUNTLETS,
                0x42 => ITEM_SMALL_KEY,
                0x3F => ITEM_DUNGEON_BOSS_KEY,
                0x40 => ITEM_DUNGEON_COMPASS,
                0x41 => ITEM_DUNGEON_MAP,
                _ => ITEM_SWORD_KOKIRI,
            };
            item_give(&mut s, None, item);
            assert!(has(&s, name), "{name}");
        }
    }
}
