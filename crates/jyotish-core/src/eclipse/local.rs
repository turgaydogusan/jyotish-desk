//! Tutulmanın bir yerden görünümü (yol haritası §4.12 "bulunulan yerden görünür mü").
//!
//! Hesap sınırlıdır: tutulma boyunca sabit adımla bakılır ve motor her bakışta tek bir an için
//! çağrılır (`Ephemeris::eclipse_sight`). "O yerden görülen sonraki tutulma" araması yapılmaz:
//! o arama, görünmeyen her tutulmada yıllarca ileri yürür ve bütçesi sınırsızdır.
//!
//! - Güneş tutulması: Güneş çapının o yerden örtülü görünen kesri 4 dakikada bir okunur; en
//!   büyüğünün çevresi 15 saniyede bir yeniden okunur. Güneş ufkun altındayken kesir 0'dır.
//!   4 dakikadan kısa süren bir değme gözden kaçabilir.
//! - Ay tutulması: Ay'ın yüksekliği yarı gölge evresi boyunca 10 dakikada bir okunur. Tutulma,
//!   Ay ufkun üstündeyken sürüyorsa görünür; yerel en büyük evre, Ay'ın ufkun üstünde olduğu
//!   bakışlardan en büyük evreye en yakın olanıdır.

use ephemeris::Ephemeris;
use serde::{Deserialize, Serialize};

use super::facts::{EclipseFacts, EclipseKind};
use crate::chart::finite;
use crate::CoreError;

/// Güneş tutulmasının kaba bakış adımı: 4 dakika.
pub const SOLAR_SIGHT_STEP_DAYS: f64 = 4.0 / 1_440.0;
/// Güneş tutulmasının ince bakış adımı (yerel en büyük evrenin çözünürlüğü): 15 saniye.
pub const SOLAR_FINE_STEP_DAYS: f64 = 15.0 / 86_400.0;
/// Ay tutulmasının bakış adımı: 10 dakika.
pub const LUNAR_SIGHT_STEP_DAYS: f64 = 10.0 / 1_440.0;
/// Bir tutulmanın en uzun süresi; daha uzun süren kayıt bozuktur (bütçeyi de sınırlar).
pub const MAX_ECLIPSE_DAYS: f64 = 0.5;

/// Tutulmanın bir yerden görünümü.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct EclipseLocal {
    /// Tutulmanın bir evresi o yerden görünür (tutulan cisim ufkun üstündeyken).
    pub visible: bool,
    /// Yerel en büyük evre, UT JD (güneş: 15 sn, ay: 10 dk çözünürlükle); görünmüyorsa `None`.
    pub max_jd_ut: Option<f64>,
    /// Yerel en büyük evredeki büyüklük. Güneş: Güneş çapının örtülen kesri. Ay: o andaki tam
    /// gölge büyüklüğü; Ay yalnızca yarı gölgedeyse `None`. Görünmüyorsa `None`.
    pub magnitude: Option<f64>,
}

const HIDDEN: EclipseLocal = EclipseLocal {
    visible: false,
    max_jd_ut: None,
    magnitude: None,
};

/// `[begin, end]` aralığında `step` aralıklı anlar; son an `end`'dir.
fn steps(begin: f64, end: f64, step: f64) -> impl Iterator<Item = f64> {
    let n = ((end - begin) / step).ceil().max(0.0) as u32;
    (0..=n).map(move |i| (begin + f64::from(i) * step).min(end))
}

/// Tutulmanın `geo_lat`, `geo_lon` (kuzey +, doğu +, derece) yerinden görünümü. Geçersiz yer
/// yalnızca alan adıyla döner (`place`); yer hataya ve sonuca yazılmaz.
/// Temas anı eksikse `None`: tarama aralığı bilinmediğinden görünmez sayılmaz.
pub fn eclipse_local<E: Ephemeris + ?Sized>(
    eph: &mut E,
    facts: &EclipseFacts,
    geo_lat: f64,
    geo_lon: f64,
) -> Result<Option<EclipseLocal>, CoreError> {
    if !((-90.0..=90.0).contains(&geo_lat) && (-180.0..=180.0).contains(&geo_lon)) {
        return Err(CoreError::InvalidSearchInput("place"));
    }
    let max = finite(facts.max_jd_ut, "eclipse")?;
    let (Some(begin), Some(end)) = (facts.begin_jd_ut, facts.end_jd_ut) else {
        return Ok(None);
    };
    let ordered = begin <= max && max <= end && end - begin <= MAX_ECLIPSE_DAYS;
    if !ordered {
        return Err(CoreError::NonFiniteResult("eclipse"));
    }
    let kind = match facts.kind {
        EclipseKind::Solar => ephemeris::EclipseKind::Solar,
        EclipseKind::Lunar => ephemeris::EclipseKind::Lunar,
    };
    let mut sight = |jd: f64| -> Result<(f64, f64), CoreError> {
        let s = eph.eclipse_sight(jd, kind, geo_lat, geo_lon)?;
        Ok((
            finite(s.magnitude, "eclipse")?,
            finite(s.altitude_deg, "eclipse")?,
        ))
    };
    match facts.kind {
        EclipseKind::Solar => {
            // Kaba bakış: en büyük evre anı da bakılır (dar bir tamlık kuşağı adımın arasına
            // düşebilir). Eşitlikte ilk an durur.
            let mut best: Option<(f64, f64)> = None;
            let coarse = steps(begin, end, SOLAR_SIGHT_STEP_DAYS).chain(std::iter::once(max));
            for jd in coarse {
                let (magnitude, _) = sight(jd)?;
                if magnitude > 0.0 && best.is_none_or(|(m, _)| magnitude > m) {
                    best = Some((magnitude, jd));
                }
            }
            let Some((_, around)) = best else {
                return Ok(Some(HIDDEN));
            };
            // İnce bakış: en iyi kaba anın iki yanındaki birer adım.
            let (lo, hi) = (
                (around - SOLAR_SIGHT_STEP_DAYS).max(begin),
                (around + SOLAR_SIGHT_STEP_DAYS).min(end),
            );
            for jd in steps(lo, hi, SOLAR_FINE_STEP_DAYS) {
                let (magnitude, _) = sight(jd)?;
                if best.is_none_or(|(m, _)| magnitude > m) {
                    best = Some((magnitude, jd));
                }
            }
            Ok(Some(best.map_or(HIDDEN, |(magnitude, jd)| EclipseLocal {
                visible: true,
                max_jd_ut: Some(jd),
                magnitude: Some(magnitude),
            })))
        }
        EclipseKind::Lunar => {
            // Ay ufkun üstündeyken en büyük evreye en yakın bakış.
            let mut best: Option<(f64, f64)> = None;
            let moments = std::iter::once(max).chain(steps(begin, end, LUNAR_SIGHT_STEP_DAYS));
            for jd in moments {
                let (magnitude, altitude) = sight(jd)?;
                if altitude > 0.0 && best.is_none_or(|(_, at)| (jd - max).abs() < (at - max).abs())
                {
                    best = Some((magnitude, jd));
                }
            }
            Ok(Some(best.map_or(HIDDEN, |(magnitude, jd)| EclipseLocal {
                visible: true,
                max_jd_ut: Some(jd),
                magnitude: (magnitude > 0.0).then_some(magnitude),
            })))
        }
    }
}

#[cfg(test)]
mod tests {
    use ephemeris::EclipseType as EngineType;

    use super::*;
    use crate::eclipse::eclipses_between;
    use crate::fake::{fake_eclipse, FakeEph};
    use crate::settings::CalcSettings;

    const JD: f64 = 2_451_545.0;
    /// Tutulmanın en büyük evresi ve yarı süresi (gün): 2,4 saat iki yana.
    const MAX: f64 = JD + 10.0;
    const HALF: f64 = 0.1;
    const SECOND: f64 = 1.0 / 86_400.0;

    fn sky(kind: ephemeris::EclipseKind) -> FakeEph {
        FakeEph {
            eclipses: vec![fake_eclipse(kind, EngineType::Total, MAX, HALF)],
            ..FakeEph::default()
        }
    }

    fn facts(eph: &mut FakeEph) -> EclipseFacts {
        let found = eclipses_between(
            eph,
            &CalcSettings::default(),
            JD,
            JD + 30.0,
            &EclipseKind::ALL,
        )
        .unwrap();
        assert_eq!(found.len(), 1);
        found[0].clone()
    }

    fn local(eph: &mut FakeEph) -> EclipseLocal {
        let f = facts(eph);
        eph.sight_calls = 0;
        eclipse_local(eph, &f, 41.0, 29.0).unwrap().unwrap()
    }

    #[test]
    fn missing_contacts_leave_local_visibility_unknown_without_sampling() {
        let mut eph = sky(ephemeris::EclipseKind::Solar);
        eph.eclipses[0].begin_jd_ut = None;
        eph.eclipses[0].end_jd_ut = None;
        let f = facts(&mut eph);
        assert_eq!(f.event().jd_ut, MAX);
        assert_eq!(eclipse_local(&mut eph, &f, 41.0, 29.0), Ok(None));
        assert_eq!(eph.sight_calls, 0);
    }

    #[test]
    fn a_solar_eclipse_seen_whole_peaks_at_its_maximum() {
        // Sahte büyüklük en büyük evrede 1'dir; Güneş hep ufkun üstünde.
        let mut eph = sky(ephemeris::EclipseKind::Solar);
        let got = local(&mut eph);
        assert!(got.visible);
        assert_eq!(got.max_jd_ut, Some(MAX));
        assert_eq!(got.magnitude, Some(1.0));
        // Bütçe: 0,2 gün / 4 dk = 72 adım → 73 kaba bakış + en büyük evre; ince bakış 8 dk /
        // 15 sn = 32 adım → 33 bakış: 107. Adım sayısı kayan noktayla bir fazla çıkabilir.
        assert!(
            (107..=109).contains(&eph.sight_calls),
            "{}",
            eph.sight_calls
        );
    }

    #[test]
    fn a_solar_eclipse_cut_by_the_horizon_peaks_where_the_sun_rises() {
        // Güneş en büyük evreden 0,02 gün (28 dk 48 sn) sonra doğar. Sahte büyüklük oradan
        // sonra azalır: yerel en büyük evre doğuş anıdır; büyüklük 1 − 0,02 / 0,1 = 0,8.
        let mut eph = sky(ephemeris::EclipseKind::Solar);
        let rise = MAX + 0.02;
        eph.eclipse_body_up = (rise, f64::INFINITY);
        let got = local(&mut eph);
        assert!(got.visible);
        let at = got.max_jd_ut.unwrap();
        // İnce adım 15 sn: bulunan an doğuştan sonraki ilk ince bakıştır.
        assert!(
            at >= rise && at - rise <= 15.0 * SECOND,
            "{}",
            (at - rise) / SECOND
        );
        // 15 sn'de büyüklük 15 / 8640 = 0,0017 azalır.
        let magnitude = got.magnitude.unwrap();
        assert!(
            magnitude <= 0.8 + 1e-6 && magnitude > 0.8 - 0.002,
            "{magnitude}"
        );

        // Güneş en büyük evreden önce batarsa yerel en büyük evre batıştan önceki son bakıştır.
        let set = MAX - 0.02;
        eph.eclipse_body_up = (f64::NEG_INFINITY, set);
        let got = local(&mut eph);
        let at = got.max_jd_ut.unwrap();
        assert!(
            at <= set && set - at <= 15.0 * SECOND,
            "{}",
            (set - at) / SECOND
        );
    }

    #[test]
    fn a_solar_eclipse_below_the_horizon_or_off_the_path_is_not_seen() {
        // Güneş tutulma boyunca ufkun altında.
        let mut eph = sky(ephemeris::EclipseKind::Solar);
        eph.eclipse_body_up = (MAX + 1.0, f64::INFINITY);
        assert_eq!(local(&mut eph), HIDDEN);
        // Görünmeyen tutulmada ince bakış yapılmaz: 73 kaba bakış + en büyük evre (kayan
        // noktayla bir fazla olabilir).
        assert!((74..=75).contains(&eph.sight_calls), "{}", eph.sight_calls);
    }

    #[test]
    fn a_lunar_eclipse_is_seen_while_the_moon_is_up() {
        // Ay hep ufkun üstünde: yerel en büyük evre en büyük evredir; büyüklük 1.
        let mut eph = sky(ephemeris::EclipseKind::Lunar);
        let got = local(&mut eph);
        assert_eq!(
            (got.visible, got.max_jd_ut, got.magnitude),
            (true, Some(MAX), Some(1.0))
        );
        // Bütçe: en büyük evre + 0,2 gün / 10 dk = 28,8 → 29 adım → 30 bakış: 31.
        assert!((31..=32).contains(&eph.sight_calls), "{}", eph.sight_calls);

        // Ay en büyük evreden 0,03 gün (43 dk 12 sn) önce batar: görünen son bakış batıştan
        // önceki 10 dakikanın içindedir; büyüklük 1 − 0,03 / 0,1 = 0,7'den biraz küçüktür
        // (10 dk'da 10 / 144 = 0,069 azalır).
        let set = MAX - 0.03;
        eph.eclipse_body_up = (f64::NEG_INFINITY, set);
        let got = local(&mut eph);
        assert!(got.visible);
        let at = got.max_jd_ut.unwrap();
        assert!(
            at <= set && set - at <= LUNAR_SIGHT_STEP_DAYS,
            "{}",
            set - at
        );
        let magnitude = got.magnitude.unwrap();
        assert!(
            magnitude <= 0.7 + 1e-6 && magnitude > 0.7 - 0.07,
            "{magnitude}"
        );

        // Ay tutulma boyunca ufkun altında.
        eph.eclipse_body_up = (MAX + 1.0, f64::INFINITY);
        assert_eq!(local(&mut eph), HIDDEN);
    }

    #[test]
    fn a_moon_up_only_in_the_penumbral_phase_has_no_umbral_magnitude() {
        // Ay yalnızca tutulmanın son anında doğar: sahte büyüklük orada 0'dır.
        let mut eph = sky(ephemeris::EclipseKind::Lunar);
        eph.eclipse_body_up = (MAX + HALF, f64::INFINITY);
        let got = local(&mut eph);
        assert!(got.visible);
        assert_eq!(got.max_jd_ut, Some(MAX + HALF));
        assert_eq!(got.magnitude, None);
    }

    #[test]
    fn a_bad_place_or_a_broken_eclipse_is_an_error_without_values() {
        let mut eph = sky(ephemeris::EclipseKind::Solar);
        let f = facts(&mut eph);
        for (lat, lon) in [
            (91.0, 0.0),
            (0.0, 181.0),
            (f64::NAN, 0.0),
            (0.0, f64::INFINITY),
        ] {
            assert_eq!(
                eclipse_local(&mut eph, &f, lat, lon),
                Err(CoreError::InvalidSearchInput("place"))
            );
        }
        // Yarım günden uzun süren ya da sırası bozuk kayıt hesaplanmaz (bütçe sınırı).
        let long = EclipseFacts {
            end_jd_ut: Some(f.max_jd_ut + 1.0),
            ..f.clone()
        };
        assert_eq!(
            eclipse_local(&mut eph, &long, 41.0, 29.0),
            Err(CoreError::NonFiniteResult("eclipse"))
        );
        let reversed = EclipseFacts {
            begin_jd_ut: f.end_jd_ut,
            ..f.clone()
        };
        assert!(eclipse_local(&mut eph, &reversed, 41.0, 29.0).is_err());
        let nan = EclipseFacts {
            begin_jd_ut: Some(f64::NAN),
            ..f
        };
        assert!(eclipse_local(&mut eph, &nan, 41.0, 29.0).is_err());
    }
}
