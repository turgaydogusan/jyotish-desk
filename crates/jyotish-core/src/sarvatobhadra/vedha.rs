//! Vedha: ızgaradaki bir grahanın engellediği hücreler (§4.15 (c)).
//!
//! Dış kuşaktaki bir grahanın bakışı ızgaranın ortasından karşı kenara düşer; düştüğü hücre
//! **karşı** (sammukha) vedhadır ve yalnızca o nakshatrayı vurur. **Yan** vedha grahanın kendi
//! hücresinden 45°'lik köşegen boyunca yürür: geçtiği her iç hücreyi (ünlü, ad harfi, burç,
//! tithi grubu) ve dış kuşakta durduğu nakshatrayı vurur. Bakış `(dc, dr)` ise sağ köşegenin
//! adımı `(dc − dr, dr + dc)`, solunki `(dc + dr, dr − dc)`; sağ ile sol bakışın yönüne göredir.
//! Her nakshatranın iki yan hedefi vardır: köşegen okumada düşen yan vedha yoktur.
//!
//! Hareket kuralı (v2): her graha üç vedhayı da verir; düğümler de verir. Retro işareti raporda
//! durur (`SbcPlacement::retrograde`) ama hangi vedhanın verileceğini belirlemez. Durağanlık
//! ayrı bir sınıf değildir ve Güneş ile Ay'ın ayrı bir kuralı yoktur. Kurallar sahibin yetki
//! verdiği oturumun kararıdır ve basılı kaynakla denetlenmedi (Y4):
//! `tests/golden/modules/sarvatobhadra/REVIEW.md`.

use serde::{Deserialize, Serialize};

use crate::sarvatobhadra::grid::{sbc_cell_of_nakshatra, sbc_content, SbcCellRef, SbcContent};

/// Okumanın kararlı kimliği.
pub const SARVATOBHADRA_METHOD: &str = "sarvatobhadra.grid_v2";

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

/// Yan vedhanın hedefi: köşegenin ucundaki nakshatra ve yolu.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct VedhaSide {
    /// 28'li numara.
    pub nakshatra: u8,
    /// Köşegenin geçtiği iç hücreler, grahadan uzaklaşma sırasıyla.
    pub path: Vec<SbcCellRef>,
}

/// Bir nakshatranın vedha hedefleri; üçü de her zaman vardır.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct VedhaTargets {
    /// 28'li numara.
    pub front: u8,
    pub right: VedhaSide,
    pub left: VedhaSide,
}

/// Bir grahanın verdiği tek vedha.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct VedhaHit {
    pub direction: VedhaDirection,
    /// 28'li numara.
    pub nakshatra: u8,
    /// Yan vedhanın yolundaki iç hücreler; karşı vedhada boştur.
    pub path: Vec<SbcCellRef>,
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

/// Köşegen yürüyüşü: `step` = `(sütun adımı, satır adımı)`. Dış kuşağa (satır ya da sütun 1
/// veya 9) varınca durur; orada nakshatra yoksa hedef yoktur.
fn diagonal(from: SbcCellRef, step: (i8, i8)) -> Option<VedhaSide> {
    let mut path = Vec::new();
    let (mut row, mut col) = (i16::from(from.row), i16::from(from.col));
    loop {
        row += i16::from(step.1);
        col += i16::from(step.0);
        let cell = SbcCellRef {
            row: u8::try_from(row).ok()?,
            col: u8::try_from(col).ok()?,
        };
        let content = sbc_content(cell)?;
        if matches!(cell.row, 1 | 9) || matches!(cell.col, 1 | 9) {
            let SbcContent::Nakshatra(nakshatra) = content else {
                return None;
            };
            return Some(VedhaSide {
                nakshatra: *nakshatra,
                path,
            });
        }
        path.push(cell);
    }
}

/// Nakshatranın vedha hedefleri; `n` 1..=28 dışındaysa `None`.
pub fn vedha_targets(n: u8) -> Option<VedhaTargets> {
    let cell = sbc_cell_of_nakshatra(n)?;
    let (dc, dr) = sbc_side(n)?.gaze();
    // Bakış ızgaranın karşı kenarına düşer: sekiz adım ileridir.
    let front_cell = SbcCellRef {
        row: u8::try_from(i16::from(cell.row) + 8 * i16::from(dr)).ok()?,
        col: u8::try_from(i16::from(cell.col) + 8 * i16::from(dc)).ok()?,
    };
    let SbcContent::Nakshatra(front) = sbc_content(front_cell)? else {
        return None;
    };
    Some(VedhaTargets {
        front: *front,
        right: diagonal(cell, (dc - dr, dr + dc))?,
        left: diagonal(cell, (dc + dr, dr - dc))?,
    })
}

/// Bir grahanın verdiği vedhalar: karşı, sağ, sol sırasında üçü birden.
///
/// Karşı vuruş yalnızca karşıdaki nakshatrayı, yan vuruşlar köşegenin iç hücrelerini de taşır.
pub fn vedha_of(n: u8) -> Vec<VedhaHit> {
    let Some(targets) = vedha_targets(n) else {
        return Vec::new();
    };
    vec![
        VedhaHit {
            direction: VedhaDirection::Front,
            nakshatra: targets.front,
            path: Vec::new(),
        },
        VedhaHit {
            direction: VedhaDirection::Right,
            nakshatra: targets.right.nakshatra,
            path: targets.right.path,
        },
        VedhaHit {
            direction: VedhaDirection::Left,
            nakshatra: targets.left.nakshatra,
            path: targets.left.path,
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sarvatobhadra::grid::tests::{code, NAMES28};

    fn no(name: &str) -> u8 {
        let at = NAMES28
            .iter()
            .position(|n| *n == name)
            .unwrap_or_else(|| panic!("{name}"));
        u8::try_from(at).expect("28 adın sırası") + 1
    }

    /// Yolun hücreleri, tablonun yazımıyla; boş yol "—".
    fn path(cells: &[SbcCellRef]) -> String {
        if cells.is_empty() {
            return "—".to_owned();
        }
        cells
            .iter()
            .map(|c| code(sbc_content(*c).expect("hücre")))
            .collect::<Vec<String>>()
            .join("; ")
    }

    /// Tablo 3'ün elle yazımı (REVIEW §3.10): nakshatra, karşı, sağ, sağın yolu, sol, solun
    /// yolu. Yol grahadan uzaklaşma sırasındadır.
    const HAND_WRITTEN: [[&str; 6]; 28] = [
        [
            "Ashwini",
            "Purva Phalguni",
            "Jyeshtha",
            "H:ca; R:Pisces; U:aḥ; R:Sagittarius; H:ya",
            "Rohini",
            "U:u",
        ],
        [
            "Bharani",
            "Magha",
            "Anuradha",
            "H:la; R:Aries; T:Rikta; T:Jaya; R:Scorpio; H:na",
            "Krittika",
            "—",
        ],
        [
            "Krittika",
            "Shravana",
            "Bharani",
            "—",
            "Vishakha",
            "H:a; R:Taurus; T:Nanda; T:Bhadra; R:Libra; H:ta",
        ],
        [
            "Rohini",
            "Abhijit",
            "Ashwini",
            "U:u",
            "Swati",
            "H:va; R:Gemini; U:au; R:Virgo; H:ra",
        ],
        [
            "Mrigashira",
            "Uttara Ashadha",
            "Revati",
            "H:a; H:la",
            "Chitra",
            "H:ka; R:Cancer; R:Leo; H:pa",
        ],
        [
            "Ardra",
            "Purva Ashadha",
            "Uttara Bhadrapada",
            "H:va; U:ḷ; H:ca",
            "Hasta",
            "H:ha; U:ḹ; H:ṭa",
        ],
        [
            "Punarvasu",
            "Mula",
            "Purva Bhadrapada",
            "H:ka; R:Taurus; R:Aries; H:da",
            "Uttara Phalguni",
            "H:ḍa; H:ma",
        ],
        [
            "Pushya",
            "Jyeshtha",
            "Shatabhisha",
            "H:ha; R:Gemini; U:o; R:Pisces; H:sa",
            "Purva Phalguni",
            "U:ū",
        ],
        [
            "Ashlesha",
            "Anuradha",
            "Dhanishta",
            "H:ḍa; R:Cancer; T:Nanda; T:Rikta; R:Aquarius; H:ga",
            "Magha",
            "—",
        ],
        [
            "Magha",
            "Bharani",
            "Ashlesha",
            "—",
            "Shravana",
            "H:ma; R:Leo; T:Bhadra; T:Jaya; R:Capricorn; H:kha",
        ],
        [
            "Purva Phalguni",
            "Ashwini",
            "Pushya",
            "U:ū",
            "Abhijit",
            "H:ṭa; R:Virgo; U:aṃ; R:Sagittarius; H:ja",
        ],
        [
            "Uttara Phalguni",
            "Revati",
            "Punarvasu",
            "H:ma; H:ḍa",
            "Uttara Ashadha",
            "H:pa; R:Libra; R:Scorpio; H:bha",
        ],
        [
            "Hasta",
            "Uttara Bhadrapada",
            "Ardra",
            "H:ṭa; U:ḹ; H:ha",
            "Purva Ashadha",
            "H:ra; U:e; H:ya",
        ],
        [
            "Chitra",
            "Purva Bhadrapada",
            "Mrigashira",
            "H:pa; R:Leo; R:Cancer; H:ka",
            "Mula",
            "H:ta; H:na",
        ],
        [
            "Swati",
            "Shatabhisha",
            "Rohini",
            "H:ra; R:Virgo; U:au; R:Gemini; H:va",
            "Jyeshtha",
            "U:ṛ",
        ],
        [
            "Vishakha",
            "Dhanishta",
            "Krittika",
            "H:ta; R:Libra; T:Bhadra; T:Nanda; R:Taurus; H:a",
            "Anuradha",
            "—",
        ],
        [
            "Anuradha",
            "Ashlesha",
            "Vishakha",
            "—",
            "Bharani",
            "H:na; R:Scorpio; T:Jaya; T:Rikta; R:Aries; H:la",
        ],
        [
            "Jyeshtha",
            "Pushya",
            "Swati",
            "U:ṛ",
            "Ashwini",
            "H:ya; R:Sagittarius; U:aḥ; R:Pisces; H:ca",
        ],
        [
            "Mula",
            "Punarvasu",
            "Chitra",
            "H:na; H:ta",
            "Revati",
            "H:bha; R:Capricorn; R:Aquarius; H:da",
        ],
        [
            "Purva Ashadha",
            "Ardra",
            "Hasta",
            "H:ya; U:e; H:ra",
            "Uttara Bhadrapada",
            "H:ja; U:ai; H:sa",
        ],
        [
            "Uttara Ashadha",
            "Mrigashira",
            "Uttara Phalguni",
            "H:bha; R:Scorpio; R:Libra; H:pa",
            "Purva Bhadrapada",
            "H:kha; H:ga",
        ],
        [
            "Abhijit",
            "Rohini",
            "Purva Phalguni",
            "H:ja; R:Sagittarius; U:aṃ; R:Virgo; H:ṭa",
            "Shatabhisha",
            "U:ṝ",
        ],
        [
            "Shravana",
            "Krittika",
            "Magha",
            "H:kha; R:Capricorn; T:Jaya; T:Bhadra; R:Leo; H:ma",
            "Dhanishta",
            "—",
        ],
        [
            "Dhanishta",
            "Vishakha",
            "Shravana",
            "—",
            "Ashlesha",
            "H:ga; R:Aquarius; T:Rikta; T:Nanda; R:Cancer; H:ḍa",
        ],
        [
            "Shatabhisha",
            "Swati",
            "Abhijit",
            "U:ṝ",
            "Pushya",
            "H:sa; R:Pisces; U:o; R:Gemini; H:ha",
        ],
        [
            "Purva Bhadrapada",
            "Chitra",
            "Uttara Ashadha",
            "H:ga; H:kha",
            "Punarvasu",
            "H:da; R:Aries; R:Taurus; H:ka",
        ],
        [
            "Uttara Bhadrapada",
            "Hasta",
            "Purva Ashadha",
            "H:sa; U:ai; H:ja",
            "Ardra",
            "H:ca; U:ḷ; H:va",
        ],
        [
            "Revati",
            "Uttara Phalguni",
            "Mula",
            "H:da; R:Aquarius; R:Capricorn; H:bha",
            "Mrigashira",
            "H:la; H:a",
        ],
    ];

    #[test]
    fn the_targets_match_the_hand_written_table() {
        for (i, row) in HAND_WRITTEN.iter().enumerate() {
            let n = u8::try_from(i).expect("28 satır") + 1;
            assert_eq!(row[0], NAMES28[i], "{n}");
            let got = vedha_targets(n).unwrap_or_else(|| panic!("{} ({n})", row[0]));
            let written = [
                NAMES28[usize::from(got.front) - 1].to_owned(),
                NAMES28[usize::from(got.right.nakshatra) - 1].to_owned(),
                path(&got.right.path),
                NAMES28[usize::from(got.left.nakshatra) - 1].to_owned(),
                path(&got.left.path),
            ];
            assert_eq!(written, row[1..], "{} ({n})", row[0]);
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
    fn every_nakshatra_has_two_side_targets_and_the_sides_are_mutual() {
        let mut empty_paths = Vec::new();
        for n in 1..=28u8 {
            let t = vedha_targets(n).expect("hedef");
            // A'nın sağı B ise B'nin solu A'dır: köşegen iki ucundan da aynı çizgidir.
            let right = vedha_targets(t.right.nakshatra).expect("hedef");
            assert_eq!(right.left.nakshatra, n, "{n} sağ");
            let left = vedha_targets(t.left.nakshatra).expect("hedef");
            assert_eq!(left.right.nakshatra, n, "{n} sol");
            for (dir, side) in [("sağ", &t.right), ("sol", &t.left)] {
                assert_ne!(side.nakshatra, n, "{n} {dir}");
                // Yol yalnızca iç hücrelerden geçer ve köşegen boyunca adım adım yürür.
                let mut previous = sbc_cell_of_nakshatra(n).expect("hücre");
                for cell in &side.path {
                    assert!(
                        !matches!(sbc_content(*cell).expect("hücre"), SbcContent::Nakshatra(_)),
                        "{n} {dir}"
                    );
                    assert_eq!(previous.row.abs_diff(cell.row), 1, "{n} {dir}");
                    assert_eq!(previous.col.abs_diff(cell.col), 1, "{n} {dir}");
                    previous = *cell;
                }
                if side.path.is_empty() {
                    empty_paths.push((n, dir));
                }
            }
        }
        // Kenarın ucundaki sekiz nakshatrada köşegen tek adımdır: komşu nakshatraya varır ve
        // hiç iç hücreden geçmez. Yan hedef yine de düşmez.
        let mut want = [
            (no("Bharani"), "sol"),
            (no("Krittika"), "sağ"),
            (no("Ashlesha"), "sol"),
            (no("Magha"), "sağ"),
            (no("Vishakha"), "sol"),
            (no("Anuradha"), "sağ"),
            (no("Shravana"), "sol"),
            (no("Dhanishta"), "sağ"),
        ];
        empty_paths.sort_unstable_by_key(|(n, _)| *n);
        want.sort_unstable_by_key(|(n, _)| *n);
        assert_eq!(empty_paths, want.to_vec());
    }

    #[test]
    fn every_graha_gives_three_vedhas_in_the_order_front_right_left() {
        // Rohini (4) doğu kenarındadır; karşısı Abhijit (22). Sağ köşegeni ikinci kuşağın "u"
        // ünlüsünden geçip Ashwini'ye (1) varır; sol köşegeni dört iç hücreden geçip Swati'ye
        // (15) varır.
        let hits = vedha_of(no("Rohini"));
        assert_eq!(hits.len(), 3);
        assert_eq!(
            hits[0],
            VedhaHit {
                direction: VedhaDirection::Front,
                nakshatra: no("Abhijit"),
                path: Vec::new(),
            }
        );
        assert_eq!(
            hits[1],
            VedhaHit {
                direction: VedhaDirection::Right,
                nakshatra: no("Ashwini"),
                path: vec![SbcCellRef { row: 2, col: 2 }],
            }
        );
        assert_eq!(hits[2].direction, VedhaDirection::Left);
        assert_eq!(hits[2].nakshatra, no("Swati"));
        assert_eq!(
            hits[2]
                .path
                .iter()
                .map(|c| code(sbc_content(*c).expect("hücre")))
                .collect::<Vec<String>>(),
            ["H:va", "R:Gemini", "U:au", "R:Virgo", "H:ra"]
        );
        // Hareket yönü vuruşları değiştirmez: her nakshatra üç vuruş verir, sıra karşı, sağ,
        // soldur ve karşı vuruşun yolu boştur.
        for n in 1..=28u8 {
            let hits = vedha_of(n);
            assert_eq!(hits.len(), 3, "{n}");
            let directions: Vec<VedhaDirection> = hits.iter().map(|h| h.direction).collect();
            assert_eq!(
                directions,
                [
                    VedhaDirection::Front,
                    VedhaDirection::Right,
                    VedhaDirection::Left
                ],
                "{n}"
            );
            assert!(hits[0].path.is_empty(), "{n}");
            let targets = vedha_targets(n).expect("hedef");
            assert_eq!(hits[1].path, targets.right.path, "{n}");
            assert_eq!(hits[2].path, targets.left.path, "{n}");
        }
    }

    #[test]
    fn out_of_range_nakshatras_have_no_side_and_no_targets() {
        for n in [0u8, 29, 30, 255] {
            assert_eq!(sbc_side(n), None, "{n}");
            assert_eq!(vedha_targets(n), None, "{n}");
            assert!(vedha_of(n).is_empty(), "{n}");
        }
    }
}
