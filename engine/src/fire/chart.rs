//! §12.6, p. 97. data/chart-readings/p097/lower-{a,b,assessment}.json.
//! Ordered dice (rule-12-0/dice-order). Follow the printed chart where
//! p. 25 reverses the two outcomes (rule-12-6/armor-example and
//! rule-12-6/infantry-example). Fixed TOE losses, never percentages.

use super::{Announcement, Cover, Shot};
use crate::secrets::Class;

// Each column stores the last sequential roll for (no effect, pinned
// without loss, one loss). Equal limits omit a result. 0 means empty.
// A higher roll costs two. Gun losses never pin (§12.44).
const INFANTRY: [[u8; 3]; 9] = [
    [53, 66, 66],
    [44, 66, 66],
    [41, 65, 66],
    [34, 64, 66],
    [24, 61, 66],
    [16, 44, 66],
    [0, 35, 64],
    [0, 32, 56],
    [0, 31, 55],
];
const ARMOR: [[u8; 3]; 9] = [
    [62, 66, 66],
    [54, 66, 66],
    [45, 66, 66],
    [36, 66, 66],
    [31, 66, 66],
    [22, 66, 66],
    [14, 63, 66],
    [0, 62, 66],
    [0, 54, 66],
];
const GUN: [[u8; 3]; 9] = [
    [61, 61, 66],
    [54, 54, 66],
    [46, 46, 66],
    [36, 36, 66],
    [26, 26, 66],
    [22, 22, 64],
    [12, 12, 56],
    [0, 0, 54],
    [0, 0, 36],
];

pub(super) fn shot(announcement: Announcement, cover: Cover, dice: [u8; 2]) -> Shot {
    // secrets::Referee requires positive Actual Points. Cap at the final
    // printed column before moving left by whole columns (§§12.33–34).
    let base = ((announcement.actual_points - 1) / 2).min(8) as u8;
    let index = base.checked_sub(cover.left(announcement.target.class));
    let mut shot = Shot {
        announcement,
        column: index.map(|i| 2 * i + 1),
        dice,
        lost: 0,
        pinned: false,
    };
    if let Some(i) = index {
        let class = announcement.target.class;
        let [miss, pin, one] = match class {
            Class::Infantry => INFANTRY,
            Class::Armor => ARMOR,
            Class::Gun => GUN,
        }[usize::from(i)];
        let roll = 10 * dice[0] + dice[1];
        shot.lost = u8::from(roll > pin) + u8::from(roll > one);
        // p.97 result key and September 030. Only this battalion equivalent.
        shot.pinned = roll > miss && class != Class::Gun && cover != Cover::LevelThreeCity;
    }
    shot
}
