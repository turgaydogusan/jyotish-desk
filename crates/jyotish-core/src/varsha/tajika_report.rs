//! Varshaphala raporunun Tajika bölümü (yol haritası §4.14, Plan 28): dönüş anının gündüz ya da
//! gece oluşu, yıl lordu dökümü ve sahamlar. Yıllık haritadan ve yılın lagna olgularından saf
//! olarak türetilir; lagnaya bağlıdır, dolayısıyla doğum saati bilinmiyorsa verilmez (K2).

use serde::{Deserialize, Serialize};

use crate::chart::Chart;

use super::muntha::YearFacts;
use super::saham::{sahams, Saham};
use super::tajika::is_day_chart;
use super::year_lord::{year_lord, YearLord};

/// `TajikaReport::method`: yıl lordu ve saham okumalarının kimliği.
pub const TAJIKA_METHOD: &str = "varsha.tajika_v1";

/// Yıllık haritanın Tajika olguları.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct TajikaReport {
    /// Dönüş anında Güneş yıllık haritanın ufkunun üstündeydi.
    pub day: bool,
    pub year_lord: YearLord,
    /// On iki saham, tablo sırasında.
    pub sahams: Vec<Saham>,
    pub method: String,
}

/// Yıllık haritanın Tajika bölümü. Boylamlar haritanın rasi çerçevesinden okunur (K5).
pub fn tajika_report(annual: &Chart, facts: &YearFacts) -> TajikaReport {
    let lons: [f64; 7] = std::array::from_fn(|i| annual.grahas[i].lon);
    let lagna = annual.lagna.lon;
    let day = is_day_chart(lagna, lons[0]);
    TajikaReport {
        day,
        year_lord: year_lord(facts, &lons, day),
        sahams: sahams(lagna, &lons, day),
        method: TAJIKA_METHOD.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::FakeEph;
    use crate::positions::ChartInput;
    use crate::settings::{CalcSettings, ZodiacMode};
    use crate::varsha::{
        compute_varsha, SahamId, VarshaYear, YearOffice, SIDEREAL_YEAR_DAYS, TAJIKA_GRAHAS,
    };
    use crate::zodiac::Sign;
    use ephemeris::Body;

    const JD: f64 = 2_451_545.0;

    /// Güneş tam bir sidereal yılda döner; lagna günde bir tur atar.
    fn eph() -> FakeEph {
        FakeEph {
            asc_speed: 360.0,
            ..FakeEph::default().with(Body::Sun, 10.0, 360.0 / SIDEREAL_YEAR_DAYS)
        }
    }

    fn input(settings: CalcSettings, time_known: bool) -> ChartInput {
        ChartInput {
            jd_ut: JD,
            lat: 41.0,
            lon: 29.0,
            settings,
            time_known,
            lagna_number: None,
        }
    }

    #[test]
    fn the_report_reads_day_or_night_the_year_lord_and_the_sahams_from_the_annual_chart() {
        let mut eph = eph();
        let r = compute_varsha(
            &mut eph,
            &input(CalcSettings::default(), true),
            VarshaYear::Age(3),
            None,
        )
        .unwrap();
        let (chart, facts) = (r.chart.as_ref().unwrap(), r.facts.unwrap());
        let t = r.tajika.as_ref().expect("tajika");
        assert_eq!(t.method, TAJIKA_METHOD);
        assert_eq!(t, &tajika_report(chart, &facts));
        // Yıllık lagna sidereal 322,87° (Kova); Güneş doğum boylamında, sidereal 346° (Balık):
        // lagnadan 23,13° ileride, ufkun altında → gece.
        assert_eq!(chart.lagna.sign, Sign::Aquarius);
        assert_eq!(chart.grahas[0].sign, Sign::Pisces);
        assert!(!t.day);
        // Rapor, yıllık haritanın boylamlarından saf fonksiyonların verdiğidir.
        let lons: [f64; 7] = std::array::from_fn(|i| chart.grahas[i].lon);
        assert_eq!(
            std::array::from_fn::<_, 7, _>(|i| chart.grahas[i].graha),
            TAJIKA_GRAHAS
        );
        assert_eq!(t.year_lord, year_lord(&facts, &lons, false));
        assert_eq!(t.sahams, sahams(chart.lagna.lon, &lons, false));
        assert_eq!(t.sahams.len(), 12);
        // Muntha lordu ilk adaydır ve ilk görevi tutar; seçilen lord adaylardan biridir.
        let first = &t.year_lord.candidates[0];
        assert_eq!(
            (first.graha, first.offices[0]),
            (facts.muntha.lord, YearOffice::MunthaLord)
        );
        assert!(t
            .year_lord
            .candidates
            .iter()
            .any(|c| c.graha == t.year_lord.lord));
        // Gece: Punya = Güneş − Ay + lagna biçimindedir.
        let punya = t.sahams.iter().find(|s| s.id == SahamId::Punya).unwrap();
        assert!(punya.swapped);
    }

    #[test]
    fn without_a_birth_time_there_is_no_tajika_section() {
        let mut eph = eph();
        let r = compute_varsha(
            &mut eph,
            &input(CalcSettings::default(), false),
            VarshaYear::Age(3),
            None,
        )
        .unwrap();
        assert_eq!((r.chart.is_none(), r.facts, &r.tajika), (true, None, &None));
    }

    #[test]
    fn tropical_rasi_mode_reads_the_signs_in_the_rasi_frame() {
        let mut eph = eph();
        let sidereal = compute_varsha(
            &mut eph,
            &input(CalcSettings::default(), true),
            VarshaYear::Age(3),
            None,
        )
        .unwrap();
        let settings = CalcSettings {
            zodiac: ZodiacMode::TropicalRasiSiderealNakshatra,
            ..CalcSettings::default()
        };
        let tropical =
            compute_varsha(&mut eph, &input(settings, true), VarshaYear::Age(3), None).unwrap();
        let (s, t) = (sidereal.tajika.unwrap(), tropical.tajika.unwrap());
        // Gündüz-gece çerçeveye bağlı değildir (iki boylam birlikte kayar).
        assert_eq!(s.day, t.day);
        // Sahamın boylamı çerçeveyle birlikte ayanamsa (24°) kadar kayar; 30° kuralı aynı kalır.
        for (a, b) in s.sahams.iter().zip(&t.sahams) {
            assert_eq!((a.id, a.swapped, a.shifted), (b.id, b.swapped, b.shifted));
            assert!(
                ((b.lon - a.lon).rem_euclid(360.0) - 24.0).abs() < 1e-6,
                "{:?}",
                a.id
            );
            assert_eq!(b.sign, Sign::of(b.lon));
        }
        // Adayların lagnaya sayımı da tropikal burçlardandır.
        let tropical_chart = tropical.chart.unwrap();
        for c in &t.year_lord.candidates {
            let sign = tropical_chart.grahas[c.graha as usize].sign;
            assert_eq!(c.lagna_house, sign.house_from(tropical_chart.lagna.sign));
        }
    }
}
