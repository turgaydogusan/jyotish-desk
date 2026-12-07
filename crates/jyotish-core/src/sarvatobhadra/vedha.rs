//! Vedha: ızgaranın karşılıklı kenarlarındaki nakshatralar arasındaki engel (§4.15 (c)).
//!
//! Dış kuşaktaki bir grahanın bakışı ızgaranın ortasından karşı kenara düşer. Bakışın düştüğü
//! hücre **karşı** vedhadır; onun iki komşusu grahanın **sağ** ve **sol** vedhasıdır. Komşunun
//! yerinde köşe (ara yön) duruyorsa o yan vedha yoktur: kenarların uçlarındaki sekiz nakshatra
//! böyledir.
//!
//! Hareket kuralı (v1): her graha karşı vedhayı verir; geri giden (retro) graha ayrıca sağ ve
//! sol vedhayı verir. Durağanlık ayrı bir sınıf değildir; Güneş ile Ay'ın ayrı bir kuralı yoktur
//! ve düğümler vedha vermez (bu seçimler `collect`tedir). Kurallar klasik tanımdan bellekten
//! yazılmıştır ve sahibin onayını bekler (Y4):
//! `tests/golden/modules/sarvatobhadra/REVIEW.md`.

use serde::{Deserialize, Serialize};

use crate::sarvatobhadra::grid::{sbc_cell_of_nakshatra, sbc_content, SbcCellRef, SbcContent};

/// Okumanın kararlı kimliği.
pub const SARVATOBHADRA_METHOD: &str = "sarvatobhadra.grid_v1";

/// Izgaranın dört kenarı; satır 1 doğu, sütun 9 güney, satır 9 batı, sütun 1 kuzeydir.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub enum SbcSide {
    East,
    South,
    West,
    North,
}

impl SbcSide {
    /// Karşı kenar.
    pub fn facing(self) -> SbcSide {
        match self {
            SbcSide::East => SbcSide::West,
            SbcSide::South => SbcSide::North,
            SbcSide::West => SbcSide::East,
            SbcSide::North => SbcSide::South,
        }
    }

    /// Bakışın ızgaradaki yönü: (sütun adımı, satır adımı).
    fn gaze(self) -> (i8, i8) {
        match self {
            SbcSide::East => (0, 1),
            SbcSide::South => (-1, 0),
            SbcSide::West => (0, -1),
            SbcSide::North => (1, 0),
        }
    }
}

/// Vedhanın yönü.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub enum VedhaDirection {
    Front,
    Right,
    Left,
}

/// Bir nakshatranın vedha hedefleri; yan hedef kenarın ucunda yoktur.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct VedhaTargets {
    /// 28'li numara.
    pub front: u8,
    pub right: Option<u8>,
    pub left: Option<u8>,
}

/// Bir grahanın verdiği tek vedha.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct VedhaHit {
    pub direction: VedhaDirection,
    /// 28'li numara.
    pub nakshatra: u8,
}

/// Nakshatranın durduğu kenar; `n` 1..=28 dışındaysa `None`.
pub fn sbc_side(n: u8) -> Option<SbcSide> {
    let cell = sbc_cell_of_nakshatra(n)?;
    match (cell.row, cell.col) {
        (1, _) => Some(SbcSide::East),
        (9, _) => Some(SbcSide::West),
        (_, 9) => Some(SbcSide::South),
        (_, 1) => Some(SbcSide::North),
        _ => None,
    }
}

/// Hücreden `(sütun adımı, satır adımı)` kadar gidilen hücredeki nakshatra.
fn nakshatra_at(cell: SbcCellRef, step: (i8, i8)) -> Option<u8> {
    let col = i16::from(cell.col) + i16::from(step.0);
    let row = i16::from(cell.row) + i16::from(step.1);
    let cell = SbcCellRef {
        row: u8::try_from(row).ok()?,
        col: u8::try_from(col).ok()?,
    };
    match sbc_content(cell)? {
        SbcContent::Nakshatra(n) => Some(*n),
        _ => None,
    }
}

/// Nakshatranın vedha hedefleri; `n` 1..=28 dışındaysa `None`.
pub fn vedha_targets(n: u8) -> Option<VedhaTargets> {
    let cell = sbc_cell_of_nakshatra(n)?;
    let side = sbc_side(n)?;
    let (dc, dr) = side.gaze();
    // Bakış ızgaranın karşı kenarına düşer: sekiz adım ileridir.
    let front_cell = SbcCellRef {
        row: u8::try_from(i16::from(cell.row) + 8 * i16::from(dr)).ok()?,
        col: u8::try_from(i16::from(cell.col) + 8 * i16::from(dc)).ok()?,
    };
    // Bakışın sağı: (dc, dr) → (−dr, dc).
    let right_step = (-dr, dc);
    let left_step = (dr, -dc);
    let front = match sbc_content(front_cell)? {
        SbcContent::Nakshatra(front) => *front,
        _ => return None,
    };
    Some(VedhaTargets {
        front,
        right: nakshatra_at(front_cell, right_step),
        left: nakshatra_at(front_cell, left_step),
    })
}

/// Bir grahanın verdiği vedhalar: düz giden yalnızca karşıyı, retro üçünü de verir.
///
/// Sıra her zaman karşı, sağ, soldur; yan hedefi olmayan nakshatrada o vuruş düşer.
pub fn vedha_of(n: u8, retrograde: bool) -> Vec<VedhaHit> {
    let Some(targets) = vedha_targets(n) else {
        return Vec::new();
    };
    let mut out = vec![VedhaHit {
        direction: VedhaDirection::Front,
        nakshatra: targets.front,
    }];
    if retrograde {
        out.extend(targets.right.map(|nakshatra| VedhaHit {
            direction: VedhaDirection::Right,
            nakshatra,
        }));
        out.extend(targets.left.map(|nakshatra| VedhaHit {
            direction: VedhaDirection::Left,
            nakshatra,
        }));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sarvatobhadra::grid::tests::NAMES28;

    fn no(name: &str) -> u8 {
        let at = NAMES28
            .iter()
            .position(|n| *n == name)
            .unwrap_or_else(|| panic!("{name}"));
        u8::try_from(at).expect("28 adın sırası") + 1
    }

    fn maybe(name: &str) -> Option<u8> {
        (name != "—").then(|| no(name))
    }

    /// Tablo 3'ün elle yazımı: nakshatra, karşı, sağ, sol.
    const HAND_WRITTEN: [[&str; 4]; 28] = [
        ["Ashwini", "Purva Phalguni", "Uttara Phalguni", "Magha"],
        ["Bharani", "Magha", "Purva Phalguni", "—"],
        ["Krittika", "Shravana", "—", "Abhijit"],
        ["Rohini", "Abhijit", "Shravana", "Uttara Ashadha"],
        ["Mrigashira", "Uttara Ashadha", "Abhijit", "Purva Ashadha"],
        ["Ardra", "Purva Ashadha", "Uttara Ashadha", "Mula"],
        ["Punarvasu", "Mula", "Purva Ashadha", "Jyeshtha"],
        ["Pushya", "Jyeshtha", "Mula", "Anuradha"],
        ["Ashlesha", "Anuradha", "Jyeshtha", "—"],
        ["Magha", "Bharani", "—", "Ashwini"],
        ["Purva Phalguni", "Ashwini", "Bharani", "Revati"],
        ["Uttara Phalguni", "Revati", "Ashwini", "Uttara Bhadrapada"],
        ["Hasta", "Uttara Bhadrapada", "Revati", "Purva Bhadrapada"],
        [
            "Chitra",
            "Purva Bhadrapada",
            "Uttara Bhadrapada",
            "Shatabhisha",
        ],
        ["Swati", "Shatabhisha", "Purva Bhadrapada", "Dhanishta"],
        ["Vishakha", "Dhanishta", "Shatabhisha", "—"],
        ["Anuradha", "Ashlesha", "—", "Pushya"],
        ["Jyeshtha", "Pushya", "Ashlesha", "Punarvasu"],
        ["Mula", "Punarvasu", "Pushya", "Ardra"],
        ["Purva Ashadha", "Ardra", "Punarvasu", "Mrigashira"],
        ["Uttara Ashadha", "Mrigashira", "Ardra", "Rohini"],
        ["Abhijit", "Rohini", "Mrigashira", "Krittika"],
        ["Shravana", "Krittika", "Rohini", "—"],
        ["Dhanishta", "Vishakha", "—", "Swati"],
        ["Shatabhisha", "Swati", "Vishakha", "Chitra"],
        ["Purva Bhadrapada", "Chitra", "Swati", "Hasta"],
        ["Uttara Bhadrapada", "Hasta", "Chitra", "Uttara Phalguni"],
        ["Revati", "Uttara Phalguni", "Hasta", "Purva Phalguni"],
    ];

    #[test]
    fn the_targets_match_the_hand_written_table() {
        for (i, row) in HAND_WRITTEN.iter().enumerate() {
            let n = u8::try_from(i).expect("28 satır") + 1;
            assert_eq!(row[0], NAMES28[i], "{n}");
            let want = VedhaTargets {
                front: no(row[1]),
                right: maybe(row[2]),
                left: maybe(row[3]),
            };
            assert_eq!(vedha_targets(n), Some(want), "{} ({n})", row[0]);
        }
    }

    #[test]
    fn the_front_relation_is_symmetric_and_pairs_fourteen_cells() {
        let mut pairs = Vec::new();
        for n in 1..=28u8 {
            let front = vedha_targets(n).expect("hedef").front;
            assert_ne!(front, n, "{n}");
            assert_eq!(vedha_targets(front).expect("hedef").front, n, "{n}");
            pairs.push((n.min(front), n.max(front)));
        }
        pairs.sort_unstable();
        pairs.dedup();
        assert_eq!(pairs.len(), 14);
        // Karşı vedha her zaman karşı kenardadır.
        for n in 1..=28u8 {
            let side = sbc_side(n).expect("kenar");
            let front = vedha_targets(n).expect("hedef").front;
            assert_eq!(sbc_side(front), Some(side.facing()), "{n}");
        }
    }

    #[test]
    fn the_side_relations_are_mutual_and_miss_only_at_the_ends_of_a_side() {
        let mut missing = Vec::new();
        for n in 1..=28u8 {
            let t = vedha_targets(n).expect("hedef");
            match t.right {
                Some(r) => assert_eq!(vedha_targets(r).expect("hedef").right, Some(n), "{n} sağ"),
                None => missing.push((n, VedhaDirection::Right)),
            }
            match t.left {
                Some(l) => assert_eq!(vedha_targets(l).expect("hedef").left, Some(n), "{n} sol"),
                None => missing.push((n, VedhaDirection::Left)),
            }
        }
        // Kenarların uçlarındaki sekiz nakshatra: yan hedefin yerinde köşe durur.
        let want = [
            (no("Bharani"), VedhaDirection::Left),
            (no("Krittika"), VedhaDirection::Right),
            (no("Ashlesha"), VedhaDirection::Left),
            (no("Magha"), VedhaDirection::Right),
            (no("Vishakha"), VedhaDirection::Left),
            (no("Anuradha"), VedhaDirection::Right),
            (no("Shravana"), VedhaDirection::Left),
            (no("Dhanishta"), VedhaDirection::Right),
        ];
        missing.sort_unstable_by_key(|(n, _)| *n);
        let mut want = want;
        want.sort_unstable_by_key(|(n, _)| *n);
        assert_eq!(missing, want.to_vec());
    }

    #[test]
    fn a_direct_graha_vedhas_only_the_front_cell_a_retrograde_one_all_three() {
        // Rohini (4) doğu kenarındadır; karşısı Abhijit (22), sağı Shravana (23), solu
        // Uttara Ashadha (21).
        let rohini = no("Rohini");
        assert_eq!(
            vedha_of(rohini, false),
            vec![VedhaHit {
                direction: VedhaDirection::Front,
                nakshatra: no("Abhijit"),
            }]
        );
        assert_eq!(
            vedha_of(rohini, true),
            vec![
                VedhaHit {
                    direction: VedhaDirection::Front,
                    nakshatra: no("Abhijit"),
                },
                VedhaHit {
                    direction: VedhaDirection::Right,
                    nakshatra: no("Shravana"),
                },
                VedhaHit {
                    direction: VedhaDirection::Left,
                    nakshatra: no("Uttara Ashadha"),
                },
            ]
        );
        // Krittika (3) kenarın ucundadır: retro bile olsa sağ vedhası yoktur.
        assert_eq!(
            vedha_of(no("Krittika"), true),
            vec![
                VedhaHit {
                    direction: VedhaDirection::Front,
                    nakshatra: no("Shravana"),
                },
                VedhaHit {
                    direction: VedhaDirection::Left,
                    nakshatra: no("Abhijit"),
                },
            ]
        );
        // Her nakshatrada düz bir vuruş, retroda en az iki, en çok üç.
        for n in 1..=28u8 {
            assert_eq!(vedha_of(n, false).len(), 1, "{n}");
            let retro = vedha_of(n, true);
            assert!((2..=3).contains(&retro.len()), "{n}: {}", retro.len());
            assert_eq!(retro[0].direction, VedhaDirection::Front, "{n}");
        }
    }

    #[test]
    fn out_of_range_nakshatras_have_no_side_and_no_targets() {
        for n in [0u8, 29, 30, 255] {
            assert_eq!(sbc_side(n), None, "{n}");
            assert_eq!(vedha_targets(n), None, "{n}");
            assert!(vedha_of(n, false).is_empty(), "{n}");
            assert!(vedha_of(n, true).is_empty(), "{n}");
        }
    }
}
