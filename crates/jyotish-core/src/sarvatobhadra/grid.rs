//! Sarvatobhadra ızgarası: 9 × 9 = 81 hücre (yol haritası §4.15 (a), (d)).
//!
//! Satır 1 üstte doğu, sütun 9 sağda güney, satır 9 altta batı, sütun 1 solda kuzeydir. Hücreler
//! iç içe dört halka ile ortadan oluşur: 32 (28 nakshatra + 4 ara yön), 24 (12 burç ile 7 vara ve
//! 5 tithi grubu dönüşümlü), 16 ünlü, 8 ses sınıfı, 1 orta. Dış halka Krittika'dan saat yönünde
//! yürür.
//!
//! Tablo sabittir ve elle yazılmıştır; halka kuralı ve hücre sayımı testte yaşar (ikinci yazım).
//! Hücrelerin tamamı sahibin basılı kaynak onayını bekler (Y4):
//! `tests/golden/modules/sarvatobhadra/REVIEW.md`. Harfler üç dilde aynı yazılır (K11): burada
//! Latin harfli IAST yazımı durur, arayüz bunu çevirmez.

use serde::{Deserialize, Serialize};

use crate::muhurta::TithiGroup;
use crate::panchang::Vara;
use crate::zodiac::Sign;

/// Izgaranın dört köşesindeki ara yönler.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub enum SbcCorner {
    /// Kuzeydoğu, sol üst.
    Ishana,
    /// Güneydoğu, sağ üst.
    Agni,
    /// Güneybatı, sağ alt.
    Nairrita,
    /// Kuzeybatı, sol alt.
    Vayu,
}

/// Sekiz ses sınıfı (varga); adı başındaki harften gelir.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub enum SbcSoundClass {
    /// On altı ünlü.
    AVarga,
    KaVarga,
    CaVarga,
    /// Damak ardı (ṭa) dizisi.
    TtaVarga,
    /// Diş (ta) dizisi.
    TaVarga,
    PaVarga,
    YaVarga,
    ShaVarga,
}

impl SbcSoundClass {
    /// Dördüncü halkanın saat yönündeki sırası.
    pub const ALL: [SbcSoundClass; 8] = [
        SbcSoundClass::AVarga,
        SbcSoundClass::KaVarga,
        SbcSoundClass::CaVarga,
        SbcSoundClass::TtaVarga,
        SbcSoundClass::TaVarga,
        SbcSoundClass::PaVarga,
        SbcSoundClass::YaVarga,
        SbcSoundClass::ShaVarga,
    ];

    /// Sınıfın başındaki harf (IAST).
    pub fn head(self) -> &'static str {
        self.letters()[0]
    }

    /// Sınıfın harfleri (IAST), klasik sırada.
    pub fn letters(self) -> &'static [&'static str] {
        match self {
            SbcSoundClass::AVarga => &SBC_VOWELS,
            SbcSoundClass::KaVarga => &["ka", "kha", "ga", "gha", "ṅa"],
            SbcSoundClass::CaVarga => &["ca", "cha", "ja", "jha", "ña"],
            SbcSoundClass::TtaVarga => &["ṭa", "ṭha", "ḍa", "ḍha", "ṇa"],
            SbcSoundClass::TaVarga => &["ta", "tha", "da", "dha", "na"],
            SbcSoundClass::PaVarga => &["pa", "pha", "ba", "bha", "ma"],
            SbcSoundClass::YaVarga => &["ya", "ra", "la", "va"],
            SbcSoundClass::ShaVarga => &["śa", "ṣa", "sa", "ha"],
        }
    }
}

/// Bir hücrenin içeriği.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(tag = "kind", content = "value", rename_all = "camelCase")]
pub enum SbcContent {
    /// 28'li bölümün numarası, 1..=28.
    Nakshatra(u8),
    Rasi(Sign),
    Vara(Vara),
    Tithi(TithiGroup),
    /// Ünlünün `SBC_VOWELS` içindeki sırası, 0..=15.
    Vowel(u8),
    SoundClass(SbcSoundClass),
    Direction(SbcCorner),
    Center,
}

/// Izgara hücresinin yeri; satır ve sütun 1'den başlar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct SbcCellRef {
    pub row: u8,
    pub col: u8,
}

/// On altı ünlü, üçüncü halkanın saat yönündeki sırası.
pub const SBC_VOWELS: [&str; 16] = [
    "a", "ā", "i", "ī", "u", "ū", "ṛ", "ṝ", "ḷ", "ḹ", "e", "ai", "o", "au", "aṃ", "aḥ",
];

const fn vowel(i: u8) -> SbcContent {
    SbcContent::Vowel(i)
}

const fn sound(i: usize) -> SbcContent {
    SbcContent::SoundClass(SbcSoundClass::ALL[i])
}

/// Izgaranın 81 hücresi; `[satır][sütun]`, ikisi de 0'dan sayar.
pub const SARVATOBHADRA_GRID: [[SbcContent; 9]; 9] = {
    use SbcContent::{Center, Direction, Nakshatra, Rasi, Tithi};
    [
        [
            Direction(SbcCorner::Ishana),
            Nakshatra(3),
            Nakshatra(4),
            Nakshatra(5),
            Nakshatra(6),
            Nakshatra(7),
            Nakshatra(8),
            Nakshatra(9),
            Direction(SbcCorner::Agni),
        ],
        [
            Nakshatra(2),
            Rasi(Sign::Aries),
            SbcContent::Vara(Vara::Sunday),
            Rasi(Sign::Taurus),
            SbcContent::Vara(Vara::Monday),
            Rasi(Sign::Gemini),
            SbcContent::Vara(Vara::Tuesday),
            Rasi(Sign::Cancer),
            Nakshatra(10),
        ],
        [
            Nakshatra(1),
            Tithi(TithiGroup::Purna),
            vowel(0),
            vowel(1),
            vowel(2),
            vowel(3),
            vowel(4),
            SbcContent::Vara(Vara::Wednesday),
            Nakshatra(11),
        ],
        [
            Nakshatra(28),
            Rasi(Sign::Pisces),
            vowel(15),
            sound(0),
            sound(1),
            sound(2),
            vowel(5),
            Rasi(Sign::Leo),
            Nakshatra(12),
        ],
        [
            Nakshatra(27),
            Tithi(TithiGroup::Rikta),
            vowel(14),
            sound(7),
            Center,
            sound(3),
            vowel(6),
            SbcContent::Vara(Vara::Thursday),
            Nakshatra(13),
        ],
        [
            Nakshatra(26),
            Rasi(Sign::Aquarius),
            vowel(13),
            sound(6),
            sound(5),
            sound(4),
            vowel(7),
            Rasi(Sign::Virgo),
            Nakshatra(14),
        ],
        [
            Nakshatra(25),
            Tithi(TithiGroup::Jaya),
            vowel(12),
            vowel(11),
            vowel(10),
            vowel(9),
            vowel(8),
            SbcContent::Vara(Vara::Friday),
            Nakshatra(15),
        ],
        [
            Nakshatra(24),
            Rasi(Sign::Capricorn),
            Tithi(TithiGroup::Bhadra),
            Rasi(Sign::Sagittarius),
            Tithi(TithiGroup::Nanda),
            Rasi(Sign::Scorpio),
            SbcContent::Vara(Vara::Saturday),
            Rasi(Sign::Libra),
            Nakshatra(16),
        ],
        [
            Direction(SbcCorner::Vayu),
            Nakshatra(23),
            Nakshatra(22),
            Nakshatra(21),
            Nakshatra(20),
            Nakshatra(19),
            Nakshatra(18),
            Nakshatra(17),
            Direction(SbcCorner::Nairrita),
        ],
    ]
};

/// Hücrenin içeriği; satır ve sütun 1..=9 dışındaysa `None`.
pub fn sbc_content(cell: SbcCellRef) -> Option<&'static SbcContent> {
    if !(1..=9).contains(&cell.row) || !(1..=9).contains(&cell.col) {
        return None;
    }
    Some(&SARVATOBHADRA_GRID[usize::from(cell.row) - 1][usize::from(cell.col) - 1])
}

/// 28'li nakshatranın dış halkadaki hücresi; `n` 1..=28 dışındaysa `None`.
pub fn sbc_cell_of_nakshatra(n: u8) -> Option<SbcCellRef> {
    if !(1..=28).contains(&n) {
        return None;
    }
    SARVATOBHADRA_GRID.iter().enumerate().find_map(|(row, r)| {
        r.iter()
            .position(|c| *c == SbcContent::Nakshatra(n))
            .map(|col| SbcCellRef {
                row: u8::try_from(row).unwrap_or(0) + 1,
                col: u8::try_from(col).unwrap_or(0) + 1,
            })
    })
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::muhurta::TithiGroup;
    use crate::panchang::Vara;
    use crate::zodiac::Sign;

    /// 28'li sırada nakshatra adları (yalnızca testlerin el listeleri için).
    pub(crate) const NAMES28: [&str; 28] = [
        "Ashwini",
        "Bharani",
        "Krittika",
        "Rohini",
        "Mrigashira",
        "Ardra",
        "Punarvasu",
        "Pushya",
        "Ashlesha",
        "Magha",
        "Purva Phalguni",
        "Uttara Phalguni",
        "Hasta",
        "Chitra",
        "Swati",
        "Vishakha",
        "Anuradha",
        "Jyeshtha",
        "Mula",
        "Purva Ashadha",
        "Uttara Ashadha",
        "Abhijit",
        "Shravana",
        "Dhanishta",
        "Shatabhisha",
        "Purva Bhadrapada",
        "Uttara Bhadrapada",
        "Revati",
    ];

    /// Tablo 2'nin elle yazımı: satır 1 üstte (doğu), sütun 1 solda (kuzey).
    const HAND_WRITTEN: [[&str; 9]; 9] = [
        [
            "K:Ishana",
            "Krittika",
            "Rohini",
            "Mrigashira",
            "Ardra",
            "Punarvasu",
            "Pushya",
            "Ashlesha",
            "K:Agni",
        ],
        [
            "Bharani",
            "R:Aries",
            "V:Sunday",
            "R:Taurus",
            "V:Monday",
            "R:Gemini",
            "V:Tuesday",
            "R:Cancer",
            "Magha",
        ],
        [
            "Ashwini",
            "T:Purna",
            "U:a",
            "U:ā",
            "U:i",
            "U:ī",
            "U:u",
            "V:Wednesday",
            "Purva Phalguni",
        ],
        [
            "Revati",
            "R:Pisces",
            "U:aḥ",
            "S:a",
            "S:ka",
            "S:ca",
            "U:ū",
            "R:Leo",
            "Uttara Phalguni",
        ],
        [
            "Uttara Bhadrapada",
            "T:Rikta",
            "U:aṃ",
            "S:śa",
            ".",
            "S:ṭa",
            "U:ṛ",
            "V:Thursday",
            "Hasta",
        ],
        [
            "Purva Bhadrapada",
            "R:Aquarius",
            "U:au",
            "S:ya",
            "S:pa",
            "S:ta",
            "U:ṝ",
            "R:Virgo",
            "Chitra",
        ],
        [
            "Shatabhisha",
            "T:Jaya",
            "U:o",
            "U:ai",
            "U:e",
            "U:ḹ",
            "U:ḷ",
            "V:Friday",
            "Swati",
        ],
        [
            "Dhanishta",
            "R:Capricorn",
            "T:Bhadra",
            "R:Sagittarius",
            "T:Nanda",
            "R:Scorpio",
            "V:Saturday",
            "R:Libra",
            "Vishakha",
        ],
        [
            "K:Vayu",
            "Shravana",
            "Abhijit",
            "Uttara Ashadha",
            "Purva Ashadha",
            "Mula",
            "Jyeshtha",
            "Anuradha",
            "K:Nairrita",
        ],
    ];

    fn code(content: &SbcContent) -> String {
        match content {
            SbcContent::Nakshatra(n) => NAMES28[usize::from(*n) - 1].to_string(),
            SbcContent::Rasi(s) => format!("R:{s:?}"),
            SbcContent::Vara(v) => format!("V:{v:?}"),
            SbcContent::Tithi(t) => format!("T:{t:?}"),
            SbcContent::Vowel(i) => format!("U:{}", SBC_VOWELS[usize::from(*i)]),
            SbcContent::SoundClass(c) => format!("S:{}", c.head()),
            SbcContent::Direction(d) => format!("K:{d:?}"),
            SbcContent::Center => ".".to_string(),
        }
    }

    /// k. halkanın (1 dıştan) hücreleri, sol üst köşeden saat yönünde.
    fn ring_cells(k: u8) -> Vec<SbcCellRef> {
        let lo = k;
        let hi = 10 - k;
        if lo == hi {
            return vec![SbcCellRef { row: lo, col: lo }];
        }
        let mut out = Vec::new();
        for col in lo..=hi {
            out.push(SbcCellRef { row: lo, col });
        }
        for row in (lo + 1)..hi {
            out.push(SbcCellRef { row, col: hi });
        }
        for col in (lo..=hi).rev() {
            out.push(SbcCellRef { row: hi, col });
        }
        for row in ((lo + 1)..hi).rev() {
            out.push(SbcCellRef { row, col: lo });
        }
        out
    }

    fn at(cell: SbcCellRef) -> &'static SbcContent {
        &SARVATOBHADRA_GRID[usize::from(cell.row) - 1][usize::from(cell.col) - 1]
    }

    #[test]
    fn the_grid_has_eighty_one_cells_filled_exactly_once() {
        let all: Vec<&SbcContent> = SARVATOBHADRA_GRID.iter().flatten().collect();
        assert_eq!(all.len(), 81);
        let count = |f: &dyn Fn(&SbcContent) -> bool| all.iter().filter(|c| f(c)).count();
        // 28 + 12 + 7 + 5 + 16 + 8 + 4 + 1 = 81.
        assert_eq!(count(&|c| matches!(c, SbcContent::Nakshatra(_))), 28);
        assert_eq!(count(&|c| matches!(c, SbcContent::Rasi(_))), 12);
        assert_eq!(count(&|c| matches!(c, SbcContent::Vara(_))), 7);
        assert_eq!(count(&|c| matches!(c, SbcContent::Tithi(_))), 5);
        assert_eq!(count(&|c| matches!(c, SbcContent::Vowel(_))), 16);
        assert_eq!(count(&|c| matches!(c, SbcContent::SoundClass(_))), 8);
        assert_eq!(count(&|c| matches!(c, SbcContent::Direction(_))), 4);
        assert_eq!(count(&|c| matches!(c, SbcContent::Center)), 1);
        // Her değer tam bir kez.
        for n in 1..=28u8 {
            assert_eq!(count(&|c| *c == SbcContent::Nakshatra(n)), 1, "{n}");
        }
        for s in Sign::ALL {
            assert_eq!(count(&|c| *c == SbcContent::Rasi(s)), 1, "{s:?}");
        }
        for v in Vara::ALL {
            assert_eq!(count(&|c| *c == SbcContent::Vara(v)), 1, "{v:?}");
        }
        for t in TithiGroup::ALL {
            assert_eq!(count(&|c| *c == SbcContent::Tithi(t)), 1, "{t:?}");
        }
        for i in 0..16u8 {
            assert_eq!(count(&|c| *c == SbcContent::Vowel(i)), 1, "{i}");
        }
        for s in SbcSoundClass::ALL {
            assert_eq!(
                count(&|c| *c == SbcContent::SoundClass(s)),
                1,
                "{}",
                s.head()
            );
        }
        // Ses sınıflarının harfleri: on altı ünlü + otuz üç ünsüz, yinelemesiz.
        let letters: Vec<&str> = SbcSoundClass::ALL
            .iter()
            .flat_map(|c| c.letters().iter().copied())
            .collect();
        assert_eq!(letters.len(), 16 + 33);
        let mut sorted = letters.clone();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(sorted.len(), letters.len());
    }

    #[test]
    fn the_grid_matches_its_second_writing() {
        for row in 0..9 {
            for col in 0..9 {
                assert_eq!(
                    code(&SARVATOBHADRA_GRID[row][col]),
                    HAND_WRITTEN[row][col],
                    "({}, {})",
                    row + 1,
                    col + 1
                );
            }
        }
    }

    #[test]
    fn the_outer_ring_runs_clockwise_from_krittika_and_leaves_the_corners_to_the_directions() {
        let ring = ring_cells(1);
        assert_eq!(ring.len(), 32);
        // Köşeler saat yönünde: Ishana (kuzeydoğu), Agni (güneydoğu), Nairrita (güneybatı),
        // Vayu (kuzeybatı); doğu yukarı, güney sağ.
        let corners = [
            (SbcCellRef { row: 1, col: 1 }, SbcCorner::Ishana),
            (SbcCellRef { row: 1, col: 9 }, SbcCorner::Agni),
            (SbcCellRef { row: 9, col: 9 }, SbcCorner::Nairrita),
            (SbcCellRef { row: 9, col: 1 }, SbcCorner::Vayu),
        ];
        for (cell, dir) in corners {
            assert_eq!(*at(cell), SbcContent::Direction(dir), "{cell:?}");
        }
        // Köşesiz yirmi sekiz hücre saat yönünde Krittika'dan (3) başlayıp Bharani'de (2) biter.
        let order: Vec<u8> = ring
            .iter()
            .filter_map(|c| match at(*c) {
                SbcContent::Nakshatra(n) => Some(*n),
                _ => None,
            })
            .collect();
        let want: Vec<u8> = (3..=28).chain(1..=2).collect();
        assert_eq!(order, want);
    }

    #[test]
    fn the_inner_rings_hold_the_signs_the_vowels_and_the_sound_classes_in_order() {
        // İkinci halka: burç ile (vara, sonra tithi grubu) birbirini izler; 24 hücre.
        let ring2 = ring_cells(2);
        assert_eq!(ring2.len(), 24);
        let codes: Vec<String> = ring2.iter().map(|c| code(at(*c))).collect();
        for (i, c) in codes.iter().enumerate() {
            if i % 2 == 0 {
                assert!(c.starts_with("R:"), "{i}: {c}");
            } else {
                assert!(c.starts_with("V:") || c.starts_with("T:"), "{i}: {c}");
            }
        }
        let signs: Vec<String> = codes
            .iter()
            .filter(|c| c.starts_with("R:"))
            .cloned()
            .collect();
        let want_signs: Vec<String> = Sign::ALL.iter().map(|s| format!("R:{s:?}")).collect();
        assert_eq!(signs, want_signs);
        let others: Vec<String> = codes
            .iter()
            .filter(|c| !c.starts_with("R:"))
            .cloned()
            .collect();
        let want_others: Vec<String> = Vara::ALL
            .iter()
            .map(|v| format!("V:{v:?}"))
            .chain(TithiGroup::ALL.iter().map(|t| format!("T:{t:?}")))
            .collect();
        assert_eq!(others, want_others);
        // Dört hareketli burç (Koç, Yengeç, Terazi, Oğlak) ikinci halkanın köşelerindedir.
        for cell in [(2, 2), (2, 8), (8, 8), (8, 2)] {
            let content = at(SbcCellRef {
                row: cell.0,
                col: cell.1,
            });
            let SbcContent::Rasi(sign) = content else {
                panic!("{cell:?}: {content:?}")
            };
            assert_eq!(sign.index() % 3, 0, "{sign:?}");
        }
        // Üçüncü halka on altı ünlü, dördüncü halka sekiz ses sınıfı, orta boş.
        let ring3: Vec<String> = ring_cells(3).iter().map(|c| code(at(*c))).collect();
        let want3: Vec<String> = SBC_VOWELS.iter().map(|v| format!("U:{v}")).collect();
        assert_eq!(ring3, want3);
        let ring4: Vec<String> = ring_cells(4).iter().map(|c| code(at(*c))).collect();
        let want4: Vec<String> = SbcSoundClass::ALL
            .iter()
            .map(|c| format!("S:{}", c.head()))
            .collect();
        assert_eq!(ring4, want4);
        assert_eq!(ring_cells(5).len(), 1);
        assert_eq!(*at(SbcCellRef { row: 5, col: 5 }), SbcContent::Center);
    }

    #[test]
    fn every_nakshatra_has_a_cell_and_every_cell_knows_its_content() {
        for n in 1..=28u8 {
            let cell = sbc_cell_of_nakshatra(n).unwrap_or_else(|| panic!("{n}"));
            assert_eq!(sbc_content(cell), Some(&SbcContent::Nakshatra(n)));
        }
        assert_eq!(sbc_cell_of_nakshatra(0), None);
        assert_eq!(sbc_cell_of_nakshatra(29), None);
        assert_eq!(sbc_cell_of_nakshatra(255), None);
        for row in 1..=9u8 {
            for col in 1..=9u8 {
                assert!(
                    sbc_content(SbcCellRef { row, col }).is_some(),
                    "{row} {col}"
                );
            }
        }
        for cell in [(0, 1), (1, 0), (10, 1), (1, 10), (0, 0)] {
            assert_eq!(
                sbc_content(SbcCellRef {
                    row: cell.0,
                    col: cell.1
                }),
                None,
                "{cell:?}"
            );
        }
    }
}
