//! Birim testleri için sahte ephemeris. Tropikal boylamlar `epoch` anında verilir ve
//! sabit hızla doğrusal ilerler; sidereal = tropikal − `ayanamsa`. Evler lagnadan eşit
//! 30°'lik cusp'lardır. Gün doğumu/batımı her gün aynı UT saatindedir. Tutulmalar konumlardan
//! türetilmez: test `eclipses` listesini verir (bkz. `FakeEph::eclipse_sight`).

use ephemeris::{
    Ayanamsa, Body, BodyPosition, Eclipse, EclipseKind, EclipseSight, EclipseType, EphError,
    Ephemeris, HouseSystem, Houses, Precision, RiseSet, SiderealMode, SunDisc, Zodiac,
};

use crate::zodiac::normalize;

/// `FakeEph::sunrises` verildiğinde doğuş aramasının ileriye baktığı süre (26 saat).
pub(crate) const FAKE_RISE_HORIZON_DAYS: f64 = 26.0 / 24.0;

pub(crate) struct FakeEph {
    /// (cisim, tropikal boylam, boylam hızı °/gün)
    pub positions: Vec<(Body, f64, f64)>,
    pub ayanamsa: f64,
    /// Tropikal lagna (`epoch` anında).
    pub asc: f64,
    /// Lagnanın hızı, °/gün; 0 ise lagna sabittir. Zaman çizelgesi testleri 360 verir.
    pub asc_speed: f64,
    pub precision: Precision,
    /// Yalnızca bu cisimler `Moshier` hassasiyetinde döner (`precision` ne olursa olsun).
    pub moshier_bodies: Vec<Body>,
    pub porphyry_fallback: bool,
    /// Son `houses` çağrısında istenen sistem.
    pub last_house_system: Option<HouseSystem>,
    /// Sahte gün doğumu ve batımı her gün `n + offset` anındadır (n tamsayı JD; JD n + 0.5
    /// UT gece yarısıdır). 0.67 ≈ 04:05 UT, 0.15 ≈ 15:36 UT.
    pub sunrise_offset: f64,
    pub sunset_offset: f64,
    /// Güneş hiç doğup batmıyor (kutup gecesi ya da gündüzü).
    pub polar: bool,
    /// `Some` ise gün doğumları yalnızca bu anlardır (`sunrise_offset` yok sayılır) ve arama,
    /// SE'nin yüksek enlem araması gibi, başlangıçtan en çok `FAKE_RISE_HORIZON_DAYS` ileriye
    /// bakar.
    pub sunrises: Option<Vec<f64>>,
    /// Konumların tanımlandığı an; boylam `lon + hız × (jd − epoch)` olarak ilerler.
    pub epoch: f64,
    /// Son `sun_rise_set` çağrısında istenen disk tanımı.
    pub last_sun_disc: Option<SunDisc>,
    /// Sahte tutulmalar; `next_eclipse` arama eşiğinden sonrakilerin ilkini döner,
    /// liste bitince `None`. Konumlarla tutarlı olmaları gerekmez.
    pub eclipses: Vec<Eclipse>,
    /// Arama eşiğine eklenen süre; varsayılan 0, Swiss Ephemeris için 0,0001 gün.
    pub eclipse_skip_days: f64,
    /// Tutulan cisim yalnızca bu aralıkta (uçlar dahil) ufkun üstündedir; varsayılan: her an.
    pub eclipse_body_up: (f64, f64),
    /// `eclipse_sight` çağrılarının sayısı (bütçe testleri).
    pub sight_calls: u32,
}

impl Default for FakeEph {
    fn default() -> Self {
        Self {
            positions: vec![
                (Body::Sun, 10.0, 0.98),
                (Body::Moon, 95.0, 13.2),
                (Body::Mercury, 20.0, 1.2),
                (Body::Venus, 40.0, 1.1),
                (Body::Mars, 200.0, 0.6),
                (Body::Jupiter, 250.0, -0.1),
                (Body::Saturn, 300.0, 0.05),
                (Body::MeanNode, 120.0, -0.053),
                (Body::TrueNode, 125.0, 0.01),
            ],
            ayanamsa: 24.0,
            asc: 70.0,
            asc_speed: 0.0,
            precision: Precision::SwissEph,
            moshier_bodies: Vec::new(),
            porphyry_fallback: false,
            last_house_system: None,
            sunrise_offset: 0.67,
            sunset_offset: 0.15,
            polar: false,
            sunrises: None,
            epoch: 2_451_545.0,
            last_sun_disc: None,
            eclipses: Vec::new(),
            eclipse_skip_days: 0.0,
            eclipse_body_up: (f64::NEG_INFINITY, f64::INFINITY),
            sight_calls: 0,
        }
    }
}

/// En büyük evresi `max` olan ve iki yana `half_days` gün süren sahte tutulma.
pub(crate) fn fake_eclipse(
    kind: EclipseKind,
    eclipse_type: EclipseType,
    max: f64,
    half_days: f64,
) -> Eclipse {
    Eclipse {
        kind,
        eclipse_type,
        max_jd_ut: max,
        begin_jd_ut: Some(max - half_days),
        end_jd_ut: Some(max + half_days),
    }
}

impl FakeEph {
    pub fn with(mut self, body: Body, lon: f64, speed: f64) -> Self {
        for p in &mut self.positions {
            if p.0 == body {
                p.1 = lon;
                p.2 = speed;
            }
        }
        self
    }

    fn in_frame(&self, tropical: f64, zodiac: Zodiac) -> f64 {
        match zodiac {
            Zodiac::Tropical => normalize(tropical),
            Zodiac::Sidereal(_) => normalize(tropical - self.ayanamsa),
        }
    }
}

impl Ephemeris for FakeEph {
    fn body(&mut self, jd_ut: f64, body: Body, zodiac: Zodiac) -> Result<BodyPosition, EphError> {
        let &(_, lon, speed) = self
            .positions
            .iter()
            .find(|p| p.0 == body)
            .ok_or_else(|| EphError::Calc(format!("fake: no {body:?}")))?;
        Ok(BodyPosition {
            lon: self.in_frame(lon + speed * (jd_ut - self.epoch), zodiac),
            lat: 0.0,
            distance_au: 1.0,
            lon_speed: speed,
            lat_speed: 0.0,
            dist_speed: 0.0,
            precision: if self.precision == Precision::Moshier
                || self.moshier_bodies.contains(&body)
            {
                Precision::Moshier
            } else {
                self.precision
            },
        })
    }

    fn ayanamsa(&mut self, _jd_ut: f64, _mode: SiderealMode) -> Result<Ayanamsa, EphError> {
        Ok(Ayanamsa {
            deg: self.ayanamsa,
            precision: Precision::SwissEph,
        })
    }

    fn houses(
        &mut self,
        jd_ut: f64,
        _geo_lat: f64,
        _geo_lon: f64,
        system: HouseSystem,
        zodiac: Zodiac,
    ) -> Result<Houses, EphError> {
        self.last_house_system = Some(system);
        let asc = self.in_frame(self.asc + self.asc_speed * (jd_ut - self.epoch), zodiac);
        let cusps: [f64; 12] = std::array::from_fn(|i| normalize(asc + 30.0 * i as f64));
        Ok(Houses {
            cusps,
            asc,
            mc: normalize(asc + 270.0),
            porphyry_fallback: self.porphyry_fallback,
        })
    }

    fn sun_rise_set(
        &mut self,
        after_jd_ut: f64,
        event: RiseSet,
        _geo_lat: f64,
        _geo_lon: f64,
        disc: SunDisc,
    ) -> Result<Option<f64>, EphError> {
        self.last_sun_disc = Some(disc);
        if self.polar {
            return Ok(None);
        }
        if let (RiseSet::Rise, Some(rises)) = (event, &self.sunrises) {
            return Ok(rises
                .iter()
                .copied()
                .find(|&t| t > after_jd_ut && t <= after_jd_ut + FAKE_RISE_HORIZON_DAYS));
        }
        let offset = match event {
            RiseSet::Rise => self.sunrise_offset,
            RiseSet::Set => self.sunset_offset,
        };
        // `after_jd_ut`'den kesinlikle sonraki ilk `n + offset`.
        Ok(Some((after_jd_ut - offset).floor() + 1.0 + offset))
    }

    fn next_eclipse(
        &mut self,
        after_jd_ut: f64,
        kind: EclipseKind,
    ) -> Result<Option<Eclipse>, EphError> {
        let threshold = after_jd_ut + self.eclipse_skip_days;
        Ok(self
            .eclipses
            .iter()
            .filter(|e| e.kind == kind && e.max_jd_ut > threshold)
            .min_by(|a, b| a.max_jd_ut.total_cmp(&b.max_jd_ut))
            .copied())
    }

    /// Büyüklük, listedeki tutulmanın en büyük evresinde 1'dir ve iki uca doğru doğrusal olarak
    /// 0'a iner; tutulma sürmüyorsa 0'dır. Yükseklik `eclipse_body_up` aralığında +30°, dışında
    /// −30°'dir. Gerçek motor gibi: güneş tutulmasının büyüklüğü Güneş ufkun altındayken 0'dır;
    /// ay tutulmasının büyüklüğü yerden bağımsızdır.
    fn eclipse_sight(
        &mut self,
        jd_ut: f64,
        kind: EclipseKind,
        _geo_lat: f64,
        _geo_lon: f64,
    ) -> Result<EclipseSight, EphError> {
        self.sight_calls += 1;
        let up = jd_ut >= self.eclipse_body_up.0 && jd_ut <= self.eclipse_body_up.1;
        let depth = self
            .eclipses
            .iter()
            .find_map(|e| {
                let (begin, end) = (e.begin_jd_ut?, e.end_jd_ut?);
                (e.kind == kind && (begin..=end).contains(&jd_ut)).then_some((e, begin, end))
            })
            .map_or(0.0, |(e, begin, end)| {
                let half = if jd_ut < e.max_jd_ut {
                    e.max_jd_ut - begin
                } else {
                    end - e.max_jd_ut
                };
                if half > 0.0 {
                    1.0 - (jd_ut - e.max_jd_ut).abs() / half
                } else {
                    1.0
                }
            });
        let hidden = kind == EclipseKind::Solar && !up;
        Ok(EclipseSight {
            magnitude: if hidden { 0.0 } else { depth },
            altitude_deg: if up { 30.0 } else { -30.0 },
        })
    }

    fn swe_version(&self) -> String {
        "fake-2.10".to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const JD: f64 = 2_451_545.0;

    fn sky() -> FakeEph {
        FakeEph {
            // Liste sırasız verilir: arama yine en yakın tutulmayı bulur.
            eclipses: vec![
                fake_eclipse(EclipseKind::Solar, EclipseType::Annular, JD + 190.0, 0.1),
                fake_eclipse(EclipseKind::Lunar, EclipseType::Partial, JD + 25.0, 0.1),
                fake_eclipse(EclipseKind::Solar, EclipseType::Total, JD + 10.0, 0.1),
            ],
            ..FakeEph::default()
        }
    }

    #[test]
    fn the_fake_eclipse_search_reads_the_list_in_time_order() {
        let mut eph = sky();
        let solar = |eph: &mut FakeEph, after: f64| {
            eph.next_eclipse(after, EclipseKind::Solar)
                .unwrap()
                .map(|e| (e.eclipse_type, e.max_jd_ut))
        };
        assert_eq!(solar(&mut eph, JD), Some((EclipseType::Total, JD + 10.0)));
        // En büyük evre anından başlayan arama sonrakine geçer.
        assert_eq!(
            solar(&mut eph, JD + 10.0),
            Some((EclipseType::Annular, JD + 190.0))
        );
        assert_eq!(solar(&mut eph, JD + 190.0), None);
        // Türler birbirine karışmaz.
        let lunar = eph.next_eclipse(JD, EclipseKind::Lunar).unwrap().unwrap();
        assert_eq!(lunar.max_jd_ut, JD + 25.0);
        // Varsayılan sahte gökte tutulma yoktur.
        let mut empty = FakeEph::default();
        assert_eq!(empty.next_eclipse(JD, EclipseKind::Solar), Ok(None));
    }

    #[test]
    fn the_fake_sight_peaks_at_the_maximum_and_follows_the_horizon() {
        let mut eph = sky();
        let sight = |eph: &mut FakeEph, kind, jd| eph.eclipse_sight(jd, kind, 0.0, 0.0).unwrap();
        let max = JD + 10.0;
        // El örneği: en büyük evrede 1; yarı yolda (0,05 gün) 0,5; uçlarda ve dışında 0. Jülyen
        // günü büyüklüğündeki bir sayıda 0,05 günün kayan nokta payı 1e-8 dolayındadır.
        assert_eq!(sight(&mut eph, EclipseKind::Solar, max).magnitude, 1.0);
        let half = sight(&mut eph, EclipseKind::Solar, max - 0.05).magnitude;
        assert!((half - 0.5).abs() < 1e-6, "{half}");
        assert!(
            sight(&mut eph, EclipseKind::Solar, max + 0.1)
                .magnitude
                .abs()
                < 1e-6
        );
        assert_eq!(
            sight(&mut eph, EclipseKind::Solar, max + 1.0).magnitude,
            0.0
        );
        assert_eq!(sight(&mut eph, EclipseKind::Solar, max).altitude_deg, 30.0);
        // Başka türün tutulması bu türün büyüklüğünü vermez.
        assert_eq!(sight(&mut eph, EclipseKind::Lunar, max).magnitude, 0.0);
        assert_eq!(eph.sight_calls, 6);

        // Tutulan cisim en büyük evreden sonra doğar: önce ufkun altındadır.
        eph.eclipse_body_up = (max + 0.02, f64::INFINITY);
        let before = sight(&mut eph, EclipseKind::Solar, max);
        assert_eq!((before.magnitude, before.altitude_deg), (0.0, -30.0));
        let after = sight(&mut eph, EclipseKind::Solar, max + 0.05);
        assert!((after.magnitude - 0.5).abs() < 1e-6);
        assert_eq!(after.altitude_deg, 30.0);
        // Ay tutulmasının büyüklüğü ufka bağlı değildir; yükseklik bağlıdır.
        let moon = sight(&mut eph, EclipseKind::Lunar, JD + 25.0);
        assert_eq!((moon.magnitude, moon.altitude_deg), (1.0, 30.0));
        eph.eclipse_body_up = (f64::INFINITY, f64::INFINITY);
        let moon = sight(&mut eph, EclipseKind::Lunar, JD + 25.0);
        assert_eq!((moon.magnitude, moon.altitude_deg), (1.0, -30.0));
    }
}
