//! Tutulmaların olay aramasındaki satırları (`SkyEventKind::SolarEclipse`, `LunarEclipse`).
//! Olayın anı en büyük evredir; burç ve nakshatra, yeni ay ve dolunay satırlarındaki gibi
//! Ay'ındır. Tür, Güneş'in yeri, yerel görünürlük ve doğum grahalarına yakınlık `EclipseFacts`
//! ve onun üstüne kurulan olgulardadır: `SkyEvent` değişmez.

use ephemeris::Ephemeris;

use super::facts::{eclipses_between, EclipseFacts, EclipseKind};
use crate::graha::Graha;
use crate::search::{SkyEvent, SkyEventKind};
use crate::settings::CalcSettings;
use crate::CoreError;

impl EclipseKind {
    /// Olay aramasındaki tür.
    pub fn event_kind(self) -> SkyEventKind {
        match self {
            Self::Solar => SkyEventKind::SolarEclipse,
            Self::Lunar => SkyEventKind::LunarEclipse,
        }
    }

    /// Olay türünün tutulma türü; tutulma olmayan olayda `None`.
    pub fn of_event(kind: SkyEventKind) -> Option<Self> {
        match kind {
            SkyEventKind::SolarEclipse => Some(Self::Solar),
            SkyEventKind::LunarEclipse => Some(Self::Lunar),
            _ => None,
        }
    }
}

impl EclipseFacts {
    /// Tutulmanın olay aramasındaki satırı.
    pub fn event(&self) -> SkyEvent {
        SkyEvent {
            kind: self.kind.event_kind(),
            jd_ut: self.max_jd_ut,
            grahas: vec![Graha::Sun, Graha::Moon],
            sign: Some(self.moon.sign),
            nakshatra: Some(self.moon.nakshatra),
            house: None,
        }
    }
}

/// `kinds` içindeki tutulma türlerinin `[from, to)` aralığındaki olayları, zaman sırasıyla.
/// Tutulma türü seçilmemişse motor çağrılmaz.
pub fn eclipse_events<E: Ephemeris + ?Sized>(
    eph: &mut E,
    settings: &CalcSettings,
    kinds: &[SkyEventKind],
    (from, to): (f64, f64),
) -> Result<Vec<SkyEvent>, CoreError> {
    let wanted: Vec<EclipseKind> = kinds
        .iter()
        .filter_map(|k| EclipseKind::of_event(*k))
        .collect();
    if wanted.is_empty() {
        return Ok(Vec::new());
    }
    Ok(eclipses_between(eph, settings, from, to, &wanted)?
        .iter()
        .map(EclipseFacts::event)
        .collect())
}

#[cfg(test)]
mod tests {
    use ephemeris::{EclipseKind as EngineKind, EclipseType as EngineType};

    use super::*;
    use crate::fake::{fake_eclipse, FakeEph};
    use crate::search::{event_chunks, event_search, EventSpec, EVENT_MAX_RANGE_DAYS};
    use crate::zodiac::Sign;

    const JD: f64 = 2_451_545.0;

    fn sky() -> FakeEph {
        FakeEph {
            eclipses: vec![
                fake_eclipse(EngineKind::Solar, EngineType::Total, JD + 10.0, 0.1),
                fake_eclipse(EngineKind::Lunar, EngineType::Partial, JD + 25.0, 0.1),
                fake_eclipse(EngineKind::Solar, EngineType::Annular, JD + 190.0, 0.1),
            ],
            ..FakeEph::default()
        }
    }

    fn spec(days: f64, kinds: &[SkyEventKind]) -> EventSpec {
        EventSpec {
            from_jd_ut: JD,
            to_jd_ut: JD + days,
            kinds: kinds.to_vec(),
            grahas: Vec::new(),
        }
    }

    fn search(spec: &EventSpec) -> Vec<SkyEvent> {
        event_search(&mut sky(), &CalcSettings::default(), spec, None).unwrap()
    }

    #[test]
    fn an_eclipse_is_an_event_at_its_maximum_with_the_place_of_the_moon() {
        let both = [SkyEventKind::SolarEclipse, SkyEventKind::LunarEclipse];
        let found = search(&spec(200.0, &both));
        let got: Vec<(SkyEventKind, f64)> = found.iter().map(|e| (e.kind, e.jd_ut - JD)).collect();
        assert_eq!(
            got,
            [
                (SkyEventKind::SolarEclipse, 10.0),
                (SkyEventKind::LunarEclipse, 25.0),
                (SkyEventKind::SolarEclipse, 190.0),
            ]
        );
        // El örneği (sahte Ay: 95° + 13,2°/gün tropikal, ayanamsa 24°). 10. gün: sidereal 203°
        // → Terazi, nakshatra 16. 25. gün: 95 + 330 − 24 = 401 → 41° → Boğa, nakshatra 4
        // (40°–53°20′).
        assert_eq!(
            (found[0].sign, found[0].nakshatra),
            (Some(Sign::Libra), Some(16))
        );
        assert_eq!(
            (found[1].sign, found[1].nakshatra),
            (Some(Sign::Taurus), Some(4))
        );
        for e in &found {
            assert_eq!(e.grahas, [Graha::Sun, Graha::Moon]);
            assert_eq!(e.house, None);
        }
        // Yalnızca istenen tür döner.
        let lunar = search(&spec(200.0, &[SkyEventKind::LunarEclipse]));
        assert_eq!(lunar.len(), 1);
        assert_eq!(lunar[0].kind, SkyEventKind::LunarEclipse);
    }

    #[test]
    fn eclipses_sort_among_the_other_events() {
        // Uzanım 85° ve günde 12,22° büyür: dolunay 95 / 12,22 = 7,77. gün, yeni ay 22,50. gün.
        let kinds = [
            SkyEventKind::SolarEclipse,
            SkyEventKind::NewMoon,
            SkyEventKind::FullMoon,
            SkyEventKind::LunarEclipse,
        ];
        let found = search(&spec(26.0, &kinds));
        let got: Vec<SkyEventKind> = found.iter().map(|e| e.kind).collect();
        assert_eq!(
            got,
            [
                SkyEventKind::FullMoon,
                SkyEventKind::SolarEclipse,
                SkyEventKind::NewMoon,
                SkyEventKind::LunarEclipse,
            ]
        );
    }

    #[test]
    fn eclipse_kinds_need_no_graha_and_no_chart_and_take_the_long_range() {
        let both = [SkyEventKind::SolarEclipse, SkyEventKind::LunarEclipse];
        for kind in both {
            assert!(!kind.uses_grahas());
            assert!(!kind.needs_natal());
        }
        // Graha seçimi ve açık harita olmadan geçerlidir; Ay yürüyüşü yapılmaz: aralık 120
        // yıla dek uzar ve dilimler beş yıllıktır.
        let long = spec(EVENT_MAX_RANGE_DAYS, &both);
        assert!(long.validate(false).is_ok());
        assert!(!long.involves_moon());
        assert_eq!(event_chunks(&long).len(), 24);
        // Bir tutulma yalnızca bir dilimde bulunur: 120 yılda yine üç olay.
        assert_eq!(search(&long).len(), 3);
    }

    #[test]
    fn the_engine_is_not_asked_when_no_eclipse_kind_is_chosen() {
        /// Tutulma aramasında panikleyen motor.
        struct NoEclipses(FakeEph);
        impl Ephemeris for NoEclipses {
            fn body(
                &mut self,
                jd_ut: f64,
                body: ephemeris::Body,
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
                _: EngineKind,
            ) -> Result<Option<ephemeris::Eclipse>, ephemeris::EphError> {
                panic!("the eclipse search must not run");
            }
            fn swe_version(&self) -> String {
                self.0.swe_version()
            }
        }
        let s = spec(40.0, &[SkyEventKind::NewMoon]);
        let found = event_search(
            &mut NoEclipses(FakeEph::default()),
            &CalcSettings::default(),
            &s,
            None,
        )
        .unwrap();
        assert_eq!(found.len(), 1);
    }
}
