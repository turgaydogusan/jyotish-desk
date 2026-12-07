//! 28'li nakshatra bölümü: Abhijit (yol haritası §4.15 (b)).
//!
//! Abhijit, Uttara Ashadha'nın son padası ile Shravana'nın ilk on beşte birinden derlenir;
//! öteki yirmi beş nakshatra 13°20′'de durur. Motorun 27'li bölümü (`zodiac::nakshatra_pada`)
//! değişmez: burada yalnızca 21–23 numaralı aralıklar yeniden bölünür. Yay sahibin basılı kaynak
//! onayını bekler (`tests/golden/modules/sarvatobhadra/REVIEW.md`).

use crate::zodiac::{nakshatra_pada, normalize};

/// 28'li bölümde Abhijit'in numarası.
pub const ABHIJIT_NUMBER: u8 = 22;

/// Abhijit'in başı: Uttara Ashadha'nın son padası, 276°40′.
const ABHIJIT_START_DEG: f64 = 830.0 / 3.0;
/// Abhijit'in sonu: Shravana'nın ilk on beşte birinin ardı, 280°53′20″.
const ABHIJIT_END_DEG: f64 = 280.0 + 8.0 / 9.0;

/// 28'li bölümün sınırları, derece: `[(baş, son); 28]`, 1 numaralı Ashwini'den başlar.
pub const NAKSHATRA28_BOUNDS: [(f64, f64); 28] = bounds28();

/// 27'li bölümün n. nakshatrasının başı; `n` birden başlar.
const fn start27(n: usize) -> f64 {
    (n as f64 - 1.0) * 40.0 / 3.0
}

const fn bounds28() -> [(f64, f64); 28] {
    let mut out = [(0.0, 0.0); 28];
    let mut i = 0;
    while i < 28 {
        let n = i + 1;
        out[i] = match n {
            21 => (start27(21), ABHIJIT_START_DEG),
            22 => (ABHIJIT_START_DEG, ABHIJIT_END_DEG),
            23 => (ABHIJIT_END_DEG, start27(23)),
            _ if n < 21 => (start27(n), start27(n + 1)),
            _ => (start27(n - 1), start27(n)),
        };
        i += 1;
    }
    out
}

/// Sidereal boylamın 28'li bölümdeki nakshatra numarası, 1–28.
///
/// 27'li bölümün üzerine kurulur: 1–20 aynı numaradır, Uttara Ashadha'nın son padası Abhijit'e
/// geçer, Shravana'nın ilk on beşte biri de öyle, 24–28 bir kayar.
pub fn nakshatra28(sidereal_lon: f64) -> u8 {
    let lon = normalize(sidereal_lon);
    let (n27, _) = nakshatra_pada(lon);
    match n27 {
        1..=20 => n27,
        21 if lon < ABHIJIT_START_DEG => 21,
        21 => ABHIJIT_NUMBER,
        22 if lon < ABHIJIT_END_DEG => ABHIJIT_NUMBER,
        22 => 23,
        _ => n27 + 1,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::zodiac::{nakshatra_pada, NAKSHATRA_SPAN_DEG};

    /// 27'li bölümün n. nakshatrasının başı.
    fn start27(n: u8) -> f64 {
        (f64::from(n) - 1.0) * 40.0 / 3.0
    }

    #[test]
    fn the_twenty_eight_spans_cover_the_circle_without_a_gap() {
        assert_eq!(NAKSHATRA28_BOUNDS.len(), 28);
        assert_eq!(NAKSHATRA28_BOUNDS[0].0, 0.0);
        assert_eq!(NAKSHATRA28_BOUNDS[27].1, 360.0);
        let mut total = 0.0;
        for (i, &(start, end)) in NAKSHATRA28_BOUNDS.iter().enumerate() {
            assert!(start < end, "{i}");
            if i > 0 {
                assert_eq!(start, NAKSHATRA28_BOUNDS[i - 1].1, "{i}");
            }
            total += end - start;
            // Yirmi beş nakshatra 13°20′'de durur; üçü kısalır (D2).
            let want = match i + 1 {
                // Uttara Ashadha üç pada, Abhijit bir pada + 53′20″, Shravana 13°20′ − 53′20″.
                21 => 10.0,
                22 => (3.0 + 20.0 / 60.0) + (53.0 + 20.0 / 60.0) / 60.0,
                23 => NAKSHATRA_SPAN_DEG - (53.0 + 20.0 / 60.0) / 60.0,
                _ => NAKSHATRA_SPAN_DEG,
            };
            assert!((end - start - want).abs() < 1e-9, "{i}: {}", end - start);
        }
        assert!((total - 360.0).abs() < 1e-9);
        // Üç kısalan nakshatranın toplamı iki tam nakshatradır.
        let three: f64 = NAKSHATRA28_BOUNDS[20..23].iter().map(|s| s.1 - s.0).sum();
        assert!((three - 2.0 * NAKSHATRA_SPAN_DEG).abs() < 1e-9);
    }

    #[test]
    fn abhijit_is_the_last_pada_of_uttara_ashadha_and_the_first_fifteenth_of_shravana() {
        let (start, end) = NAKSHATRA28_BOUNDS[usize::from(ABHIJIT_NUMBER) - 1];
        // Uttara Ashadha (27'li 21) 266°40′'de başlar; son padası üç pada sonradır.
        assert!((start - (start27(21) + 3.0 * NAKSHATRA_SPAN_DEG / 4.0)).abs() < 1e-9);
        assert!((start - (276.0 + 40.0 / 60.0)).abs() < 1e-9);
        // Shravana (27'li 22) 280°'de başlar; Abhijit onun on beşte biri kadar içine girer.
        assert!((end - (start27(22) + NAKSHATRA_SPAN_DEG / 15.0)).abs() < 1e-9);
        assert!((end - (280.0 + 53.0 / 60.0 + 20.0 / 3600.0)).abs() < 1e-9);
        // Komşuların yeni sınırı Abhijit'in sınırıdır.
        assert_eq!(NAKSHATRA28_BOUNDS[19].1, start27(21));
        assert_eq!(NAKSHATRA28_BOUNDS[20].1, start);
        assert_eq!(NAKSHATRA28_BOUNDS[22].0, end);
        assert_eq!(NAKSHATRA28_BOUNDS[23].0, start27(23));
    }

    #[test]
    fn the_twenty_eight_fold_division_agrees_with_the_twenty_seven_fold_one() {
        // 0,25° adımla bütün çember: 1–20 aynı numara; 21 ve 22 Uttara Ashadha'yı böler;
        // 23 Shravana'dır; 24–28 27'linin bir fazlasıdır.
        for step in 0..1440 {
            let lon = f64::from(step) / 4.0;
            let (n27, _) = nakshatra_pada(lon);
            let n28 = nakshatra28(lon);
            match n28 {
                1..=20 => assert_eq!(n28, n27, "{lon}"),
                21 => assert_eq!(n27, 21, "{lon}"),
                22 => assert!(n27 == 21 || n27 == 22, "{lon}: {n27}"),
                23 => assert_eq!(n27, 22, "{lon}"),
                _ => assert_eq!(n28, n27 + 1, "{lon}"),
            }
            // Numara her zaman kendi aralığındadır.
            let (start, end) = NAKSHATRA28_BOUNDS[usize::from(n28) - 1];
            assert!(start <= lon && lon < end, "{lon}: {n28}");
        }
    }

    #[test]
    fn the_boundaries_and_the_wrap_are_exact() {
        let second = 1.0 / 3600.0;
        let abhijit_start = 276.0 + 40.0 / 60.0;
        let abhijit_end = 280.0 + 53.0 / 60.0 + 20.0 / 3600.0;
        assert_eq!(nakshatra28(abhijit_start + second), ABHIJIT_NUMBER);
        assert_eq!(nakshatra28(abhijit_start - second), 21);
        assert_eq!(nakshatra28(abhijit_end + second), 23);
        assert_eq!(nakshatra28(abhijit_end - second), ABHIJIT_NUMBER);
        assert_eq!(nakshatra28(0.0), 1);
        assert_eq!(nakshatra28(360.0), 1);
        assert_eq!(nakshatra28(-1.0), 28);
        assert_eq!(nakshatra28(13.0 + 20.0 / 60.0), 2);
        assert_eq!(nakshatra28(293.0 + 20.0 / 60.0), 24);
        assert_eq!(nakshatra28(359.999_999), 28);
        assert_eq!(ABHIJIT_NUMBER, 22);
    }
}
