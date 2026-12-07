//! Sahamlar (yol haritası §4.14, Plan 28): yıllık haritanın üç noktalı duyarlı noktaları. Her
//! saham `eksilen − çıkan + lagna` biçimindedir. Bazı sahamlarda gece haritasında eksilen ile
//! çıkan yer değiştirir (`night_swap`). Lagna, çıkandan eksilene ileri doğru giden yayın üstünde
//! değilse sonuca bir burç (30°) eklenir.
//!
//! İlk sürüm on iki sahamdır; liste, formüller ve gece değişimi bellekten aktarılmıştır ve
//! sahibin basılı kaynak onayını bekler (`tests/golden/modules/varsha/REVIEW.md`). Boylamlar rasi
//! çerçevesindedir (K5); ev, yıl lagnasından sayılan burç evidir (K4). Yorum yoktur: modül
//! noktanın yerini ve hangi biçimin kullanıldığını döner.

use serde::{Deserialize, Serialize};

use crate::dignity::sign_lord;
use crate::graha::Graha;
use crate::zodiac::{deg_in_sign, normalize, Sign};

/// İlk sürümün sahamları, tablo sırasında.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub enum SahamId {
    Punya,
    Vidya,
    Yashas,
    Mahatmya,
    Bhratri,
    Pitri,
    Matri,
    Putra,
    Vivaha,
    Karma,
    Roga,
    Shatru,
}

/// Formülün bir terimi.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub enum SahamPoint {
    Graha(Graha),
    Lagna,
    /// Tabloda daha önce gelen bir saham.
    Saham(SahamId),
}

/// Bir sahamın gündüz biçimi: `minuend − subtrahend + lagna`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct SahamFormula {
    pub id: SahamId,
    /// Eksilen.
    pub minuend: SahamPoint,
    /// Çıkan.
    pub subtrahend: SahamPoint,
    /// Gece haritasında eksilen ile çıkan yer değiştirir.
    pub night_swap: bool,
}

const fn formula(
    id: SahamId,
    minuend: SahamPoint,
    subtrahend: SahamPoint,
    night_swap: bool,
) -> SahamFormula {
    SahamFormula {
        id,
        minuend,
        subtrahend,
        night_swap,
    }
}

use SahamPoint::Lagna;

const fn g(graha: Graha) -> SahamPoint {
    SahamPoint::Graha(graha)
}

const PUNYA: SahamPoint = SahamPoint::Saham(SahamId::Punya);

/// Formül tablosu (gündüz biçimi). Başka bir sahamı kullanan satır, o sahamdan sonra gelir.
pub const SAHAM_FORMULAS: [SahamFormula; 12] = [
    formula(SahamId::Punya, g(Graha::Moon), g(Graha::Sun), true),
    formula(SahamId::Vidya, g(Graha::Sun), g(Graha::Moon), true),
    formula(SahamId::Yashas, g(Graha::Jupiter), PUNYA, true),
    formula(SahamId::Mahatmya, PUNYA, g(Graha::Mars), true),
    formula(SahamId::Bhratri, g(Graha::Jupiter), g(Graha::Saturn), false),
    formula(SahamId::Pitri, g(Graha::Saturn), g(Graha::Sun), true),
    formula(SahamId::Matri, g(Graha::Moon), g(Graha::Venus), true),
    formula(SahamId::Putra, g(Graha::Jupiter), g(Graha::Moon), false),
    formula(SahamId::Vivaha, g(Graha::Venus), g(Graha::Saturn), false),
    formula(SahamId::Karma, g(Graha::Mars), g(Graha::Mercury), true),
    formula(SahamId::Roga, Lagna, g(Graha::Moon), false),
    formula(SahamId::Shatru, g(Graha::Mars), g(Graha::Saturn), true),
];

/// Bir sahamın yıllık haritadaki yeri.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct Saham {
    pub id: SahamId,
    /// Kullanılan eksilen ve çıkan (gece değişiminden sonra).
    pub minuend: SahamPoint,
    pub subtrahend: SahamPoint,
    /// Gece biçimi kullanıldı: eksilen ile çıkan yer değiştirdi.
    pub swapped: bool,
    /// Lagna iki terimin arasında değildi: 30° eklendi.
    pub shifted: bool,
    /// Rasi çerçevesinde boylam, [0, 360).
    pub lon: f64,
    pub sign: Sign,
    pub deg_in_sign: f64,
    /// Sahamın burcunun lordu.
    pub lord: Graha,
    /// Yıl lagnasından sayılan burç evi, 1..=12.
    pub house: u8,
}

/// `minuend − subtrahend + lagna` ve 30° kuralı: lagna, çıkandan eksilene ileri giden yayın
/// üstünde (uçlar dahil) değilse 30° eklenir. Dönen çift: (boylam, 30° eklendi mi).
pub fn saham_lon(minuend: f64, subtrahend: f64, lagna: f64) -> (f64, bool) {
    let between = normalize(lagna - subtrahend) <= normalize(minuend - subtrahend);
    let shift = if between { 0.0 } else { 30.0 };
    (normalize(minuend - subtrahend + lagna + shift), !between)
}

/// On iki saham, tablo sırasında. `lagna_lon` yıl lagnasıdır; `lons`, yıllık haritanın yedi
/// grahasının `Graha::ALL` sırasında rasi çerçevesindeki boylamlarıdır; `day`, dönüş anının
/// gündüz olup olmadığıdır.
pub fn sahams(lagna_lon: f64, lons: &[f64; 7], day: bool) -> Vec<Saham> {
    let lagna_sign = Sign::of(lagna_lon);
    let mut out: Vec<Saham> = Vec::with_capacity(SAHAM_FORMULAS.len());
    for f in SAHAM_FORMULAS {
        let swapped = f.night_swap && !day;
        let (minuend, subtrahend) = if swapped {
            (f.subtrahend, f.minuend)
        } else {
            (f.minuend, f.subtrahend)
        };
        let value = |p: SahamPoint| match p {
            SahamPoint::Graha(graha) => lons
                .get(graha as usize)
                .copied()
                .expect("saham formulas reference only the seven classical grahas, not nodes"),
            SahamPoint::Lagna => lagna_lon,
            SahamPoint::Saham(id) => {
                out.iter()
                    .find(|s| s.id == id)
                    .expect(
                        "each saham term appears only after its saham is computed in table order",
                    )
                    .lon
            }
        };
        let (lon, shifted) = saham_lon(value(minuend), value(subtrahend), lagna_lon);
        let sign = Sign::of(lon);
        out.push(Saham {
            id: f.id,
            minuend,
            subtrahend,
            swapped,
            shifted,
            lon,
            sign,
            deg_in_sign: deg_in_sign(lon),
            lord: sign_lord(sign),
            house: sign.house_from(lagna_sign),
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::zodiac::angular_distance;

    fn by_id(list: &[Saham], id: SahamId) -> Saham {
        *list.iter().find(|s| s.id == id).expect("saham")
    }

    #[test]
    fn the_table_lists_twelve_sahams_and_a_saham_term_comes_after_its_saham() {
        let ids: Vec<SahamId> = SAHAM_FORMULAS.iter().map(|f| f.id).collect();
        use SahamId::*;
        assert_eq!(
            ids,
            [
                Punya, Vidya, Yashas, Mahatmya, Bhratri, Pitri, Matri, Putra, Vivaha, Karma, Roga,
                Shatru
            ]
        );
        for (i, f) in SAHAM_FORMULAS.iter().enumerate() {
            for term in [f.minuend, f.subtrahend] {
                match term {
                    SahamPoint::Saham(id) => {
                        let at = ids.iter().position(|x| *x == id).expect("listed");
                        assert!(at < i, "{:?} uses {id:?} before it is computed", f.id);
                    }
                    // Düğümler formüllerde yoktur.
                    SahamPoint::Graha(graha) => assert!(!graha.is_node(), "{:?}", f.id),
                    SahamPoint::Lagna => {}
                }
            }
            assert_ne!(f.minuend, f.subtrahend, "{:?}", f.id);
        }
        // Gece değişimi olmayanlar: Bhratri, Putra, Vivaha, Roga.
        let fixed: Vec<SahamId> = SAHAM_FORMULAS
            .iter()
            .filter(|f| !f.night_swap)
            .map(|f| f.id)
            .collect();
        assert_eq!(fixed, [Bhratri, Putra, Vivaha, Roga]);
    }

    #[test]
    fn the_thirty_degree_rule_looks_for_the_lagna_between_the_two_terms() {
        // Eksilen 100°, çıkan 40°: yay 40° → 100°. Lagna 70° yayın üstünde: 100 − 40 + 70 = 130°.
        assert_eq!(saham_lon(100.0, 40.0, 70.0), (130.0, false));
        // Lagna 200° yayın dışında: 100 − 40 + 200 = 260°, 30° eklenir → 290°.
        assert_eq!(saham_lon(100.0, 40.0, 200.0), (290.0, true));
        // Uçlar yayın içindedir.
        assert_eq!(saham_lon(100.0, 40.0, 40.0), (100.0, false));
        assert_eq!(saham_lon(100.0, 40.0, 100.0), (160.0, false));
        // Yay 0°'yi geçer: çıkan 300°, eksilen 20° (yay 80°). Lagna 350° üstünde: 20 − 300 +
        // 350 = 70°. Lagna 100° dışında: 20 − 300 + 100 = −180 → 180°, 30° eklenir → 210°.
        assert_eq!(saham_lon(20.0, 300.0, 350.0), (70.0, false));
        assert_eq!(saham_lon(20.0, 300.0, 100.0), (210.0, true));
        // Toplam 360°'yi aşınca sarılır: 350 − 10 + 340 = 680 → 320°.
        assert_eq!(saham_lon(350.0, 10.0, 340.0), (320.0, false));
    }

    #[test]
    fn second_formulation_of_the_rule_by_adding_the_two_arcs() {
        // Lagna yayın üstündeyse çıkan → lagna ve lagna → eksilen yayları toplanınca çıkan →
        // eksilen yayını verir; dışındaysa toplam bir tam tur fazladır.
        for a in (0..360).step_by(17) {
            for b in (0..360).step_by(23) {
                for c in (0..360).step_by(29) {
                    let (a, b, c) = (f64::from(a), f64::from(b), f64::from(c));
                    let whole = normalize(a - b);
                    let split = normalize(c - b) + normalize(a - c);
                    let between = (split - whole).abs() < 1e-9;
                    let (lon, shifted) = saham_lon(a, b, c);
                    assert_eq!(shifted, !between, "{a} {b} {c}");
                    let plain = normalize(a - b + c);
                    let moved = angular_distance(lon, plain);
                    assert!(
                        (moved - if shifted { 30.0 } else { 0.0 }).abs() < 1e-9,
                        "{a} {b} {c}"
                    );
                }
            }
        }
    }

    #[test]
    fn a_day_chart_uses_the_day_forms() {
        // Lagna Koç 12°; Güneş İkizler 14° (74°), Ay Akrep 21° (231°), Mars Boğa 9° (39°),
        // Merkür İkizler 28° (88°), Jüpiter Başak 3° (153°), Venüs Yengeç 17° (107°),
        // Satürn Oğlak 12° (282°).
        let lons = [74.0, 231.0, 39.0, 88.0, 153.0, 107.0, 282.0];
        let list = sahams(12.0, &lons, true);
        assert_eq!(list.len(), 12);
        assert!(list.iter().all(|s| !s.swapped));
        // Punya = Ay − Güneş + lagna: yay 74° → 231° (157°); lagna 12°, Güneş'ten 298° ileride:
        // dışarıda. 231 − 74 + 12 = 169°, 30° eklenir → 199° (Terazi 19°), lordu Venüs, 7. ev.
        let punya = by_id(&list, SahamId::Punya);
        assert_eq!(
            punya,
            Saham {
                id: SahamId::Punya,
                minuend: g(Graha::Moon),
                subtrahend: g(Graha::Sun),
                swapped: false,
                shifted: true,
                lon: 199.0,
                sign: Sign::Libra,
                deg_in_sign: 19.0,
                lord: Graha::Venus,
                house: 7,
            }
        );
        // Vidya = Güneş − Ay + lagna: yay 231° → 74° (203°); lagna Ay'dan 141° ileride:
        // üstünde. 74 − 231 + 12 = −145 → 215° (Akrep 5°), 8. ev.
        let vidya = by_id(&list, SahamId::Vidya);
        assert_eq!(
            (vidya.lon, vidya.shifted, vidya.sign, vidya.house),
            (215.0, false, Sign::Scorpio, 8)
        );
        // Yashas = Jüpiter − Punya + lagna: yay 199° → 153° (314°); lagna Punya'dan 173°
        // ileride: üstünde. 153 − 199 + 12 = −34 → 326° (Kova 26°), 11. ev.
        let yashas = by_id(&list, SahamId::Yashas);
        assert_eq!(
            (yashas.minuend, yashas.subtrahend),
            (g(Graha::Jupiter), PUNYA)
        );
        assert_eq!(
            (yashas.lon, yashas.shifted, yashas.sign, yashas.house),
            (326.0, false, Sign::Aquarius, 11)
        );
        // Roga = lagna − Ay + lagna: lagna eksilenin kendisidir, yayın ucundadır; 30° eklenmez.
        // 12 − 231 + 12 = −207 → 153° (Başak 3°), 6. ev.
        let roga = by_id(&list, SahamId::Roga);
        assert_eq!(
            (roga.lon, roga.shifted, roga.sign, roga.house),
            (153.0, false, Sign::Virgo, 6)
        );
    }

    #[test]
    fn a_night_chart_swaps_the_terms_of_the_marked_sahams() {
        let lons = [74.0, 231.0, 39.0, 88.0, 153.0, 107.0, 282.0];
        let day = sahams(12.0, &lons, true);
        let night = sahams(12.0, &lons, false);
        for (d, n) in day.iter().zip(&night) {
            let f = SAHAM_FORMULAS.iter().find(|f| f.id == d.id).unwrap();
            assert_eq!(n.swapped, f.night_swap, "{:?}", d.id);
            if f.night_swap {
                assert_eq!((n.minuend, n.subtrahend), (d.subtrahend, d.minuend));
            } else {
                // Değişmeyen sahamlar gece de aynıdır.
                assert_eq!(n, d, "{:?}", d.id);
            }
        }
        // Gece Punya = Güneş − Ay + lagna: gündüz Vidya ile aynı noktadır (215°); gece Vidya,
        // gündüz Punya ile aynıdır (199°).
        assert_eq!(
            by_id(&night, SahamId::Punya).lon,
            by_id(&day, SahamId::Vidya).lon
        );
        assert_eq!(
            by_id(&night, SahamId::Vidya).lon,
            by_id(&day, SahamId::Punya).lon
        );
        // Gece Yashas = Punya − Jüpiter + lagna, gece Punya'sıyla (215°): yay 153° → 215° (62°);
        // lagna Jüpiter'den 219° ileride: dışarıda. 215 − 153 + 12 = 74°, 30° eklenir → 104°.
        let yashas = by_id(&night, SahamId::Yashas);
        assert_eq!(
            (
                yashas.minuend,
                yashas.subtrahend,
                yashas.lon,
                yashas.shifted
            ),
            (PUNYA, g(Graha::Jupiter), 104.0, true)
        );
    }

    #[test]
    fn every_saham_has_a_sign_a_lord_and_a_house_from_the_lagna() {
        for step in 0..120 {
            let lagna = f64::from(step) * 3.1;
            let lons: [f64; 7] = std::array::from_fn(|i| {
                (f64::from(step) * (i as f64 + 2.0) * 2.3 + i as f64 * 47.0) % 360.0
            });
            for day in [true, false] {
                for s in sahams(lagna, &lons, day) {
                    assert!((0.0..360.0).contains(&s.lon));
                    assert_eq!(s.sign, Sign::of(s.lon));
                    assert_eq!(s.lord, sign_lord(s.sign));
                    assert_eq!(s.house, s.sign.house_from(Sign::of(lagna)));
                    assert!((s.sign.index() as f64 * 30.0 + s.deg_in_sign - s.lon).abs() < 1e-9);
                }
            }
        }
    }
}
