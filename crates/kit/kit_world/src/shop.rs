//! What a shop's shelves hold (`kit_project::Kind::Goods`): the original's goods (`sShopItemEntries`,
//! `z_en_girla.c`), each with its price, its words and when Link can buy it; and anything else he can be
//! given, at the project's price and in its words.

use kit_project::Condition;
use kit_project::goods::SHELF_SPOTS;

use crate::item::*;
use crate::item_names;
use crate::message::MessageTable;
use crate::message_text::{EncodeError, decode, encode};
use crate::play::PlayState;
use crate::save::SaveContext;
use crate::scene::SceneTable;

/// How Link comes by what he buys, and when he can't.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum How {
    Arrows,
    Bombs,
    Bombchus,
    Nuts,
    Sticks,
    Seeds,
    Heart,
    /// It goes in an empty bottle.
    Bottled,
    /// A shield or a tunic, not while he has one; whether only an adult can.
    Worn(usize, u16, bool),
    /// Anything else, held up as out of a chest.
    Given,
}

/// Something the original's shops sell: a `ShopItemEntry`.
struct Ware {
    item: &'static str,
    object: &'static str,
    /// `giDrawId`.
    model: i16,
    price: i16,
    count: i16,
    /// What's said of it, and as Link is about to buy it.
    texts: (u16, u16),
    /// `getItemId`.
    gives: i16,
    how: How,
}

#[allow(clippy::too_many_arguments)]
const fn w(item: &'static str, object: &'static str, model: i16, price: i16, count: i16, text: u16, prompt: u16, gives: i16, how: How) -> Ware {
    Ware { item, object, model, price, count, texts: (text, prompt), gives, how }
}

/// Several at more than one price: the first is what's meant without one.
const WARES: &[Ware] = &[
    w("deku_shield", "object_gi_shield_1", 0x1C, 40, 1, 0x9F, 0x89, 0x29, How::Worn(EQUIP_TYPE_SHIELD, EQUIP_INV_SHIELD_DEKU, false)),
    w("hylian_shield", "object_gi_shield_2", 0x2B, 80, 1, 0xA9, 0x92, 0x2A, How::Worn(EQUIP_TYPE_SHIELD, EQUIP_INV_SHIELD_HYLIAN, false)),
    w("goron_tunic", "object_gi_clothes", 0x3B, 200, 1, 0xAA, 0x93, 0x2C, How::Worn(EQUIP_TYPE_TUNIC, EQUIP_INV_TUNIC_GORON, true)),
    w("zora_tunic", "object_gi_clothes", 0x3C, 300, 1, 0xAB, 0x94, 0x2D, How::Worn(EQUIP_TYPE_TUNIC, EQUIP_INV_TUNIC_ZORA, true)),
    w("deku_nuts_5", "object_gi_nuts", 0x11, 15, 5, 0xB2, 0x7F, 0x63, How::Nuts),
    w("deku_nuts_10", "object_gi_nuts", 0x11, 30, 10, 0xA2, 0x87, 0x64, How::Nuts),
    w("deku_stick", "object_gi_stick", 0x1A, 10, 1, 0xA1, 0x88, 0x07, How::Sticks),
    w("deku_seeds_30", "object_gi_seed", 0x47, 30, 30, 0xDF, 0xDE, 0x69, How::Seeds),
    w("arrows_10", "object_gi_arrow", 0x24, 20, 10, 0xA0, 0x8A, 0x49, How::Arrows),
    w("arrows_30", "object_gi_arrow", 0x25, 60, 30, 0xC1, 0x9B, 0x4A, How::Arrows),
    w("arrows_50", "object_gi_arrow", 0x26, 90, 50, 0xB0, 0x7D, 0x4B, How::Arrows),
    w("bombs_5", "object_gi_bomb_1", 0x1F, 25, 5, 0xA3, 0x8B, 0x01, How::Bombs),
    w("bombs_5", "object_gi_bomb_1", 0x1F, 35, 5, 0xCB, 0xCA, 0x01, How::Bombs),
    w("bombs_10", "object_gi_bomb_1", 0x1F, 50, 10, 0xB1, 0x7C, 0x66, How::Bombs),
    w("bombs_20", "object_gi_bomb_1", 0x1F, 80, 20, 0x1C, 0x06, 0x67, How::Bombs),
    w("bombs_30", "object_gi_bomb_1", 0x1F, 120, 30, 0x1D, 0x1E, 0x68, How::Bombs),
    w("bombchus_10", "object_gi_bomb_2", 0x27, 100, 10, 0xBC, 0x8C, 0x03, How::Bombchus),
    w("bombchus_20", "object_gi_bomb_2", 0x27, 180, 20, 0x61, 0x2A, 0x6B, How::Bombchus),
    w("recovery_heart", "object_gi_heart", 0x08, 10, 16, 0xAC, 0x95, 0x48, How::Heart),
    w("bottle_of_red_potion", "object_gi_liquid", 0x37, 30, 1, 0xA5, 0x8E, 0x10, How::Bottled),
    w("bottle_of_red_potion", "object_gi_liquid", 0x37, 40, 1, 0x64, 0x62, 0x10, How::Bottled),
    w("bottle_of_red_potion", "object_gi_liquid", 0x37, 50, 1, 0x65, 0x63, 0x10, How::Bottled),
    w("bottle_of_green_potion", "object_gi_liquid", 0x36, 30, 1, 0xA6, 0x8F, 0x11, How::Bottled),
    w("bottle_with_fish", "object_gi_fish", 0x3E, 200, 1, 0xB3, 0x7E, 0x6C, How::Bottled),
    w("bottle_with_bugs", "object_gi_insect", 0x67, 50, 1, 0xBB, 0xBA, 0x6D, How::Bottled),
    w("bottle_with_blue_fire", "object_gi_fire", 0x66, 300, 1, 0xB9, 0xB8, 0x6E, How::Bottled),
    w("bottle_with_poe", "object_gi_ghost", 0x69, 30, 1, 0x506D, 0x506E, 0x6F, How::Bottled),
    w("bottle_with_fairy", "object_gi_soul", 0x6A, 50, 1, 0xB7, 0xB6, 0x13, How::Bottled),
];

/// What can't be sold though it can be given: money, and what's no use but out of a chest.
const NOT_SOLD: [&str; 6] = ["green_rupee", "blue_rupee", "red_rupee", "purple_rupee", "huge_rupee", "ice_trap"];

/// Everything a shop can sell, with its price in the original (`kit_project::Catalogue::sells`).
pub fn names() -> Vec<(&'static str, Option<i16>)> {
    let mut out: Vec<(&'static str, Option<i16>)> = Vec::new();
    for w in WARES {
        if !out.iter().any(|o| o.0 == w.item) {
            out.push((w.item, Some(w.price)));
        }
    }
    let rest: Vec<_> = item_names::names()[0].iter().filter(|n| !NOT_SOLD.contains(n) && !out.iter().any(|o| o.0 == **n)).map(|n| (*n, None)).collect();
    out.extend(rest);
    out
}

/// What the original's shops call it for the converter: the item's name and price by its price and what
/// it gives (`ShopItemEntry::getItemId`, `price`).
pub fn name_of(gives: i16, price: i16) -> Option<&'static str> {
    WARES.iter().find(|w| (w.gives, w.price) == (gives, price)).map(|w| w.item)
}

/// A shopkeeper's facts, by the spots on the shelves: how many of what's there Link has bought.
pub const SOLD: [&str; SHELF_SPOTS] = ["sold_1", "sold_2", "sold_3", "sold_4", "sold_5", "sold_6", "sold_7", "sold_8"];

/// The sign in the place of what's sold out: its object, its model, and what's said of it.
pub const SOLD_OUT: (&str, i16, u16) = ("object_gi_soldout", 0x58, 0xBD);

/// Something on a shelf, as its place has it.
#[derive(Debug, Clone, PartialEq)]
pub struct Good {
    pub item: &'static str,
    how: How,
    /// The `OBJECT_*` its model is in, and the model (`GetItemDrawID`).
    pub object: i16,
    pub model: i16,
    pub price: i16,
    count: i16,
    /// `GetItemID`.
    pub gives: i16,
    /// The text ids of what's said of it, and as Link is about to buy it.
    pub text: u16,
    pub prompt: u16,
    /// How many there are to sell, and the fact that counts those sold (`SOLD`, whole).
    pub left: Option<u16>,
    pub sold: String,
    pub when: Option<Condition>,
}

/// What comes of buying something (`EnGirlACanBuyResult`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bought {
    /// Link holds it up, and pays after (`CANBUY_RESULT_SUCCESS_FANFARE`).
    HeldUp,
    /// He has it at once (`CANBUY_RESULT_SUCCESS`).
    Taken,
    NotNow,
    NeedsBottle,
    NeedsRupees,
}

/// What a place with `g` to sell has to load: its model's object, and the sign's if there's an end to it.
pub fn objects(g: &kit_project::Good, items: &ItemTables, scenes: &SceneTable) -> Vec<String> {
    let of = |id: i16| scenes.objects.get(id as usize).cloned();
    let model = match WARES.iter().find(|w| w.item == g.item) {
        Some(w) => Some(w.object.to_string()),
        None => item_names::given(&g.item).and_then(|i| of(items.get_item(i)?.object_id)),
    };
    model.into_iter().chain(g.left.map(|_| SOLD_OUT.0.to_string())).collect()
}

/// A good's words: what's said of it, and as it's about to be bought. `None` for the original's.
pub type Words = Option<(Vec<u8>, Vec<u8>)>;

impl Good {
    /// What `g` comes to, and its words if they aren't the original's.
    pub fn new(g: &kit_project::Good, items: &ItemTables, scenes: &SceneTable, texts: &MessageTable) -> Result<(Good, Words), String> {
        let ware = WARES.iter().find(|w| w.item == g.item && Some(w.price) == g.price).or_else(|| WARES.iter().find(|w| w.item == g.item));
        let good = |item, how, object, model, price, count, gives, (text, prompt)| Good {
            item,
            how,
            object,
            model,
            price: g.price.unwrap_or(price),
            count,
            gives,
            text,
            prompt,
            left: g.left,
            sold: String::new(),
            when: g.when.clone(),
        };
        let good = match ware {
            Some(w) => good(w.item, w.how, scenes.object_id(w.object).ok_or_else(|| format!("the asset pack has no {}", w.object))?, w.model, w.price, w.count, w.gives, w.texts),
            None => {
                let (item, gives) = names().into_iter().find(|n| n.0 == g.item).and_then(|n| Some((n.0, item_names::given(n.0)?))).ok_or_else(|| format!("a shop can't sell \"{}\"", g.item))?;
                let of = items.get_item(gives).ok_or_else(|| format!("the asset pack has no {item}"))?;
                // What's caught goes in a bottle Link has; milk and the letter bring their own.
                let bottled = (ITEM_BOTTLE_POTION_RED..=ITEM_BOTTLE_POE).contains(&of.item_id) && ![ITEM_BOTTLE_MILK_FULL, ITEM_BOTTLE_RUTOS_LETTER].contains(&of.item_id);
                good(item, if bottled { How::Bottled } else { How::Given }, of.object_id, of.gi.unsigned_abs() as i16 - 1, 0, 1, gives, (0, 0))
            }
        };
        let own = ware.is_none_or(|w| w.price != good.price) || g.name.is_some() || g.says.is_some();
        let words = own.then(|| good.words(g, ware, texts)).transpose()?;
        Ok((good, words))
    }

    /// In the original's manner, and with its words where the project gives none.
    fn words(&self, g: &kit_project::Good, ware: Option<&Ware>, texts: &MessageTable) -> Result<(Vec<u8>, Vec<u8>), String> {
        let was = |id| texts.raw(id).map(decode).unwrap_or_default();
        let (about, prompt) = ware.map_or_else(Default::default, |w| (was(w.texts.0), was(w.texts.1)));
        // "{COLOR:RED}Deku Shield   40 Rupees\n{COLOR:DEFAULT}Once equipped, ...", "Deku Shield   40 Rupees{..".
        let called = |t: &str| t.split(" Rupees").next().map(|t| t.trim_end_matches(|c: char| c.is_ascii_digit()).replace("{QUICKTEXT_ENABLE}", "").replace("{COLOR:RED}", "")).unwrap_or_default();
        let name = |t: &str| match &g.name {
            Some(n) => format!("{}   ", n.trim()),
            None if ware.is_none() => format!("{}   ", titled(self.item)),
            None => called(t),
        };
        let says = match &g.says {
            Some(s) => {
                let boxes = crate::things::lay_out(s).map_err(|e| e.what)?;
                match &boxes[..] {
                    [] => String::new(),
                    [one] if one.len() < 4 => one.join("\n"),
                    _ => return Err("its words are too long: there's room for three lines".into()),
                }
            }
            None => about.split_once("{COLOR:DEFAULT}").map(|t| t.1.replace("{QUICKTEXT_DISABLE}{PERSISTENT}", "")).unwrap_or_default(),
        };
        let price = format!("{} Rupee{}", self.price, if self.price == 1 { "" } else { "s" });
        let write = |t: String| encode(&t).map_err(|e: EncodeError| e.what);
        Ok((
            write(format!("{{QUICKTEXT_ENABLE}}{{COLOR:RED}}{}{price}\n{{COLOR:DEFAULT}}{says}{{QUICKTEXT_DISABLE}}{{PERSISTENT}}", name(&about)))?,
            write(format!("{{QUICKTEXT_ENABLE}}{}{price}{{QUICKTEXT_DISABLE}}\n\n{{TWO_CHOICE}}{{COLOR:ADJUSTABLE}}Buy\nDon't buy{{COLOR:DEFAULT}}", name(&prompt)))?,
        ))
    }

    /// It's been sold as often as there were (`SI_SOLD_OUT`).
    pub fn sold_out(&self, play: &PlayState) -> bool {
        self.left.is_some_and(|n| play.fact(&self.sold) >= n as i32)
    }

    /// `canBuyFunc`.
    pub fn buy(&self, s: &SaveContext) -> Bought {
        let full = |item: u8, upgrade: usize| s.ammo(item) as i32 >= s.cur_capacity(upgrade) as i32;
        // For the first of its kind he's shown what it is.
        let new = |item: u8| if item_check_obtainability(s, item) == ITEM_NONE { Bought::HeldUp } else { Bought::Taken };
        let (cant, how) = match self.how {
            How::Arrows => (item_check_obtainability(s, ITEM_BOW) == ITEM_NONE || full(ITEM_BOW, UPG_QUIVER), Bought::Taken),
            How::Bombs => (full(ITEM_BOMB, UPG_BOMB_BAG), Bought::Taken),
            How::Bombchus => (s.ammo(ITEM_BOMBCHU) >= 50, new(ITEM_BOMBCHU)),
            How::Nuts => (s.cur_capacity(UPG_DEKU_NUTS) != 0 && full(ITEM_DEKU_NUT, UPG_DEKU_NUTS), new(ITEM_DEKU_NUT)),
            How::Sticks => (s.cur_capacity(UPG_DEKU_STICKS) != 0 && full(ITEM_DEKU_STICK, UPG_DEKU_STICKS), new(ITEM_DEKU_STICK)),
            How::Seeds => (full(ITEM_SLINGSHOT, UPG_BULLET_BAG), new(ITEM_DEKU_SEEDS)),
            How::Heart => (s.health_capacity == s.health, Bought::Taken),
            How::Worn(of, which, adult) => (adult && !s.adult || s.check_owned_equip(of, which), Bought::HeldUp),
            How::Bottled => (false, Bought::HeldUp),
            How::Given => (has_already(s, self.item), Bought::HeldUp),
        };
        match () {
            _ if cant => Bought::NotNow,
            _ if self.how == How::Bottled && !inventory_has_empty_bottle(s) => Bought::NeedsBottle,
            _ if s.rupees < self.price => Bought::NeedsRupees,
            _ => how,
        }
    }

    /// `itemGiveFunc`: what's `Bought::Taken`, and its price.
    pub fn give(&self, play: &mut PlayState) {
        let item = match (self.how, self.count) {
            (How::Bombs, 5) => ITEM_BOMBS_5,
            (How::Bombs, 10) => ITEM_BOMBS_10,
            (How::Bombs, 20) => ITEM_BOMBS_20,
            (How::Bombs, _) => ITEM_BOMBS_30,
            (How::Nuts, 5) => ITEM_DEKU_NUTS_5,
            (How::Nuts, _) => ITEM_DEKU_NUTS_10,
            (How::Sticks, _) => ITEM_DEKU_STICK,
            (How::Seeds, _) => ITEM_DEKU_SEEDS_30,
            _ => ITEM_NONE,
        };
        match self.how {
            How::Arrows => inventory_change_ammo(&mut play.save, ITEM_BOW, self.count),
            How::Heart => {
                health_change_by(&mut play.save, Some(&mut play.audio), self.count);
            }
            _ if item != ITEM_NONE => {
                item_give(&mut play.save, Some(&mut play.audio), item);
            }
            _ => {}
        }
        self.pay(play);
    }

    /// `buyEventFunc`: its price, and one less of it.
    pub fn pay(&self, play: &mut PlayState) {
        rupees_change_by(&mut play.save, -self.price);
        let n = play.fact(&self.sold) + 1;
        play.set_fact(&self.sold, n);
    }
}

const ITEM_BOMBS_10: u8 = 0x8F;
const ITEM_BOMBS_20: u8 = 0x90;

/// Link has it and one is enough, or he has better.
fn has_already(s: &SaveContext, item: &str) -> bool {
    let further = |upgrade: usize, n: u32| s.cur_upg_value(upgrade) >= n;
    match item {
        // He can do with another.
        "bottle" | "small_key" | "bottle_of_milk" => false,
        "quiver_40" => further(UPG_QUIVER, 2),
        "quiver_50" => further(UPG_QUIVER, 3),
        "bomb_bag_20" => further(UPG_BOMB_BAG, 1),
        "bomb_bag_30" => further(UPG_BOMB_BAG, 2),
        "bomb_bag_40" => further(UPG_BOMB_BAG, 3),
        "bullet_bag_40" => further(UPG_BULLET_BAG, 2),
        "bullet_bag_50" => further(UPG_BULLET_BAG, 3),
        "deku_sticks_up_to_20" => further(UPG_DEKU_STICKS, 2),
        "deku_sticks_up_to_30" => further(UPG_DEKU_STICKS, 3),
        "deku_nuts_up_to_30" => further(UPG_DEKU_NUTS, 2),
        "deku_nuts_up_to_40" => further(UPG_DEKU_NUTS, 3),
        _ => item_names::has(s, item),
    }
}

/// `heart_piece`: "Heart Piece".
fn titled(item: &str) -> String {
    item.split('_').map(|w| w[..1].to_uppercase() + &w[1..]).collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_for_the_label() {
        assert_eq!(titled("heart_piece"), "Heart Piece");
        assert!(names().iter().any(|n| *n == ("deku_shield", Some(40))) && names().iter().any(|n| *n == ("hookshot", None)));
        assert!(names().iter().all(|n| kit_project::is_id(n.0) && !NOT_SOLD.contains(&n.0)));
        assert_eq!(name_of(0x01, 35), Some("bombs_5"));
    }

    #[test]
    fn link_buys_what_he_can_use() {
        let mut s = SaveContext::new(0, false, 0);
        let good = |item: &str| {
            let w = WARES.iter().find(|w| w.item == item).unwrap();
            Good { item: w.item, how: w.how, object: 0, model: 0, price: w.price, count: w.count, gives: w.gives, text: 0, prompt: 0, left: None, sold: String::new(), when: None }
        };
        assert_eq!(good("deku_shield").buy(&s), Bought::NeedsRupees);
        s.rupees = 99;
        assert_eq!(good("deku_shield").buy(&s), Bought::HeldUp);
        assert_eq!(good("bottle_with_fairy").buy(&s), Bought::NeedsBottle);
        assert_eq!(good("arrows_10").buy(&s), Bought::NotNow);
        assert_eq!(good("bombs_5").buy(&s), Bought::NotNow);
        assert_eq!(good("recovery_heart").buy(&s), Bought::NotNow);
        assert_eq!(good("deku_nuts_5").buy(&s), Bought::HeldUp);
        item_give(&mut s, None, ITEM_SHIELD_DEKU);
        assert_eq!(good("deku_shield").buy(&s), Bought::NotNow);
    }
}
