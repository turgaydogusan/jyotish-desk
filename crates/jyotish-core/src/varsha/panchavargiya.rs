//! Panchavargiya bala (yol haritası §4.14, Plan 28): yıllık haritada yedi grahanın beş kalemlik
//! puanı. Kalemler ve en büyük puanları: kshetra (burç) 30, uccha (yücelme) 20, hadda 15,
//! drekkana 10, navamsha 5; toplam 80 üzerindendir ve dörde bölünerek 20 üzerinden yazılır.
//! Dört kalemde puan, dilimin lordunun grahaya durumundan okunur: kendi dilimi tam puan, dostun
//! dilimi dörtte üç, nötrün yarım, düşmanın çeyrek. Durum Tajika dostluğudur ve yıllık haritadaki
//! burç sayımından gelir (`tajika_relation`). Uccha puanı düşüş noktasından uzaklıkla doğrusal
//! büyür.
//!
//! Hadda tablosu, Tajika drekkana lordları ve kalem puanları bellekten aktarılmıştır ve sahibin
//! basılı kaynak onayını bekler (`tests/golden/modules/varsha/REVIEW.md`). Puan bir hüküm
//! değildir: modül yalnızca sayıyı ve dayandığı lordu döner. Boylamlar rasi çerçevesindedir (K5).

use serde::{Deserialize, Serialize};

use crate::dignity::{debilitation_point, sign_lord};
use crate::graha::Graha;
use crate::varga::{varga_position, Varga};
use crate::zodiac::{angular_distance, deg_in_sign, Sign};

use super::tajika::{tajika_relation, TajikaRelation, TAJIKA_GRAHAS};

use Graha::{Jupiter, Mars, Mercury, Moon, Saturn, Sun, Venus};

/// Hadda tablosu: burç başına beş dilim, her dilim (lord, bitiş derecesi). Dilim, önceki dilimin
/// bitişinden kendi bitişine dek sürer (bitiş dışarıda); son dilim 30°'de biter. Güneş'in ve
/// Ay'ın haddası yoktur.
pub const HADDA: [[(Graha, u8); 5]; 12] = [
    // Koç
    [
        (Jupiter, 6),
        (Venus, 12),
        (Mercury, 20),
        (Mars, 25),
        (Saturn, 30),
    ],
    // Boğa
    [
        (Venus, 8),
        (Mercury, 14),
        (Jupiter, 22),
        (Saturn, 27),
        (Mars, 30),
    ],
    // İkizler
    [
        (Mercury, 6),
        (Venus, 12),
        (Jupiter, 17),
        (Mars, 24),
        (Saturn, 30),
    ],
    // Yengeç
    [
        (Mars, 7),
        (Venus, 13),
        (Mercury, 19),
        (Jupiter, 26),
        (Saturn, 30),
    ],
    // Aslan
    [
        (Jupiter, 6),
        (Venus, 11),
        (Saturn, 18),
        (Mercury, 24),
        (Mars, 30),
    ],
    // Başak
    [
        (Mercury, 7),
        (Venus, 17),
        (Jupiter, 21),
        (Mars, 28),
        (Saturn, 30),
    ],
    // Terazi
    [
        (Saturn, 6),
        (Mercury, 14),
        (Jupiter, 21),
        (Venus, 28),
        (Mars, 30),
    ],
    // Akrep
    [
        (Mars, 7),
        (Venus, 11),
        (Mercury, 19),
        (Jupiter, 24),
        (Saturn, 30),
    ],
    // Yay
    [
        (Jupiter, 12),
        (Venus, 17),
        (Mercury, 21),
        (Mars, 26),
        (Saturn, 30),
    ],
    // Oğlak
    [
        (Mercury, 7),
        (Jupiter, 14),
        (Venus, 22),
        (Saturn, 26),
        (Mars, 30),
    ],
    // Kova
    [
        (Mercury, 7),
        (Venus, 13),
        (Jupiter, 20),
        (Mars, 25),
        (Saturn, 30),
    ],
    // Balık
    [
        (Venus, 12),
        (Jupiter, 16),
        (Mercury, 19),
        (Mars, 28),
        (Saturn, 30),
    ],
];

/// Burç içi `deg` derecesinin hadda lordu.
pub fn hadda_lord(sign: Sign, deg: f64) -> Graha {
    let row = &HADDA[sign.index()];
    row.iter()
        .find(|(_, end)| deg < f64::from(*end))
        .unwrap_or(&row[4])
        .0
}

/// Tajika drekkana lordları: burç başına üç on derecelik dilim. Otuz altı dilim Koç'un ilk
/// diliminden başlayarak Mars, Güneş, Venüs, Merkür, Ay, Satürn, Jüpiter sırasını yineler.
pub const TAJIKA_DREKKANA: [[Graha; 3]; 12] = [
    [Mars, Sun, Venus],
    [Mercury, Moon, Saturn],
    [Jupiter, Mars, Sun],
    [Venus, Mercury, Moon],
    [Saturn, Jupiter, Mars],
    [Sun, Venus, Mercury],
    [Moon, Saturn, Jupiter],
    [Mars, Sun, Venus],
    [Mercury, Moon, Saturn],
    [Jupiter, Mars, Sun],
    [Venus, Mercury, Moon],
    [Saturn, Jupiter, Mars],
];

/// Burç içi `deg` derecesinin Tajika drekkana lordu.
pub fn tajika_drekkana_lord(sign: Sign, deg: f64) -> Graha {
    TAJIKA_DREKKANA[sign.index()][((deg / 10.0) as usize).min(2)]
}

/// Kalemlerin en büyük puanı: kshetra, uccha, hadda, drekkana, navamsha.
pub const PANCHAVARGIYA_MAX: [f64; 5] = [30.0, 20.0, 15.0, 10.0, 5.0];

/// Toplamın (80) bölündüğü sayı: bala 20 üzerinden yazılır.
pub const PANCHAVARGIYA_DIVISOR: f64 = 4.0;

/// Dilimin lordunun grahaya durumu.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub enum PanchaStanding {
    /// Lord grahanın kendisidir.
    Own,
    Friend,
    Neutral,
    Enemy,
}

impl PanchaStanding {
    /// Kalemin en büyük puanından alınan pay: tam, dörtte üç, yarım, çeyrek.
    pub fn share(self) -> f64 {
        match self {
            Self::Own => 1.0,
            Self::Friend => 0.75,
            Self::Neutral => 0.5,
            Self::Enemy => 0.25,
        }
    }
}

/// Lorda bağlı bir kalem: dilimin lordu, grahaya durumu ve puanı.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct PanchaPart {
    pub lord: Graha,
    pub standing: PanchaStanding,
    pub points: f64,
}

/// Bir grahanın panchavargiya balası.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct PanchavargiyaBala {
    pub graha: Graha,
    /// Burç lordundan, en çok 30.
    pub kshetra: PanchaPart,
    /// Düşüş noktasından uzaklık ÷ 9, en çok 20.
    pub uccha: f64,
    /// Hadda lordundan, en çok 15.
    pub hadda: PanchaPart,
    /// Tajika drekkana lordundan, en çok 10.
    pub drekkana: PanchaPart,
    /// Navamsha burcunun lordundan, en çok 5.
    pub navamsha: PanchaPart,
    /// Beş kalemin toplamı, en çok 80.
    pub total: f64,
    /// `total ÷ 4`, en çok 20.
    pub bala: f64,
}

/// Uccha puanı: grahanın derin düşüş noktasından açısal uzaklığı (en çok 180°) ÷ 9. Derin
/// yücelmede 20, derin düşüşte 0. Düğümler için `None`.
pub fn uccha_points(graha: Graha, lon: f64) -> Option<f64> {
    let (sign, deg) = debilitation_point(graha)?;
    let fall = sign.index() as f64 * 30.0 + deg;
    Some(angular_distance(lon, fall) / 9.0)
}

/// Yedi grahanın panchavargiya balası; `lons`, `TAJIKA_GRAHAS` sırasında rasi çerçevesindeki
/// boylamlardır. Sonuç aynı sıradadır.
pub fn panchavargiya_bala(lons: &[f64; 7]) -> [PanchavargiyaBala; 7] {
    let signs = lons.map(Sign::of);
    std::array::from_fn(|i| {
        let graha = TAJIKA_GRAHAS[i];
        let deg = deg_in_sign(lons[i]);
        let part = |lord: Graha, max: f64| {
            let standing = if lord == graha {
                PanchaStanding::Own
            } else {
                match tajika_relation(signs[lord as usize].house_from(signs[i])) {
                    TajikaRelation::Friend => PanchaStanding::Friend,
                    TajikaRelation::Neutral => PanchaStanding::Neutral,
                    TajikaRelation::Enemy => PanchaStanding::Enemy,
                }
            };
            PanchaPart {
                lord,
                standing,
                points: max * standing.share(),
            }
        };
        let [k, _, h, d, n] = PANCHAVARGIYA_MAX;
        let kshetra = part(sign_lord(signs[i]), k);
        let uccha = uccha_points(graha, lons[i]).unwrap_or(0.0);
        let hadda = part(hadda_lord(signs[i], deg), h);
        let drekkana = part(tajika_drekkana_lord(signs[i], deg), d);
        let navamsha = part(sign_lord(varga_position(Varga::D9, lons[i]).0), n);
        let total = kshetra.points + uccha + hadda.points + drekkana.points + navamsha.points;
        PanchavargiyaBala {
            graha,
            kshetra,
            uccha,
            hadda,
            drekkana,
            navamsha,
            total,
            bala: total / PANCHAVARGIYA_DIVISOR,
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// İkinci yazım: hadda dilimlerinin genişlikleri (derece), tablodan ayrı yazılmıştır.
    const WIDTHS: [[u8; 5]; 12] = [
        [6, 6, 8, 5, 5],
        [8, 6, 8, 5, 3],
        [6, 6, 5, 7, 6],
        [7, 6, 6, 7, 4],
        [6, 5, 7, 6, 6],
        [7, 10, 4, 7, 2],
        [6, 8, 7, 7, 2],
        [7, 4, 8, 5, 6],
        [12, 5, 4, 5, 4],
        [7, 7, 8, 4, 4],
        [7, 6, 7, 5, 5],
        [12, 4, 3, 9, 2],
    ];

    #[test]
    fn the_hadda_table_fills_every_sign_with_the_five_lords() {
        let mut degrees = [0_u32; 9];
        for (s, row) in HADDA.iter().enumerate() {
            let mut from = 0;
            let mut lords = Vec::new();
            for (c, (lord, end)) in row.iter().enumerate() {
                assert!(*end > from, "sign {s} cell {c}: ends must grow");
                assert_eq!(end - from, WIDTHS[s][c], "sign {s} cell {c}: width");
                degrees[*lord as usize] += u32::from(end - from);
                lords.push(*lord);
                from = *end;
            }
            assert_eq!(from, 30, "sign {s}: the last cell ends at 30");
            // Her burçta beş lordun her biri bir kez; Güneş ve Ay yoktur.
            lords.sort();
            assert_eq!(lords, [Mars, Mercury, Jupiter, Venus, Saturn], "sign {s}");
        }
        // Lord başına toplam derece (Güneş … Satürn); zodyağın tamamı 360°'dir.
        assert_eq!(degrees[..7], [0, 0, 67, 76, 78, 83, 56]);
        assert_eq!(degrees.iter().sum::<u32>(), 360);
    }

    #[test]
    fn the_hadda_lord_is_read_with_the_end_outside() {
        // Koç: Jüpiter 0–6, Venüs 6–12, Merkür 12–20, Mars 20–25, Satürn 25–30.
        assert_eq!(hadda_lord(Sign::Aries, 0.0), Jupiter);
        assert_eq!(hadda_lord(Sign::Aries, 5.999), Jupiter);
        assert_eq!(hadda_lord(Sign::Aries, 6.0), Venus);
        assert_eq!(hadda_lord(Sign::Aries, 19.999), Mercury);
        assert_eq!(hadda_lord(Sign::Aries, 20.0), Mars);
        assert_eq!(hadda_lord(Sign::Aries, 25.0), Saturn);
        assert_eq!(hadda_lord(Sign::Aries, 29.999), Saturn);
        // Aslan 16°: Jüpiter 0–6, Venüs 6–11, Satürn 11–18.
        assert_eq!(hadda_lord(Sign::Leo, 16.0), Saturn);
        // Balık: Venüs 0–12, Jüpiter 12–16, Merkür 16–19, Mars 19–28, Satürn 28–30.
        assert_eq!(hadda_lord(Sign::Pisces, 27.0), Mars);
        assert_eq!(hadda_lord(Sign::Pisces, 28.0), Saturn);
        // Burç içi derece 30'dan küçüktür; taşan değer son dilime düşer.
        assert_eq!(hadda_lord(Sign::Taurus, 30.0), Mars);
    }

    #[test]
    fn the_tajika_drekkana_lords_repeat_one_order_of_seven() {
        // İkinci yazım: otuz altı dilim tek bir yedili sırayı yineler.
        let order = [Mars, Sun, Venus, Mercury, Moon, Saturn, Jupiter];
        for (s, row) in TAJIKA_DREKKANA.iter().enumerate() {
            for (d, lord) in row.iter().enumerate() {
                assert_eq!(*lord, order[(s * 3 + d) % 7], "sign {s} part {d}");
            }
        }
        assert_eq!(tajika_drekkana_lord(Sign::Aries, 0.0), Mars);
        assert_eq!(tajika_drekkana_lord(Sign::Aries, 9.999), Mars);
        assert_eq!(tajika_drekkana_lord(Sign::Aries, 10.0), Sun);
        assert_eq!(tajika_drekkana_lord(Sign::Aries, 20.0), Venus);
        assert_eq!(tajika_drekkana_lord(Sign::Leo, 16.0), Jupiter);
        assert_eq!(tajika_drekkana_lord(Sign::Pisces, 29.999), Mars);
        assert_eq!(tajika_drekkana_lord(Sign::Pisces, 30.0), Mars);
    }

    #[test]
    fn the_share_of_a_part_follows_the_standing_of_its_lord() {
        // Kalem × durum: tam, dörtte üç, yarım, çeyrek.
        let table: Vec<Vec<f64>> = [
            PanchaStanding::Own,
            PanchaStanding::Friend,
            PanchaStanding::Neutral,
            PanchaStanding::Enemy,
        ]
        .into_iter()
        .map(|s| [30.0, 15.0, 10.0, 5.0].map(|max| max * s.share()).to_vec())
        .collect();
        assert_eq!(
            table,
            [
                [30.0, 15.0, 10.0, 5.0],
                [22.5, 11.25, 7.5, 3.75],
                [15.0, 7.5, 5.0, 2.5],
                [7.5, 3.75, 2.5, 1.25],
            ]
        );
        assert_eq!(PANCHAVARGIYA_MAX.iter().sum::<f64>(), 80.0);
        assert_eq!(
            PANCHAVARGIYA_MAX.iter().sum::<f64>() / PANCHAVARGIYA_DIVISOR,
            20.0
        );
    }

    #[test]
    fn uccha_points_grow_from_the_fall_to_the_exaltation() {
        // Güneş: yücelme Koç 10°, düşüş Terazi 10° (190°).
        assert_eq!(uccha_points(Sun, 10.0), Some(20.0));
        assert_eq!(uccha_points(Sun, 190.0), Some(0.0));
        // Yengeç 10° (100°) ve Oğlak 10° (280°) düşüşten 90° uzaktadır: 10 puan.
        assert_eq!(uccha_points(Sun, 100.0), Some(10.0));
        assert_eq!(uccha_points(Sun, 280.0), Some(10.0));
        // Jüpiter: düşüş Oğlak 5° (275°); Aslan 16° (136°) 139° uzaktadır: 139 ÷ 9.
        assert!((uccha_points(Jupiter, 136.0).unwrap() - 139.0 / 9.0).abs() < 1e-12);
        // Her graha derin yücelmesinde 20 alır.
        for (graha, lon) in [
            (Moon, 33.0),
            (Mars, 298.0),
            (Mercury, 165.0),
            (Jupiter, 95.0),
            (Venus, 357.0),
            (Saturn, 200.0),
        ] {
            assert_eq!(uccha_points(graha, lon), Some(20.0), "{graha:?}");
        }
        assert_eq!(uccha_points(Graha::Rahu, 10.0), None);
    }

    #[test]
    fn the_bala_of_a_graha_is_the_sum_of_five_parts_over_four() {
        // Güneş Koç 10°, Ay Boğa 3°, Mars Akrep 5°, Merkür Koç 20°, Jüpiter Aslan 16°,
        // Venüs Balık 27°, Satürn Kova 10°.
        let lons = [10.0, 33.0, 215.0, 20.0, 136.0, 357.0, 310.0];
        let all = panchavargiya_bala(&lons);
        assert_eq!(all.map(|b| b.graha), TAJIKA_GRAHAS);
        // Jüpiter, Aslan 16°:
        //   kshetra: Aslan'ın lordu Güneş Koç'ta; Aslan'dan Koç 9. burç: dost → 22,5.
        //   uccha: düşüş Oğlak 5° (275°); 275 − 136 = 139° → 139 ÷ 9 = 15,4444.
        //   hadda: Aslan 11–18 Satürn; Satürn Kova'da, Aslan'dan 7. burç: düşman → 3,75.
        //   drekkana: Aslan'ın ikinci dilimi Jüpiter: kendi dilimi → 10.
        //   navamsha: Aslan 16° beşinci navamsha; Aslan sabit burçtur, sayım dokuzuncusu
        //     Koç'tan başlar: beşincisi Aslan; lordu Güneş: dost → 3,75.
        //   toplam 55,4444; bala 13,8611.
        let jupiter = all[4];
        assert_eq!(
            jupiter.kshetra,
            PanchaPart {
                lord: Sun,
                standing: PanchaStanding::Friend,
                points: 22.5
            }
        );
        assert_eq!(
            jupiter.hadda,
            PanchaPart {
                lord: Saturn,
                standing: PanchaStanding::Enemy,
                points: 3.75
            }
        );
        assert_eq!(
            jupiter.drekkana,
            PanchaPart {
                lord: Jupiter,
                standing: PanchaStanding::Own,
                points: 10.0
            }
        );
        assert_eq!(
            jupiter.navamsha,
            PanchaPart {
                lord: Sun,
                standing: PanchaStanding::Friend,
                points: 3.75
            }
        );
        assert!((jupiter.uccha - 139.0 / 9.0).abs() < 1e-12);
        assert!((jupiter.total - (40.0 + 139.0 / 9.0)).abs() < 1e-12);
        assert!((jupiter.bala - (10.0 + 139.0 / 36.0)).abs() < 1e-12);
        // Güneş Koç 10°: derin yücelme (20). Burcun lordu Mars Akrep'te, Koç'tan 8. burç: nötr
        // → 15. Hadda Koç 6–12 Venüs; Venüs Balık'ta, Koç'tan 12. burç: nötr → 7,5. Drekkana
        // Koç'un ikinci dilimi Güneş: kendi → 10. Navamsha: Koç 10° dördüncü navamsha, Koç'tan
        // dördüncü burç Yengeç; lordu Ay Boğa'da, Koç'tan 2. burç: nötr → 2,5. Toplam 55; bala
        // 13,75.
        let sun = all[0];
        assert_eq!(
            (
                sun.kshetra.points,
                sun.uccha,
                sun.hadda.points,
                sun.drekkana.points,
                sun.navamsha.points
            ),
            (15.0, 20.0, 7.5, 10.0, 2.5)
        );
        assert_eq!((sun.total, sun.bala), (55.0, 13.75));
        assert_eq!(
            (sun.hadda.lord, sun.navamsha.lord),
            (Venus, Moon),
            "the sun and the moon never hold their own hadda"
        );
    }

    #[test]
    fn every_bala_stays_inside_its_bounds() {
        // Yedi grahayı zodyak boyunca kaydıran tarama: kalemler ve toplam sınırların içindedir.
        for step in 0..360 {
            let lons: [f64; 7] = std::array::from_fn(|i| {
                (step as f64 * (i as f64 + 1.0) * 1.7 + i as f64 * 51.0) % 360.0
            });
            for b in panchavargiya_bala(&lons) {
                assert!((7.5..=30.0).contains(&b.kshetra.points));
                assert!((0.0..=20.0).contains(&b.uccha));
                assert!((3.75..=15.0).contains(&b.hadda.points));
                assert!((2.5..=10.0).contains(&b.drekkana.points));
                assert!((1.25..=5.0).contains(&b.navamsha.points));
                assert!((b.bala * 4.0 - b.total).abs() < 1e-12);
                assert!(b.bala > 3.0 && b.bala <= 20.0);
                // Güneş ve Ay hadda lordu olamaz.
                assert!(!matches!(b.hadda.lord, Sun | Moon));
            }
        }
    }
}
