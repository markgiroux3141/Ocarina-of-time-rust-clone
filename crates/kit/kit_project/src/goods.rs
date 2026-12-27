//! What a shop sells: `"sells": ["deku_shield", { "item": "hookshot", "price": 120, "left": 1 }]`, read
//! off the shelves as they're seen: the upper row from left to right, then the lower.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::Condition;
use crate::things::{Catalogue, unknown};

/// As many as the shelves have room for.
pub const SHELF_SPOTS: usize = 8;
/// What the fullest purse holds.
pub const HIGHEST_PRICE: i16 = 500;

/// One spot on the shelves.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Good {
    pub item: String,
    /// In rupees. Left out, what it costs in the original.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub price: Option<i16>,
    /// What the shop calls it, and says of it. Left out, as in the original.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub says: Option<String>,
    /// How many there are to sell, for good. Left out, it never runs out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub left: Option<u16>,
    /// When it's on the shelf. Always, if left out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<Condition>,
}

impl Good {
    /// What a spot is written as, if it's something.
    pub fn read(v: &Value) -> Result<Option<Good>, String> {
        match v {
            Value::Null => Ok(None),
            Value::String(item) => Ok(Some(Good { item: item.clone(), ..Default::default() })),
            _ => serde_json::from_value(v.clone()).map(Some).map_err(|e| e.to_string()),
        }
    }

    /// As short as it can be written: `"deku_shield"`, if there's no more to it.
    pub fn write(&self) -> Value {
        let plain = Good { item: self.item.clone(), ..Default::default() };
        if *self == plain { self.item.clone().into() } else { serde_json::to_value(self).unwrap_or_default() }
    }
}

/// The spots `v` gives, with what's wrong with the first that isn't right. `when` checks a condition.
pub(crate) fn goods(kinds: &Catalogue, v: &Value, when: &mut dyn FnMut(Condition) -> Result<Condition, String>) -> Result<Vec<Option<Good>>, String> {
    let list = v.as_array().ok_or_else(|| format!("{v} should be a list of what's sold, such as [\"deku_shield\", \"deku_nuts_5\"]"))?;
    if list.len() > SHELF_SPOTS {
        return Err(format!("the shelves have room for {SHELF_SPOTS} things, not {}", list.len()));
    }
    let read = |(i, v): (usize, &Value)| {
        let say = |e: String| format!("spot {}: {e}", i + 1);
        let Some(mut g) = Good::read(v).map_err(say)? else { return Ok(None) };
        let Some(known) = kinds.sells.iter().find(|s| s.0 == g.item) else {
            let names: Vec<&str> = kinds.sells.iter().map(|s| s.0).collect();
            return Err(say(unknown("thing to sell", &g.item, &names)));
        };
        match g.price {
            Some(p) if !(0..=HIGHEST_PRICE).contains(&p) => return Err(say(format!("the price should be from 0 to {HIGHEST_PRICE}, the most Link can carry"))),
            None if known.1.is_none() => return Err(say(format!("no shop of the original's sells {}, so it needs a price", g.item))),
            _ => {}
        }
        if g.left == Some(0) {
            return Err(say("none left of it: leave the spot empty (null) instead".into()));
        }
        if let Some(w) = g.when.take() {
            g.when = Some(when(w).map_err(|e| say(format!("when: {e}")))?);
        }
        Ok(Some(g))
    };
    list.iter().enumerate().map(read).collect()
}
