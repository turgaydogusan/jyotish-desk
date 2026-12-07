//! Tutulmanın doğum grahalarına yakınlığı (yol haritası §4.12 "harita açıksa doğum grahalarına
//! yakınlık"). Olgudur: hangi doğum grahası tutulma eksenine kaç derece uzakta. Hüküm ve
//! sıralama yoktur.
//!
//! Tutulma ekseni Güneş'in ve Ay'ın en büyük evredeki sidereal boylamlarıdır. Güneş
//! tutulmasında ikisi kavuşmuştur: yakınlık Güneş'in boylamına göre ölçülür. Ay tutulmasında
//! karşı karşıyadırlar: yakınlık hangisine yakınsa ona göre ölçülür. Doğum boylamları yalnızca
//! bellekte kullanılır; sonuca boylam yazılmaz, yalnızca ayrılık yazılır.

use serde::{Deserialize, Serialize};

use super::facts::{EclipseFacts, EclipseKind};
use crate::graha::Graha;
use crate::positions::Positions;
use crate::zodiac::angular_distance;

/// Yakınlık orbu, derece (uçlar dahil). Tek okuma (Y5); sahibin onayını bekler.
pub const ECLIPSE_NATAL_ORB_DEG: f64 = 3.0;

/// Bir doğum grahasının tutulma eksenine yakınlığı.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct NatalContact {
    /// Doğum grahası.
    pub graha: Graha,
    /// Yakın olduğu uç: `Sun` ya da `Moon`.
    pub luminary: Graha,
    /// Sidereal boylamca ayrılık, derece, [0, orb].
    pub separation_deg: f64,
}

/// Tutulma eksenine `ECLIPSE_NATAL_ORB_DEG` içinde olan doğum grahaları, `Graha::ALL` sırasıyla.
pub fn natal_contacts(facts: &EclipseFacts, natal: &Positions) -> Vec<NatalContact> {
    let ends: &[(Graha, f64)] = match facts.kind {
        EclipseKind::Solar => &[(Graha::Sun, facts.sun.sidereal_lon)],
        EclipseKind::Lunar => &[
            (Graha::Moon, facts.moon.sidereal_lon),
            (Graha::Sun, facts.sun.sidereal_lon),
        ],
    };
    natal
        .grahas
        .iter()
        .filter_map(|p| {
            // Ay tutulmasında uçlar 180° ayrıdır: bir graha en çok birine yakındır.
            ends.iter()
                .map(|&(luminary, lon)| (luminary, angular_distance(p.sidereal_lon, lon)))
                .filter(|(_, d)| *d <= ECLIPSE_NATAL_ORB_DEG)
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .map(|(luminary, separation_deg)| NatalContact {
                    graha: p.graha,
                    luminary,
                    separation_deg,
                })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::eclipse::{EclipseType, LuminaryPlace};
    use crate::zodiac::{nakshatra_pada, Sign};

    fn place(lon: f64) -> LuminaryPlace {
        LuminaryPlace {
            sign: Sign::of(lon),
            nakshatra: nakshatra_pada(lon).0,
            sidereal_lon: lon,
        }
    }

    fn eclipse(kind: EclipseKind, sun: f64, moon: f64) -> EclipseFacts {
        EclipseFacts {
            kind,
            eclipse_type: EclipseType::Partial,
            max_jd_ut: 2_451_545.0,
            begin_jd_ut: Some(2_451_544.9),
            end_jd_ut: Some(2_451_545.1),
            sun: place(sun),
            moon: place(moon),
            low_precision: false,
        }
    }

    fn got(facts: &EclipseFacts, lons: [f64; 9]) -> Vec<(Graha, Graha, f64)> {
        natal_contacts(facts, &Positions::synthetic(None, lons))
            .into_iter()
            .map(|c| (c.graha, c.luminary, (c.separation_deg * 1e6).round() / 1e6))
            .collect()
    }

    #[test]
    fn a_solar_eclipse_touches_the_grahas_near_the_sun() {
        // Güneş tutulması 100°'de (Ay 100,4°). Doğum: Güneş 101,5° (1,5°), Ay 97° (3°: uç
        // dahil), Mars 103,1° (3,1°: dışarıda), Merkür 280° (karşı uç: sayılmaz), ötekiler uzak.
        let facts = eclipse(EclipseKind::Solar, 100.0, 100.4);
        let lons = [101.5, 97.0, 103.1, 280.0, 10.0, 40.0, 200.0, 330.0, 150.0];
        assert_eq!(
            got(&facts, lons),
            [
                (Graha::Sun, Graha::Sun, 1.5),
                (Graha::Moon, Graha::Sun, 3.0),
            ]
        );
        // Ay'ın boylamı güneş tutulmasında ayrı bir uç değildir: 100,4° + 3° = 103,4°'deki
        // graha Ay'a 3° uzaktadır ama Güneş'e 3,4°: sayılmaz.
        let lons = [103.4, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
        assert!(got(&facts, lons).is_empty());
    }

    #[test]
    fn a_lunar_eclipse_touches_the_grahas_near_either_end() {
        // Ay tutulması: Ay 10°, Güneş 190°. Doğum: Güneş 12° (Ay ucuna 2°), Ay 188,5° (Güneş
        // ucuna 1,5°), Mars 359° (Ay ucuna 11° değil: 360°'yi aşarak 11°; dışarıda), Merkür
        // 8,25° (Ay ucuna 1,75°), Satürn 193° (Güneş ucuna 3°).
        let facts = eclipse(EclipseKind::Lunar, 190.0, 10.0);
        let lons = [12.0, 188.5, 359.0, 8.25, 100.0, 60.0, 193.0, 250.0, 70.0];
        assert_eq!(
            got(&facts, lons),
            [
                (Graha::Sun, Graha::Moon, 2.0),
                (Graha::Moon, Graha::Sun, 1.5),
                (Graha::Mercury, Graha::Moon, 1.75),
                (Graha::Saturn, Graha::Sun, 3.0),
            ]
        );
    }

    #[test]
    fn the_separation_wraps_around_the_start_of_the_zodiac() {
        // Güneş tutulması 359°'de; doğum Jüpiter'i 1,5°'de: ayrılık 2,5°.
        let facts = eclipse(EclipseKind::Solar, 359.0, 359.2);
        let lons = [100.0, 100.0, 100.0, 100.0, 1.5, 100.0, 100.0, 100.0, 100.0];
        assert_eq!(got(&facts, lons), [(Graha::Jupiter, Graha::Sun, 2.5)]);
        // Yakın graha yoksa liste boştur.
        assert!(got(&facts, [100.0; 9]).is_empty());
    }
}
