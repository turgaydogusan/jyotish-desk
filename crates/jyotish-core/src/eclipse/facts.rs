//! Tutulmanın yerden bağımsız olguları: tür, en büyük evre anı, Güneş'in ve Ay'ın yeri.
//!
//! Burç rasi çerçevesindedir (haritanın zodyak kipini izler, K5); nakshatra sidereal
//! boylamdandır (K4). İkisi de en büyük evre anında okunur.

use ephemeris::{Body, Ephemeris, Precision};
use serde::{Deserialize, Serialize};

use crate::chart::{finite, rasi_frame};
use crate::settings::{CalcSettings, JD_UT_RANGE};
use crate::timeline::sidereal;
use crate::zodiac::{nakshatra_pada, Sign};
use crate::CoreError;

/// Yöntem kimliği (K7): Swiss Ephemeris'in tutulma araması; Güneş ve Ay'ın yeri en büyük evre
/// anında.
pub const ECLIPSE_METHOD: &str = "eclipse.swe_v1";

/// Hesap aralığının sonuna bu denli yakın başlayan aramada motorun hatası "başka tutulma yok"
/// sayılır: sonraki tutulma ephemeris'in bittiği yerden sonradır ve motor onu hesaplayamaz.
/// Aynı türden iki tutulma arasında en çok altı ay vardır; pay bir yıldan uzundur.
const RANGE_EDGE_DAYS: f64 = 400.0;

/// Aynı türden iki tutulma arasında en az bir ay vardır; arama bulduğu tutulmadan bu denli
/// sonra sürer (bir motor aynı tutulmayı yeniden verse de döngü ilerler).
const MIN_GAP_DAYS: f64 = 20.0;

/// Swiss Ephemeris ileri aramada başlangıçtan sonraki ilk 0,0001 günü atlar.
/// Aralığın alt sınırını dahil etmek için arama bu eşikten daha erken başlar.
const SEARCH_LEAD_DAYS: f64 = 0.0002;

/// Tutulan cisim.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub enum EclipseKind {
    Solar,
    Lunar,
}

impl EclipseKind {
    pub const ALL: [EclipseKind; 2] = [EclipseKind::Solar, EclipseKind::Lunar];

    fn engine(self) -> ephemeris::EclipseKind {
        match self {
            Self::Solar => ephemeris::EclipseKind::Solar,
            Self::Lunar => ephemeris::EclipseKind::Lunar,
        }
    }
}

/// Tutulmanın türü. Güneş: `Total`, `Annular`, `Hybrid`, `Partial`. Ay: `Total`, `Partial`,
/// `Penumbral`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub enum EclipseType {
    Total,
    /// Halka biçimli güneş tutulması.
    Annular,
    /// Halka-tam güneş tutulması.
    Hybrid,
    Partial,
    /// Yarı gölge ay tutulması.
    Penumbral,
}

impl From<ephemeris::EclipseType> for EclipseType {
    fn from(t: ephemeris::EclipseType) -> Self {
        match t {
            ephemeris::EclipseType::Total => Self::Total,
            ephemeris::EclipseType::Annular => Self::Annular,
            ephemeris::EclipseType::Hybrid => Self::Hybrid,
            ephemeris::EclipseType::Partial => Self::Partial,
            ephemeris::EclipseType::Penumbral => Self::Penumbral,
        }
    }
}

/// Güneş'in ya da Ay'ın en büyük evre anındaki yeri.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct LuminaryPlace {
    /// Rasi çerçevesindeki burç.
    pub sign: Sign,
    /// Sidereal boylamın nakshatrası (1..=27).
    pub nakshatra: u8,
    /// Sidereal boylam, [0, 360).
    pub sidereal_lon: f64,
}

/// Bir tutulmanın yerden bağımsız olguları.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct EclipseFacts {
    pub kind: EclipseKind,
    pub eclipse_type: EclipseType,
    /// En büyük evre, UT JD.
    pub max_jd_ut: f64,
    /// Güneş: tutulmanın yeryüzünde başladığı an. Ay: yarı gölge evresinin başı.
    pub begin_jd_ut: f64,
    /// Güneş: tutulmanın yeryüzünde bittiği an. Ay: yarı gölge evresinin sonu.
    pub end_jd_ut: f64,
    pub sun: LuminaryPlace,
    pub moon: LuminaryPlace,
    /// Güneş ya da Ay konumu yedek (düşük hassasiyetli) ephemeris'ten geldi.
    pub low_precision: bool,
}

fn place<E: Ephemeris + ?Sized>(
    eph: &mut E,
    settings: &CalcSettings,
    body: Body,
    jd_ut: f64,
) -> Result<(LuminaryPlace, bool), CoreError> {
    let rasi = eph.body(jd_ut, body, rasi_frame(settings))?;
    let sid = eph.body(jd_ut, body, sidereal(settings))?;
    let (rasi_lon, sidereal_lon) = (finite(rasi.lon, "eclipse")?, finite(sid.lon, "eclipse")?);
    let low = rasi.precision == Precision::Moshier || sid.precision == Precision::Moshier;
    Ok((
        LuminaryPlace {
            sign: Sign::of(rasi_lon),
            nakshatra: nakshatra_pada(sidereal_lon).0,
            sidereal_lon,
        },
        low,
    ))
}

/// En büyük evresi `[from_jd_ut, to_jd_ut)` aralığına düşen tutulmalar, zaman sırasıyla.
/// `kinds` aranacak türlerdir (boşsa sonuç boştur). Aralığın ucları hesap aralığında olmalıdır;
/// hata alan adını taşır (`range`).
pub fn eclipses_between<E: Ephemeris + ?Sized>(
    eph: &mut E,
    settings: &CalcSettings,
    from_jd_ut: f64,
    to_jd_ut: f64,
    kinds: &[EclipseKind],
) -> Result<Vec<EclipseFacts>, CoreError> {
    settings.validate()?;
    // NaN ve sonsuz da aralık dışındadır.
    let in_range = JD_UT_RANGE.contains(&from_jd_ut) && JD_UT_RANGE.contains(&to_jd_ut);
    if !in_range || from_jd_ut >= to_jd_ut {
        return Err(CoreError::InvalidSearchInput("range"));
    }
    let mut out = Vec::new();
    for kind in EclipseKind::ALL.into_iter().filter(|k| kinds.contains(k)) {
        let mut after = from_jd_ut - SEARCH_LEAD_DAYS;
        while after < to_jd_ut {
            let found = match eph.next_eclipse(after, kind.engine()) {
                Ok(found) => found,
                // Hesap aralığının sonunda sonraki tutulma ephemeris'in dışındadır.
                Err(_) if after > JD_UT_RANGE.end() - RANGE_EDGE_DAYS => None,
                Err(e) => return Err(e.into()),
            };
            let Some(e) = found else { break };
            let (max, begin, end) = (
                finite(e.max_jd_ut, "eclipse")?,
                finite(e.begin_jd_ut, "eclipse")?,
                finite(e.end_jd_ut, "eclipse")?,
            );
            if max >= to_jd_ut {
                break;
            }
            // Aralığın başından önceki bir tutulma listeye girmez; döngü yine ilerler.
            if max >= from_jd_ut {
                let (sun, sun_low) = place(eph, settings, Body::Sun, max)?;
                let (moon, moon_low) = place(eph, settings, Body::Moon, max)?;
                out.push(EclipseFacts {
                    kind,
                    eclipse_type: e.eclipse_type.into(),
                    max_jd_ut: max,
                    begin_jd_ut: begin,
                    end_jd_ut: end,
                    sun,
                    moon,
                    low_precision: sun_low || moon_low,
                });
            }
            after = after.max(max) + MIN_GAP_DAYS;
        }
    }
    // Kararlı sıralama: aynı ana düşen iki tür `EclipseKind::ALL` sırasında durur.
    out.sort_by(|a, b| a.max_jd_ut.total_cmp(&b.max_jd_ut));
    Ok(out)
}

#[cfg(test)]
mod tests {
    use ephemeris::EclipseType as EngineType;

    use super::*;
    use crate::fake::{fake_eclipse, FakeEph};
    use crate::settings::ZodiacMode;

    const JD: f64 = 2_451_545.0;

    fn sky() -> FakeEph {
        use ephemeris::EclipseKind::{Lunar, Solar};
        FakeEph {
            eclipses: vec![
                fake_eclipse(Solar, EngineType::Total, JD + 10.0, 0.1),
                fake_eclipse(Lunar, EngineType::Partial, JD + 25.0, 0.1),
                fake_eclipse(Solar, EngineType::Annular, JD + 190.0, 0.1),
                fake_eclipse(Lunar, EngineType::Penumbral, JD + 205.0, 0.1),
            ],
            ..FakeEph::default()
        }
    }

    fn between(eph: &mut FakeEph, from: f64, to: f64, kinds: &[EclipseKind]) -> Vec<EclipseFacts> {
        eclipses_between(eph, &CalcSettings::default(), from, to, kinds).unwrap()
    }

    #[test]
    fn eclipses_come_in_time_order_with_their_type_and_instants() {
        let found = between(&mut sky(), JD, JD + 365.0, &EclipseKind::ALL);
        let got: Vec<(EclipseKind, EclipseType, f64)> = found
            .iter()
            .map(|e| (e.kind, e.eclipse_type, e.max_jd_ut - JD))
            .collect();
        assert_eq!(
            got,
            [
                (EclipseKind::Solar, EclipseType::Total, 10.0),
                (EclipseKind::Lunar, EclipseType::Partial, 25.0),
                (EclipseKind::Solar, EclipseType::Annular, 190.0),
                (EclipseKind::Lunar, EclipseType::Penumbral, 205.0),
            ]
        );
        assert!(found
            .iter()
            .all(|e| e.begin_jd_ut == e.max_jd_ut - 0.1 && e.end_jd_ut == e.max_jd_ut + 0.1));
        assert!(found.iter().all(|e| !e.low_precision));
    }

    #[test]
    fn the_sun_and_the_moon_are_placed_at_the_maximum() {
        // El örneği (sahte gök: Güneş 10° + 0,98°/gün, Ay 95° + 13,2°/gün tropikal; ayanamsa 24°).
        // 10. gün: Güneş 19,8° tropikal → sidereal 355,8° → Balık, nakshatra 27 (346°40′–360°).
        //          Ay 227° tropikal → sidereal 203° → Terazi, nakshatra 16 (200°–213°20′).
        let found = between(&mut sky(), JD, JD + 20.0, &[EclipseKind::Solar]);
        assert_eq!(found.len(), 1);
        let e = &found[0];
        assert_eq!((e.sun.sign, e.sun.nakshatra), (Sign::Pisces, 27));
        assert!((e.sun.sidereal_lon - 355.8).abs() < 1e-6);
        assert_eq!((e.moon.sign, e.moon.nakshatra), (Sign::Libra, 16));
        assert!((e.moon.sidereal_lon - 203.0).abs() < 1e-6);

        // Tropikal-rasi kipinde burç tropikal boylamdan, nakshatra yine siderealden okunur:
        // Güneş 19,8° → Koç; Ay 227° → Akrep.
        let tropical = CalcSettings {
            zodiac: ZodiacMode::TropicalRasiSiderealNakshatra,
            ..CalcSettings::default()
        };
        let found =
            eclipses_between(&mut sky(), &tropical, JD, JD + 20.0, &[EclipseKind::Solar]).unwrap();
        let e = &found[0];
        assert_eq!((e.sun.sign, e.sun.nakshatra), (Sign::Aries, 27));
        assert_eq!((e.moon.sign, e.moon.nakshatra), (Sign::Scorpio, 16));
    }

    #[test]
    fn the_range_is_half_open_and_the_kinds_are_chosen() {
        let mut eph = sky();
        // Başlangıç dahil, bitiş hariç.
        let days = |found: Vec<EclipseFacts>| -> Vec<f64> {
            found.iter().map(|e| e.max_jd_ut - JD).collect()
        };
        assert_eq!(
            days(between(&mut eph, JD + 10.0, JD + 25.0, &EclipseKind::ALL)),
            [10.0]
        );
        assert_eq!(
            days(between(&mut eph, JD + 10.5, JD + 190.5, &EclipseKind::ALL)),
            [25.0, 190.0]
        );
        // Yalnızca seçilen tür; boş seçim boş liste.
        assert_eq!(
            days(between(&mut eph, JD, JD + 365.0, &[EclipseKind::Lunar])),
            [25.0, 205.0]
        );
        assert!(between(&mut eph, JD, JD + 365.0, &[]).is_empty());
        // Tutulması olmayan gökte liste boştur.
        assert!(between(&mut FakeEph::default(), JD, JD + 365.0, &EclipseKind::ALL).is_empty());
    }

    #[test]
    fn the_lower_bound_is_included_despite_the_engine_search_skip() {
        use ephemeris::EclipseKind::{Lunar, Solar};
        let mut eph = FakeEph {
            eclipses: vec![
                fake_eclipse(Solar, EngineType::Total, JD, 0.1),
                fake_eclipse(Lunar, EngineType::Partial, JD - 0.00005, 0.1),
            ],
            eclipse_skip_days: 0.0001,
            ..FakeEph::default()
        };
        let found = between(&mut eph, JD, JD + 1.0, &EclipseKind::ALL);
        let maxima: Vec<_> = found.iter().map(|e| (e.kind, e.max_jd_ut)).collect();
        assert_eq!(maxima, [(EclipseKind::Solar, JD)]);
    }

    #[test]
    fn a_fallback_position_marks_the_eclipse_as_low_precision() {
        let mut eph = FakeEph {
            moshier_bodies: vec![Body::Moon],
            ..sky()
        };
        let found = between(&mut eph, JD, JD + 20.0, &EclipseKind::ALL);
        assert!(found[0].low_precision);
    }

    #[test]
    fn the_range_must_be_ordered_and_inside_the_ephemeris() {
        let field = |from: f64, to: f64| match eclipses_between(
            &mut sky(),
            &CalcSettings::default(),
            from,
            to,
            &EclipseKind::ALL,
        ) {
            Err(CoreError::InvalidSearchInput(f)) => f,
            other => panic!("{other:?}"),
        };
        assert_eq!(field(JD, JD), "range");
        assert_eq!(field(JD + 1.0, JD), "range");
        assert_eq!(field(f64::NAN, JD), "range");
        assert_eq!(field(JD, f64::INFINITY), "range");
        assert_eq!(field(0.0, JD), "range");
    }

    /// Her aramada hata veren motor: ephemeris'in bittiği yer.
    struct Ended(FakeEph);

    impl Ephemeris for Ended {
        fn body(
            &mut self,
            jd_ut: f64,
            body: Body,
            zodiac: ephemeris::Zodiac,
        ) -> Result<ephemeris::BodyPosition, ephemeris::EphError> {
            self.0.body(jd_ut, body, zodiac)
        }
        fn ayanamsa(
            &mut self,
            jd_ut: f64,
            mode: ephemeris::SiderealMode,
        ) -> Result<ephemeris::Ayanamsa, ephemeris::EphError> {
            self.0.ayanamsa(jd_ut, mode)
        }
        fn houses(
            &mut self,
            jd_ut: f64,
            geo_lat: f64,
            geo_lon: f64,
            system: ephemeris::HouseSystem,
            zodiac: ephemeris::Zodiac,
        ) -> Result<ephemeris::Houses, ephemeris::EphError> {
            self.0.houses(jd_ut, geo_lat, geo_lon, system, zodiac)
        }
        fn sun_rise_set(
            &mut self,
            after_jd_ut: f64,
            event: ephemeris::RiseSet,
            geo_lat: f64,
            geo_lon: f64,
            disc: ephemeris::SunDisc,
        ) -> Result<Option<f64>, ephemeris::EphError> {
            self.0
                .sun_rise_set(after_jd_ut, event, geo_lat, geo_lon, disc)
        }
        fn next_eclipse(
            &mut self,
            _: f64,
            _: ephemeris::EclipseKind,
        ) -> Result<Option<ephemeris::Eclipse>, ephemeris::EphError> {
            Err(ephemeris::EphError::Calc("past the ephemeris".into()))
        }
        fn swe_version(&self) -> String {
            self.0.swe_version()
        }
    }

    #[test]
    fn an_engine_error_ends_the_list_only_at_the_edge_of_the_ephemeris() {
        let mut eph = Ended(FakeEph::default());
        let settings = CalcSettings::default();
        // Hesap aralığının son yılında: sonraki tutulma ephemeris'in dışındadır, liste boştur.
        let end = *JD_UT_RANGE.end();
        let found =
            eclipses_between(&mut eph, &settings, end - 100.0, end, &EclipseKind::ALL).unwrap();
        assert!(found.is_empty());
        // Başka her yerde hata hatadır.
        let err = eclipses_between(&mut eph, &settings, JD, JD + 100.0, &EclipseKind::ALL);
        assert!(matches!(err, Err(CoreError::Ephemeris(_))), "{err:?}");
    }
}
