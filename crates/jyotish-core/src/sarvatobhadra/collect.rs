//! Toplayıcı (K3): doğum ve geçiş grahalarının ızgaradaki yeri ve vedha vuruşları.
//!
//! Ayar, an ve konum denetimi `compute_chart`'ınkidir. Rapor lagna istemez: doğum saati
//! bilinmiyorsa (`input.time_known` yanlış) rapor yine döner ve `approximate` işaretini taşır
//! (K2). Sonuç saklanmaz (K1).

use ephemeris::Ephemeris;
use serde::{Deserialize, Serialize};

use crate::chart::compute_chart_for;
use crate::graha::Graha;
use crate::positions::{ChartInput, Positions};
use crate::settings::JD_UT_RANGE;
use crate::transit::compute_transits;
use crate::zodiac::nakshatra_pada;
use crate::CoreError;

use super::grid::{sbc_cell_of_nakshatra, SbcCellRef};
use super::nakshatra28::{nakshatra28, ABHIJIT_NUMBER};
use super::vedha::{vedha_of, VedhaHit, SARVATOBHADRA_METHOD};

/// Bir grahanın girdisi: `(graha, sidereal boylam, hız °/gün)`.
pub type SbcPoint = (Graha, f64, f64);

/// Bir grahanın ızgaradaki yeri.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct SbcPlacement {
    pub graha: Graha,
    /// 28'li numara, 1..=28.
    pub nakshatra: u8,
    pub cell: SbcCellRef,
    /// 27'li bölümün padası; Abhijit'te yoktur (D3).
    pub pada: Option<u8>,
    pub retrograde: bool,
}

/// Bir geçiş grahasının verdiği vedhalar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct SbcVedha {
    pub graha: Graha,
    /// Grahanın durduğu 28'li nakshatra.
    pub from: u8,
    /// Karşı, sağ, sol sırasında üçü birden.
    pub hits: Vec<VedhaHit>,
    /// Vurulan nakshatra hücrelerindeki doğum grahaları, `Graha::ALL` sırasında.
    pub natal_hit: Vec<Graha>,
}

/// Sarvatobhadra raporu.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct Sarvatobhadra {
    /// Dokuz doğum grahası, `Graha::ALL` sırasında.
    pub natal: Vec<SbcPlacement>,
    /// Geçiş anı verildiyse dokuz geçiş grahası, `Graha::ALL` sırasında.
    pub transit: Option<Vec<SbcPlacement>>,
    pub transit_jd_ut: Option<f64>,
    /// Geçiş grahalarının vedhaları; düğümler de verir.
    pub vedha: Vec<SbcVedha>,
    /// Doğum saati bilinmiyor.
    pub approximate: bool,
    pub method: String,
}

fn place(graha: Graha, sidereal_lon: f64, speed: f64) -> Option<SbcPlacement> {
    let nakshatra = nakshatra28(sidereal_lon);
    let (_, pada) = nakshatra_pada(sidereal_lon);
    Some(SbcPlacement {
        graha,
        nakshatra,
        cell: sbc_cell_of_nakshatra(nakshatra)?,
        pada: (nakshatra != ABHIJIT_NUMBER).then_some(pada),
        retrograde: speed < 0.0,
    })
}

fn placements(grahas: &[SbcPoint]) -> Vec<SbcPlacement> {
    grahas
        .iter()
        .filter_map(|(graha, lon, speed)| place(*graha, *lon, *speed))
        .collect()
}

/// Rapor. `natal` ve geçiş üçlüleri `(graha, sidereal boylam, hız)`; `transit` anın UT Jülyen
/// günüyle birlikte verilir.
pub fn sarvatobhadra(
    natal: &[SbcPoint],
    transit: Option<(f64, &[SbcPoint])>,
    approximate: bool,
) -> Sarvatobhadra {
    let natal = placements(natal);
    let transit_placements = transit.map(|(_, grahas)| placements(grahas));
    let vedha = transit_placements
        .iter()
        .flatten()
        // Vedhayı yalnızca geçiş grahaları verir (D16); düğümler de verir ve her graha üçünü
        // birden verir. Vurulan doğum grahaları yolun değil, hedeflerin nakshatralarındandır.
        .map(|p| {
            let hits = vedha_of(p.nakshatra);
            let natal_hit = natal
                .iter()
                .filter(|n| hits.iter().any(|h| h.nakshatra == n.nakshatra))
                .map(|n| n.graha)
                .collect();
            SbcVedha {
                graha: p.graha,
                from: p.nakshatra,
                hits,
                natal_hit,
            }
        })
        .collect();
    Sarvatobhadra {
        natal,
        transit: transit_placements,
        transit_jd_ut: transit.map(|(jd, _)| jd),
        vedha,
        approximate,
        method: SARVATOBHADRA_METHOD.to_owned(),
    }
}

/// `compute_sarvatobhadra` komutunun hesabı. `transit_jd_ut` verilirse o anın dokuz grahası
/// haritanın ayarlarıyla hesaplanır ve vedhaları rapora girer. Geçiş anı, ephemeris sorulmadan
/// önce denetlenir; hatası yalnızca alan adını taşır.
pub fn compute_sarvatobhadra<E: Ephemeris + ?Sized>(
    eph: &mut E,
    input: &ChartInput,
    transit_jd_ut: Option<f64>,
) -> Result<Sarvatobhadra, CoreError> {
    if transit_jd_ut.is_some_and(|jd| !JD_UT_RANGE.contains(&jd)) {
        return Err(CoreError::InvalidTransitInput("transit_jd_ut"));
    }
    let chart = compute_chart_for(eph, input)?;
    let positions = Positions::from(&chart);
    let natal: Vec<SbcPoint> = positions
        .grahas
        .iter()
        .map(|g| (g.graha, g.sidereal_lon, g.speed))
        .collect();
    let transit: Option<(f64, Vec<SbcPoint>)> = match transit_jd_ut {
        Some(jd) => {
            let snapshot = compute_transits(eph, jd, &input.settings, &chart.bhavas)?;
            let grahas = snapshot
                .grahas
                .iter()
                .map(|g| (g.graha, g.sidereal_lon, g.speed))
                .collect();
            Some((jd, grahas))
        }
        None => None,
    };
    Ok(sarvatobhadra(
        &natal,
        transit.as_ref().map(|(jd, g)| (*jd, g.as_slice())),
        !input.time_known,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::FakeEph;
    use crate::sarvatobhadra::vedha::VedhaDirection;
    use crate::settings::{CalcSettings, ZodiacMode};
    use ephemeris::Body;
    use Graha::*;

    const JD: f64 = 2_451_545.0;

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

    fn placement(report: &Sarvatobhadra, graha: Graha) -> &SbcPlacement {
        report
            .natal
            .iter()
            .find(|p| p.graha == graha)
            .unwrap_or_else(|| panic!("{graha:?}"))
    }

    #[test]
    fn natal_grahas_land_in_the_cells_of_their_nakshatras() {
        // FakeEph (ayanamsa 24°): sidereal Güneş 346°, Ay 71°, Mars 176°, Merkür 356°,
        // Jüpiter 226°, Venüs 16°, Satürn 276°, Rahu 96°, Ketu 276°. 28'li numaralar 20'ye
        // kadar 27'liyle aynıdır; 276° Abhijit'in başından (276°40′) öncedir, yani Uttara
        // Ashadha'dır (21).
        let mut eph = FakeEph::default();
        let got = compute_sarvatobhadra(&mut eph, &input(CalcSettings::default(), true), None)
            .expect("rapor");
        assert_eq!(got.natal.len(), 9);
        let order: Vec<Graha> = got.natal.iter().map(|p| p.graha).collect();
        assert_eq!(order, Graha::ALL);
        // (graha, 28'li numara, satır, sütun, 27'li pada, retro)
        let want = [
            (Sun, 27u8, 5u8, 1u8, 4u8, false), // Uttara Bhadrapada
            (Moon, 6, 1, 5, 2, false),         // Ardra
            (Mars, 14, 6, 9, 1, false),        // Chitra
            (Mercury, 28, 4, 1, 3, false),     // Revati
            (Jupiter, 17, 9, 8, 4, true),      // Anuradha, hız −0,1
            (Venus, 2, 2, 1, 1, false),        // Bharani
            (Saturn, 21, 9, 4, 3, false),      // Uttara Ashadha
            (Rahu, 8, 1, 7, 1, true),          // Pushya, ortalama düğüm −0,053
            (Ketu, 21, 9, 4, 3, true),         // Uttara Ashadha
        ];
        for (graha, n, row, col, pada, retrograde) in want {
            let p = placement(&got, graha);
            assert_eq!(
                (p.nakshatra, p.cell.row, p.cell.col, p.pada, p.retrograde),
                (n, row, col, Some(pada), retrograde),
                "{graha:?}"
            );
        }
        assert_eq!(got.transit, None);
        assert_eq!(got.transit_jd_ut, None);
        assert!(got.vedha.is_empty());
        assert!(!got.approximate);
        assert_eq!(got.method, "sarvatobhadra.grid_v2");

        // Abhijit'te duran graha: tropikal 302° → sidereal 278°, 276°40′ ile 280°53′20″
        // arasında. 27'li bölüm Uttara Ashadha'nın 4. padasını verir; 28'li bölümde pada yoktur.
        let mut abhijit = FakeEph::default().with(Body::Saturn, 302.0, 0.05);
        let got = compute_sarvatobhadra(&mut abhijit, &input(CalcSettings::default(), true), None)
            .expect("rapor");
        let saturn = placement(&got, Saturn);
        assert_eq!(saturn.nakshatra, ABHIJIT_NUMBER);
        assert_eq!((saturn.cell.row, saturn.cell.col), (9, 3));
        assert_eq!(saturn.pada, None);
    }

    #[test]
    fn every_transit_graha_gives_three_vedhas_and_the_nodes_give_them_too() {
        let mut eph = FakeEph::default();
        let got = compute_sarvatobhadra(
            &mut eph,
            &input(CalcSettings::default(), true),
            Some(JD + 10.0),
        )
        .expect("rapor");
        assert_eq!(got.transit_jd_ut, Some(JD + 10.0));
        let transit = got.transit.as_ref().expect("geçiş");
        assert_eq!(transit.len(), 9);
        // On gün sonra: Ay 203° Vishakha (16), Güneş 355,8° Revati (28), Venüs 27° Krittika (3),
        // Merkür 8° Ashwini (1), Mars 182° Chitra (14), Jüpiter 225° Anuradha (17), Satürn
        // 276,5° Uttara Ashadha (21), Rahu 95,47° Pushya (8), Ketu 275,47° Uttara Ashadha (21).
        let at = |g: Graha| {
            transit
                .iter()
                .find(|p| p.graha == g)
                .unwrap_or_else(|| panic!("{g:?}"))
                .nakshatra
        };
        assert_eq!(
            [
                at(Sun),
                at(Moon),
                at(Mars),
                at(Mercury),
                at(Jupiter),
                at(Venus),
                at(Saturn),
                at(Rahu),
                at(Ketu)
            ],
            [28, 16, 14, 1, 17, 3, 21, 8, 21]
        );
        // Vedhayı yalnızca geçiş grahaları verir (D16); dokuzu da verir, düğümler dahil.
        let givers: Vec<Graha> = got.vedha.iter().map(|v| v.graha).collect();
        assert_eq!(givers, Graha::ALL.to_vec());
        for v in &got.vedha {
            assert_eq!(v.from, at(v.graha), "{:?}", v.graha);
            assert_eq!(v.hits.len(), 3, "{:?}", v.graha);
        }
        // Ay Vishakha'dadır (16) ve düz gider: karşısı Dhanishta (24), sağı Krittika (3),
        // solu Anuradha'dır (17). Sağ köşegeni altı iç hücreden geçer, sol köşegeni
        // tek adımdır: Vishakha güney kenarının ucundadır.
        let moon = &got.vedha[1];
        assert_eq!(moon.graha, Moon);
        assert!(!transit[1].retrograde);
        assert_eq!(
            moon.hits,
            vec![
                VedhaHit {
                    direction: VedhaDirection::Front,
                    nakshatra: 24,
                    path: Vec::new(),
                },
                VedhaHit {
                    direction: VedhaDirection::Right,
                    nakshatra: 3,
                    path: vec![
                        SbcCellRef { row: 7, col: 8 },
                        SbcCellRef { row: 6, col: 7 },
                        SbcCellRef { row: 5, col: 6 },
                        SbcCellRef { row: 4, col: 5 },
                        SbcCellRef { row: 3, col: 4 },
                        SbcCellRef { row: 2, col: 3 },
                    ],
                },
                VedhaHit {
                    direction: VedhaDirection::Left,
                    nakshatra: 17,
                    path: Vec::new(),
                },
            ]
        );
        let of = |g: Graha| {
            got.vedha
                .iter()
                .find(|v| v.graha == g)
                .unwrap_or_else(|| panic!("{g:?}"))
        };
        // Anuradha (17) batı kenarındadır: karşısı Ashlesha (9), sağı Vishakha (16), solu
        // Bharani'dir (2). Doğum Venüs'ü Bharani'dedir, öteki iki hücre boştur.
        let jupiter = of(Jupiter);
        assert_eq!(
            jupiter
                .hits
                .iter()
                .map(|h| (h.direction, h.nakshatra))
                .collect::<Vec<(VedhaDirection, u8)>>(),
            [
                (VedhaDirection::Front, 9),
                (VedhaDirection::Right, 16),
                (VedhaDirection::Left, 2)
            ]
        );
        assert_eq!(jupiter.natal_hit, vec![Venus]);
        // Ortalama düğüm her zaman geri gider; işareti raporda durur ama vedhayı değiştirmez:
        // Rahu Pushya'dan (8) karşıya Jyeshtha'yı (18), sağa Shatabhisha'yı (25), sola
        // Purva Phalguni'yi (11) vurur.
        let rahu_place = transit.iter().find(|p| p.graha == Rahu).expect("Rahu");
        assert!(rahu_place.retrograde);
        assert_eq!(
            of(Rahu)
                .hits
                .iter()
                .map(|h| (h.direction, h.nakshatra))
                .collect::<Vec<(VedhaDirection, u8)>>(),
            [
                (VedhaDirection::Front, 18),
                (VedhaDirection::Right, 25),
                (VedhaDirection::Left, 11)
            ]
        );
        // Ketu Uttara Ashadha'dadır (21): karşısı Mrigashira (5), sağı Uttara Phalguni (12),
        // solu Purva Bhadrapada'dır (26).
        assert_eq!(
            of(Ketu)
                .hits
                .iter()
                .map(|h| (h.direction, h.nakshatra))
                .collect::<Vec<(VedhaDirection, u8)>>(),
            [
                (VedhaDirection::Front, 5),
                (VedhaDirection::Right, 12),
                (VedhaDirection::Left, 26)
            ]
        );
    }

    #[test]
    fn a_transit_graha_walks_both_diagonals_and_names_the_natal_grahas_it_strikes() {
        // Jüpiter tropikal 69° → sidereal 45°, Rohini (4; 40°–53°20′), hızı −0,1: retro.
        // Merkür tropikal 28° → sidereal 4°, Ashwini (1). Satürn tropikal 214° → sidereal
        // 190°, Swati (15), hızı artı: düz gider.
        // Rohini doğu kenarındadır: karşısı Abhijit (22), sağ köşegeni "u" ünlüsünden geçip
        // Ashwini'ye (1), sol köşegeni beş iç hücreden geçip Swati'ye (15) varır. Geçiş anı
        // doğum anıdır: doğum Merkür'ü Ashwini'de, doğum Satürn'ü Swati'dedir, Abhijit boştur.
        let mut eph = FakeEph::default()
            .with(Body::Jupiter, 69.0, -0.1)
            .with(Body::Mercury, 28.0, 1.0)
            .with(Body::Saturn, 214.0, 0.05);
        let got = compute_sarvatobhadra(&mut eph, &input(CalcSettings::default(), true), Some(JD))
            .expect("rapor");
        let of = |g: Graha| {
            got.vedha
                .iter()
                .find(|v| v.graha == g)
                .unwrap_or_else(|| panic!("{g:?}"))
        };
        let jupiter = of(Jupiter);
        assert_eq!(jupiter.from, 4);
        assert_eq!(
            jupiter.hits,
            vec![
                VedhaHit {
                    direction: VedhaDirection::Front,
                    nakshatra: 22,
                    path: Vec::new(),
                },
                VedhaHit {
                    direction: VedhaDirection::Right,
                    nakshatra: 1,
                    path: vec![SbcCellRef { row: 2, col: 2 }],
                },
                VedhaHit {
                    direction: VedhaDirection::Left,
                    nakshatra: 15,
                    path: vec![
                        SbcCellRef { row: 2, col: 4 },
                        SbcCellRef { row: 3, col: 5 },
                        SbcCellRef { row: 4, col: 6 },
                        SbcCellRef { row: 5, col: 7 },
                        SbcCellRef { row: 6, col: 8 },
                    ],
                },
            ]
        );
        // `Graha::ALL` sırasında: Merkür Satürn'den öncedir. Yoldaki iç hücreler doğum
        // grahası saymaz: vurulan grahalar yalnızca hedef nakshatralardandır.
        assert_eq!(jupiter.natal_hit, vec![Mercury, Saturn]);
        // Düz giden Satürn de üçünü verir: Swati'den (15) karşıya Shatabhisha (25), sağa
        // Rohini (4), sola Jyeshtha (18). Rohini'de doğum Jüpiter'i durur.
        let saturn = of(Saturn);
        assert_eq!(saturn.from, 15);
        assert!(
            !got.transit
                .as_ref()
                .expect("geçiş")
                .iter()
                .find(|p| p.graha == Saturn)
                .expect("Satürn")
                .retrograde
        );
        assert_eq!(
            saturn
                .hits
                .iter()
                .map(|h| (h.direction, h.nakshatra))
                .collect::<Vec<(VedhaDirection, u8)>>(),
            [
                (VedhaDirection::Front, 25),
                (VedhaDirection::Right, 4),
                (VedhaDirection::Left, 18)
            ]
        );
        assert_eq!(saturn.natal_hit, vec![Jupiter]);
    }

    #[test]
    fn the_collector_follows_the_chart_and_checks_the_moment_first() {
        let mut eph = FakeEph::default();
        let s = CalcSettings::default();
        // Geçiş anı haritadan önce denetlenir; hata yalnızca alan adını taşır.
        let mut bad = input(s.clone(), true);
        bad.lat = 91.0;
        for jd in [f64::NAN, f64::INFINITY, 0.0, 1e9] {
            assert_eq!(
                compute_sarvatobhadra(&mut eph, &bad, Some(jd)),
                Err(CoreError::InvalidTransitInput("transit_jd_ut"))
            );
        }
        assert_eq!(
            compute_sarvatobhadra(&mut eph, &bad, None),
            Err(CoreError::InvalidLocation {
                lat: 91.0,
                lon: 29.0
            })
        );
        // Doğum saati bilinmiyor: rapor yine döner (lagna gerekmez, K2), yerleşim değişmez.
        let known = compute_sarvatobhadra(&mut eph, &input(s.clone(), true), None).expect("rapor");
        let unknown =
            compute_sarvatobhadra(&mut eph, &input(s.clone(), false), None).expect("rapor");
        assert!(unknown.approximate);
        assert_eq!(unknown.natal, known.natal);
        // Tropikal-rasi kipinde yerleşim aynıdır: nakshatra her zaman sidereal boylamdandır.
        let tropical = CalcSettings {
            zodiac: ZodiacMode::TropicalRasiSiderealNakshatra,
            ..s.clone()
        };
        let t = compute_sarvatobhadra(&mut eph, &input(tropical, true), None).expect("rapor");
        assert_eq!(t.natal, known.natal);
        // Sayı prashnası grahaları değiştirmez.
        let mut numbered = input(s, true);
        numbered.lagna_number = Some(30);
        assert_eq!(
            compute_sarvatobhadra(&mut eph, &numbered, None),
            Ok(known.clone())
        );
        // Geçiş anı verilmezse geçiş de vedha da yoktur.
        assert_eq!((known.transit, known.transit_jd_ut), (None, None));
        assert!(known.vedha.is_empty());
    }
}
