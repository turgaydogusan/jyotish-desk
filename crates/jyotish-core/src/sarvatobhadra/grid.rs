//! Sarvatobhadra ızgarası: 9 × 9 = 81 hücre (yol haritası §4.15 (a), (d)).
//!
//! Satır 1 üstte doğu, sütun 9 sağda güney, satır 9 altta batı, sütun 1 solda kuzeydir. Hücreler
//! iç içe dört kuşak ile ortadan oluşur. Her kuşağın dört köşesinde bir ünlü durur (hepsi birlikte
//! on altı ünlü); kenarlarında dıştan içe 28 nakshatra, 20 ad harfi (ünsüz), 12 burç ve dört tithi
//! grubu yürür; ortada beşinci tithi grubu (Purna) durur: 28 + 16 + 20 + 12 + 5 = 81. Her kuşak
//! kendi kuzeydoğu köşesinden saat yönünde yürür; dış kuşağın nakshatraları Krittika'dan başlar.
//! Tithi grubu hücresi günlerini de taşır (`sbc_tithi_days`).
//!
//! Tablo sabittir ve elle yazılmıştır; kuşak kuralı ve hücre sayımı testte yaşar (ikinci yazım).
//! Yerleşim sahibin yetki verdiği oturumun kararıdır (grid v2) ve basılı kaynakla denetlenmedi
//! (Y4): `tests/golden/modules/sarvatobhadra/REVIEW.md`. Harfler üç dilde aynı yazılır (K11):
//! burada Latin harfli IAST yazımı durur, arayüz bunu çevirmez.

use serde::{Deserialize, Serialize};

use crate::muhurta::TithiGroup;
use crate::panchang::Vara;
use crate::zodiac::Sign;

/// Kuşak köşelerindeki ara yönler; köşe hücresi bir ünlü taşır, yön adı hücrenin ikinci
/// bilgisidir (`sbc_corner`).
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

impl SbcCorner {
    /// Kuşağın köşeleri saat yönünde: kuzeydoğudan başlar.
    pub const ALL: [SbcCorner; 4] = [
        SbcCorner::Ishana,
        SbcCorner::Agni,
        SbcCorner::Nairrita,
        SbcCorner::Vayu,
    ];
}

/// Bir hücrenin içeriği.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(tag = "kind", content = "value", rename_all = "camelCase")]
pub enum SbcContent {
    /// 28'li bölümün numarası, 1..=28.
    Nakshatra(u8),
    Rasi(Sign),
    /// Tithi grubu; hücrenin günleri `sbc_tithi_days`tedir.
    Tithi(TithiGroup),
    /// Ünlünün `SBC_VOWELS` içindeki sırası, 0..=15.
    Vowel(u8),
    /// Ad harfinin (ünsüz) `SBC_CONSONANTS` içindeki sırası, 0..=19.
    Consonant(u8),
}

/// Izgara hücresinin yeri; satır ve sütun 1'den başlar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct SbcCellRef {
    pub row: u8,
    pub col: u8,
}

/// On altı ünlü: 0–3 birinci kuşağın, 4–7 ikincinin, 8–11 üçüncünün, 12–15 dördüncünün
/// köşeleridir; her dördü kuzeydoğudan saat yönünde.
pub const SBC_VOWELS: [&str; 16] = [
    "a", "ā", "i", "ī", "u", "ū", "ṛ", "ṝ", "ḷ", "ḹ", "e", "ai", "o", "au", "aṃ", "aḥ",
];

/// Yirmi ad harfi (ünsüz), ikinci kuşağın doğu kenarından saat yönünde.
pub const SBC_CONSONANTS: [&str; 20] = [
    "a", "va", "ka", "ha", "ḍa", "ma", "ṭa", "pa", "ra", "ta", "na", "ya", "bha", "ja", "kha",
    "ga", "sa", "da", "ca", "la",
];

/// Tithi grubunun günleri; yedi vara beş gruba bölünür.
pub fn sbc_tithi_days(group: TithiGroup) -> &'static [Vara] {
    match group {
        TithiGroup::Nanda => &[Vara::Sunday, Vara::Tuesday],
        TithiGroup::Bhadra => &[Vara::Monday, Vara::Wednesday],
        TithiGroup::Jaya => &[Vara::Thursday],
        TithiGroup::Rikta => &[Vara::Friday],
        TithiGroup::Purna => &[Vara::Saturday],
    }
}

const fn vowel(i: u8) -> SbcContent {
    SbcContent::Vowel(i)
}

const fn consonant(i: u8) -> SbcContent {
    SbcContent::Consonant(i)
}

/// Izgaranın 81 hücresi; `[satır][sütun]`, ikisi de 0'dan sayar.
pub const SARVATOBHADRA_GRID: [[SbcContent; 9]; 9] = {
    use SbcContent::{Nakshatra, Rasi, Tithi};
    [
        [
            vowel(0),
            Nakshatra(3),
            Nakshatra(4),
            Nakshatra(5),
            Nakshatra(6),
            Nakshatra(7),
            Nakshatra(8),
            Nakshatra(9),
            vowel(1),
        ],
        [
            Nakshatra(2),
            vowel(4),
            consonant(0),
            consonant(1),
            consonant(2),
            consonant(3),
            consonant(4),
            vowel(5),
            Nakshatra(10),
        ],
        [
            Nakshatra(1),
            consonant(19),
            vowel(8),
            Rasi(Sign::Taurus),
            Rasi(Sign::Gemini),
            Rasi(Sign::Cancer),
            vowel(9),
            consonant(5),
            Nakshatra(11),
        ],
        [
            Nakshatra(28),
            consonant(18),
            Rasi(Sign::Aries),
            vowel(12),
            Tithi(TithiGroup::Nanda),
            vowel(13),
            Rasi(Sign::Leo),
            consonant(6),
            Nakshatra(12),
        ],
        [
            Nakshatra(27),
            consonant(17),
            Rasi(Sign::Pisces),
            Tithi(TithiGroup::Rikta),
            Tithi(TithiGroup::Purna),
            Tithi(TithiGroup::Bhadra),
            Rasi(Sign::Virgo),
            consonant(7),
            Nakshatra(13),
        ],
        [
            Nakshatra(26),
            consonant(16),
            Rasi(Sign::Aquarius),
            vowel(15),
            Tithi(TithiGroup::Jaya),
            vowel(14),
            Rasi(Sign::Libra),
            consonant(8),
            Nakshatra(14),
        ],
        [
            Nakshatra(25),
            consonant(15),
            vowel(11),
            Rasi(Sign::Capricorn),
            Rasi(Sign::Sagittarius),
            Rasi(Sign::Scorpio),
            vowel(10),
            consonant(9),
            Nakshatra(15),
        ],
        [
            Nakshatra(24),
            vowel(7),
            consonant(14),
            consonant(13),
            consonant(12),
            consonant(11),
            consonant(10),
            vowel(6),
            Nakshatra(16),
        ],
        [
            vowel(3),
            Nakshatra(23),
            Nakshatra(22),
            Nakshatra(21),
            Nakshatra(20),
            Nakshatra(19),
            Nakshatra(18),
            Nakshatra(17),
            vowel(2),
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

/// Hücre bir kuşağın köşesindeyse ara yönü; değilse (orta hücre de) `None`.
pub fn sbc_corner(cell: SbcCellRef) -> Option<SbcCorner> {
    if !(1..=9).contains(&cell.row) || !(1..=9).contains(&cell.col) {
        return None;
    }
    // Hücrenin kuşağı: kenara olan en kısa uzaklık, 1 dıştan sayar.
    let ring = |x: u8| x.min(10 - x);
    if ring(cell.row) != ring(cell.col) || ring(cell.row) == 5 {
        return None;
    }
    Some(match (cell.row < 5, cell.col < 5) {
        (true, true) => SbcCorner::Ishana,
        (true, false) => SbcCorner::Agni,
        (false, false) => SbcCorner::Nairrita,
        (false, true) => SbcCorner::Vayu,
    })
}

/// 28'li nakshatranın dış kuşaktaki hücresi; `n` 1..=28 dışındaysa `None`.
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

    /// Tablo 2'nin elle yazımı (REVIEW §2.9): satır 1 üstte (doğu), sütun 1 solda (kuzey).
    const HAND_WRITTEN: [[&str; 9]; 9] = [
        [
            "U:a",
            "Krittika",
            "Rohini",
            "Mrigashira",
            "Ardra",
            "Punarvasu",
            "Pushya",
            "Ashlesha",
            "U:ā",
        ],
        [
            "Bharani", "U:u", "H:a", "H:va", "H:ka", "H:ha", "H:ḍa", "U:ū", "Magha",
        ],
        [
            "Ashwini",
            "H:la",
            "U:ḷ",
            "R:Taurus",
            "R:Gemini",
            "R:Cancer",
            "U:ḹ",
            "H:ma",
            "Purva Phalguni",
        ],
        [
            "Revati",
            "H:ca",
            "R:Aries",
            "U:o",
            "T:Nanda",
            "U:au",
            "R:Leo",
            "H:ṭa",
            "Uttara Phalguni",
        ],
        [
            "Uttara Bhadrapada",
            "H:da",
            "R:Pisces",
            "T:Rikta",
            "T:Purna",
            "T:Bhadra",
            "R:Virgo",
            "H:pa",
            "Hasta",
        ],
        [
            "Purva Bhadrapada",
            "H:sa",
            "R:Aquarius",
            "U:aḥ",
            "T:Jaya",
            "U:aṃ",
            "R:Libra",
            "H:ra",
            "Chitra",
        ],
        [
            "Shatabhisha",
            "H:ga",
            "U:ai",
            "R:Capricorn",
            "R:Sagittarius",
            "R:Scorpio",
            "U:e",
            "H:ta",
            "Swati",
        ],
        [
            "Dhanishta",
            "U:ṝ",
            "H:kha",
            "H:ja",
            "H:bha",
            "H:ya",
            "H:na",
            "U:ṛ",
            "Vishakha",
        ],
        [
            "U:ī",
            "Shravana",
            "Abhijit",
            "Uttara Ashadha",
            "Purva Ashadha",
            "Mula",
            "Jyeshtha",
            "Anuradha",
            "U:i",
        ],
    ];

    pub(crate) fn code(content: &SbcContent) -> String {
        match content {
            SbcContent::Nakshatra(n) => NAMES28[usize::from(*n) - 1].to_string(),
            SbcContent::Rasi(s) => format!("R:{s:?}"),
            SbcContent::Tithi(t) => format!("T:{t:?}"),
            SbcContent::Vowel(i) => format!("U:{}", SBC_VOWELS[usize::from(*i)]),
            SbcContent::Consonant(i) => format!("H:{}", SBC_CONSONANTS[usize::from(*i)]),
        }
    }

    /// k. kuşağın (1 dıştan) hücreleri, sol üst köşeden saat yönünde.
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

    /// k. kuşağın dört köşesi, kuzeydoğudan saat yönünde.
    fn ring_corners(k: u8) -> [SbcCellRef; 4] {
        let (lo, hi) = (k, 10 - k);
        [
            SbcCellRef { row: lo, col: lo },
            SbcCellRef { row: lo, col: hi },
            SbcCellRef { row: hi, col: hi },
            SbcCellRef { row: hi, col: lo },
        ]
    }

    /// k. kuşağın köşesiz hücreleri, kuzeydoğu köşesinden sonra saat yönünde.
    fn ring_sides(k: u8) -> Vec<SbcCellRef> {
        let corners = ring_corners(k);
        ring_cells(k)
            .into_iter()
            .filter(|c| !corners.contains(c))
            .collect()
    }

    fn at(cell: SbcCellRef) -> &'static SbcContent {
        &SARVATOBHADRA_GRID[usize::from(cell.row) - 1][usize::from(cell.col) - 1]
    }

    #[test]
    fn the_grid_has_eighty_one_cells_filled_exactly_once() {
        let all: Vec<&SbcContent> = SARVATOBHADRA_GRID.iter().flatten().collect();
        assert_eq!(all.len(), 81);
        let count = |f: &dyn Fn(&SbcContent) -> bool| all.iter().filter(|c| f(c)).count();
        // 28 + 16 + 20 + 12 + 5 = 81.
        assert_eq!(count(&|c| matches!(c, SbcContent::Nakshatra(_))), 28);
        assert_eq!(count(&|c| matches!(c, SbcContent::Vowel(_))), 16);
        assert_eq!(count(&|c| matches!(c, SbcContent::Consonant(_))), 20);
        assert_eq!(count(&|c| matches!(c, SbcContent::Rasi(_))), 12);
        assert_eq!(count(&|c| matches!(c, SbcContent::Tithi(_))), 5);
        // Her değer tam bir kez.
        for n in 1..=28u8 {
            assert_eq!(count(&|c| *c == SbcContent::Nakshatra(n)), 1, "{n}");
        }
        for i in 0..16u8 {
            assert_eq!(count(&|c| *c == SbcContent::Vowel(i)), 1, "{i}");
        }
        for i in 0..20u8 {
            assert_eq!(count(&|c| *c == SbcContent::Consonant(i)), 1, "{i}");
        }
        for s in Sign::ALL {
            assert_eq!(count(&|c| *c == SbcContent::Rasi(s)), 1, "{s:?}");
        }
        for t in TithiGroup::ALL {
            assert_eq!(count(&|c| *c == SbcContent::Tithi(t)), 1, "{t:?}");
        }
        // Ünlüler ile ad harfleri kendi içlerinde yinelemesizdir; "a" ikisinde de vardır ve
        // ayrı hücrelerde durur (ünlü köşede, ad harfi ikinci kuşağın doğu kenarında).
        for letters in [&SBC_VOWELS[..], &SBC_CONSONANTS[..]] {
            let mut sorted = letters.to_vec();
            sorted.sort_unstable();
            sorted.dedup();
            assert_eq!(sorted.len(), letters.len());
        }
        // Beş tithi grubunun günleri yedi varayı tam bir kez verir.
        let days: Vec<Vara> = TithiGroup::ALL
            .iter()
            .flat_map(|t| sbc_tithi_days(*t).iter().copied())
            .collect();
        assert_eq!(days.len(), 7);
        for v in Vara::ALL {
            assert_eq!(days.iter().filter(|d| **d == v).count(), 1, "{v:?}");
        }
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
    fn the_outer_ring_runs_clockwise_from_krittika_and_leaves_the_corners_to_the_vowels() {
        assert_eq!(ring_cells(1).len(), 32);
        // Köşesiz yirmi sekiz hücre saat yönünde Krittika'dan (3) başlayıp Bharani'de (2) biter.
        let order: Vec<u8> = ring_sides(1)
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
    fn every_ring_corner_holds_its_vowel_and_knows_its_direction() {
        // Kuşak kuşak dört ünlü: 0–3 birinci, 4–7 ikinci, 8–11 üçüncü, 12–15 dördüncü kuşak;
        // her dördü Ishana, Agni, Nairrita, Vayu sırasında.
        for k in 1..=4u8 {
            for (i, cell) in ring_corners(k).into_iter().enumerate() {
                let order = u8::try_from(i).expect("dört köşe");
                assert_eq!(
                    *at(cell),
                    SbcContent::Vowel(4 * (k - 1) + order),
                    "{k}. kuşak {cell:?}"
                );
                assert_eq!(sbc_corner(cell), Some(SbcCorner::ALL[i]), "{cell:?}");
            }
            // Kenar hücreleri köşe değildir.
            for cell in ring_sides(k) {
                assert_eq!(sbc_corner(cell), None, "{cell:?}");
            }
        }
        assert_eq!(sbc_corner(SbcCellRef { row: 5, col: 5 }), None);
        assert_eq!(sbc_corner(SbcCellRef { row: 0, col: 0 }), None);
        assert_eq!(sbc_corner(SbcCellRef { row: 10, col: 10 }), None);
    }

    #[test]
    fn the_inner_rings_hold_the_consonants_the_signs_and_the_tithi_groups_in_order() {
        // İkinci kuşak: yirmi ad harfi, doğu kenarından (a va ka ha ḍa) saat yönünde.
        let ring2: Vec<String> = ring_sides(2).iter().map(|c| code(at(*c))).collect();
        let want2: Vec<String> = SBC_CONSONANTS.iter().map(|c| format!("H:{c}")).collect();
        assert_eq!(ring2, want2);
        // Üçüncü kuşak: on iki burç, her kenarda üç; doğu kenarı Boğa'dan başlar.
        let ring3: Vec<String> = ring_sides(3).iter().map(|c| code(at(*c))).collect();
        let want3: Vec<String> = Sign::ALL
            .iter()
            .cycle()
            .skip(1)
            .take(12)
            .map(|s| format!("R:{s:?}"))
            .collect();
        assert_eq!(ring3, want3);
        // Sabit burçlar kenarların başındadır: Boğa doğuda, Aslan güneyde, Akrep batıda,
        // Kova kuzeyde (hareketli burçlar köşede değil, kenarın ortasındadır).
        for (i, sign) in [Sign::Taurus, Sign::Leo, Sign::Scorpio, Sign::Aquarius]
            .into_iter()
            .enumerate()
        {
            assert_eq!(ring3[3 * i], format!("R:{sign:?}"), "{sign:?}");
        }
        // Dördüncü kuşak: Nanda doğu, Bhadra güney, Jaya batı, Rikta kuzey; orta Purna.
        let ring4: Vec<String> = ring_sides(4).iter().map(|c| code(at(*c))).collect();
        let want4: Vec<String> = TithiGroup::ALL
            .iter()
            .take(4)
            .map(|t| format!("T:{t:?}"))
            .collect();
        assert_eq!(ring4, want4);
        assert_eq!(
            *at(SbcCellRef { row: 5, col: 5 }),
            SbcContent::Tithi(TithiGroup::Purna)
        );
        // Günler: Nanda Pazar ile Salı, Bhadra Pazartesi ile Çarşamba, Jaya Perşembe,
        // Rikta Cuma, Purna Cumartesi.
        assert_eq!(
            sbc_tithi_days(TithiGroup::Nanda),
            [Vara::Sunday, Vara::Tuesday]
        );
        assert_eq!(
            sbc_tithi_days(TithiGroup::Bhadra),
            [Vara::Monday, Vara::Wednesday]
        );
        assert_eq!(sbc_tithi_days(TithiGroup::Jaya), [Vara::Thursday]);
        assert_eq!(sbc_tithi_days(TithiGroup::Rikta), [Vara::Friday]);
        assert_eq!(sbc_tithi_days(TithiGroup::Purna), [Vara::Saturday]);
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
