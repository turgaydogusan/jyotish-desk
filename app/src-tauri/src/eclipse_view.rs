//! Olay aramasındaki tutulma satırlarının olguları (yol haritası Plan 30, §4.12): tür, Güneş'in
//! ve Ay'ın yeri, aramanın yerinden görünüm ve (açık harita verildiyse) doğum grahalarına
//! yakınlık. Komut değildir: `event_search` her dilimde, olaylarla aynı motor işinde çağırır.
//! Sonuç saklanmaz (K1).
//!
//! Gizlilik: yer ve doğum boylamları yalnızca bellekte kullanılır; sonuca yer ve boylam değil,
//! görünürlük, en büyük evrelerin saatleri ve ayrılık yazılır. Hata yalnızca alan adı taşır.

use atlas::{moment::local_datetime_at, Date, DateTime};
use ephemeris::SwissEph;
use jyotish_core::{
    eclipse_local, eclipses_between, natal_contacts, CalcSettings, CoreError, EclipseFacts,
    EclipseKind, EclipseLocal, NatalContact, Positions, SkyEventKind,
};
use serde::Serialize;
use specta::Type;

use crate::muhurta_commands::{exact_timestamp_of, tz_spec, MuhurtaPlace};

/// Yerel en büyük evrenin seçilen yerdeki duvar saati.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct EclipseLocalMaximum {
    /// Tarih ve saat, `YYYY-MM-DD HH:MM`.
    pub wall_minute: String,
    /// Yerel tarih, küresel en büyük evrenin aynı yerdeki takvim gününden farklıdır.
    pub different_date: bool,
}

/// Bir tutulma satırının olguları. Satırla eşleşme: `facts.max_jd_ut` olayın `jd_ut`'sidir ve
/// `facts.kind` olayın türüdür.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct EclipseView {
    pub facts: EclipseFacts,
    /// Küresel en büyük evrenin arama yerindeki tarih ve saati, `YYYY-MM-DD HH:MM`.
    pub global_wall_minute: String,
    /// Aramanın yerinden görünüm; temas anları bilinmiyorsa `None`.
    pub local: Option<EclipseLocal>,
    /// Yerel en büyük evre bilinmiyorsa ya da tutulma görünmezse `None`.
    pub local_max: Option<EclipseLocalMaximum>,
    /// Açık haritanın tutulma eksenine yakın grahaları; harita gönderilmediyse boş.
    pub contacts: Vec<NatalContact>,
}

fn wall_time_at(place: &MuhurtaPlace, jd_ut: f64) -> Result<DateTime, CoreError> {
    let utc = exact_timestamp_of(jd_ut).ok_or(CoreError::NonFiniteResult("eclipse"))?;
    local_datetime_at(&tz_spec(&place.tz), place.lon, utc)
        .map_err(|_| CoreError::InvalidSearchInput("place"))
}

fn wall_minute(time: DateTime) -> String {
    time.strftime("%Y-%m-%d %H:%M").to_string()
}

fn local_maximum_at(
    place: &MuhurtaPlace,
    global_date: Date,
    local_jd: f64,
) -> Result<EclipseLocalMaximum, CoreError> {
    let local = wall_time_at(place, local_jd)?;
    Ok(EclipseLocalMaximum {
        wall_minute: wall_minute(local),
        different_date: local.date() != global_date,
    })
}

/// `kinds` içindeki tutulma türlerinin `chunk` dilimindeki olguları, zaman sırasıyla. Tutulma
/// türü seçilmemişse motor çağrılmaz.
pub fn eclipse_views(
    se: &mut SwissEph,
    settings: &CalcSettings,
    kinds: &[SkyEventKind],
    chunk: (f64, f64),
    place: &MuhurtaPlace,
    natal: Option<&Positions>,
) -> Result<Vec<EclipseView>, CoreError> {
    let wanted: Vec<EclipseKind> = kinds
        .iter()
        .filter_map(|k| EclipseKind::of_event(*k))
        .collect();
    if wanted.is_empty() {
        return Ok(Vec::new());
    }
    eclipses_between(se, settings, chunk.0, chunk.1, &wanted)?
        .into_iter()
        .map(|facts| {
            let global = wall_time_at(place, facts.max_jd_ut)?;
            let local = eclipse_local(se, &facts, place.lat, place.lon)?;
            let local_max = local
                .and_then(|view| view.max_jd_ut)
                .map(|jd| local_maximum_at(place, global.date(), jd))
                .transpose()?;
            let contacts = natal.map_or_else(Vec::new, |n| natal_contacts(&facts, n));
            Ok(EclipseView {
                facts,
                global_wall_minute: wall_minute(global),
                local,
                local_max,
                contacts,
            })
        })
        .collect()
}

/// Kesilen olay listesinin son anından sonraki tutulmaları atar: olgusu olan her tutulmanın
/// satırı listededir.
pub fn trim_to(views: &mut Vec<EclipseView>, last_jd_ut: f64) {
    views.retain(|v| v.facts.max_jd_ut <= last_jd_ut);
}

#[cfg(test)]
mod tests {
    use jyotish_core::{EclipseType, LuminaryPlace, Sign};

    use super::*;

    fn view(max_jd_ut: f64) -> EclipseView {
        let place = LuminaryPlace {
            sign: Sign::Aries,
            nakshatra: 1,
            sidereal_lon: 5.0,
        };
        EclipseView {
            facts: EclipseFacts {
                kind: EclipseKind::Solar,
                eclipse_type: EclipseType::Partial,
                max_jd_ut,
                begin_jd_ut: Some(max_jd_ut - 0.1),
                end_jd_ut: Some(max_jd_ut + 0.1),
                sun: place,
                moon: place,
                low_precision: false,
            },
            global_wall_minute: String::new(),
            local: Some(EclipseLocal {
                visible: false,
                max_jd_ut: None,
                magnitude: None,
            }),
            local_max: None,
            contacts: Vec::new(),
        }
    }

    #[test]
    fn eclipses_after_the_last_listed_event_are_dropped() {
        let mut views = vec![view(10.0), view(200.0), view(400.0)];
        // Son olay 200. gündeki tutulmanın kendisiyse o durur; sonrası gider.
        trim_to(&mut views, 200.0);
        let days: Vec<f64> = views.iter().map(|v| v.facts.max_jd_ut).collect();
        assert_eq!(days, [10.0, 200.0]);
        trim_to(&mut views, 5.0);
        assert!(views.is_empty());
    }

    #[test]
    fn the_local_maximum_uses_its_own_offset_and_actual_local_date() {
        let place = MuhurtaPlace {
            lat: -33.45,
            lon: -70.67,
            tz: store::TzChoice::Iana("America/Santiago".into()),
        };
        let jd =
            |hour, minute| ephemeris::julday_gregorian(2024, 4, 7, hour + (minute + 0.5) / 60.0);
        // 03:00 UTC'de UTC−3'ten UTC−4'e dönülür. Küresel an 6 Nisan 23:50'dir.
        let global = wall_time_at(&place, jd(2.0, 50.0)).unwrap();
        assert_eq!(wall_minute(global), "2024-04-06 23:50");
        for (hour, minute, different_date) in [
            (3.0, "2024-04-06 23:10", false),
            (4.0, "2024-04-07 00:10", true),
        ] {
            let got = local_maximum_at(&place, global.date(), jd(hour, 10.0)).unwrap();
            assert_eq!(got.wall_minute, minute);
            assert_eq!(got.different_date, different_date);
        }
    }
}
