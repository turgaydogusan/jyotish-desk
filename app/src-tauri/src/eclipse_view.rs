//! Olay aramasındaki tutulma satırlarının olguları (yol haritası Plan 30, §4.12): tür, Güneş'in
//! ve Ay'ın yeri, aramanın yerinden görünüm ve (açık harita verildiyse) doğum grahalarına
//! yakınlık. Komut değildir: `event_search` her dilimde, olaylarla aynı motor işinde çağırır.
//! Sonuç saklanmaz (K1).
//!
//! Gizlilik: yer ve doğum boylamları yalnızca bellekte kullanılır; sonuca yer ve boylam değil,
//! görünürlük ve ayrılık yazılır. Hata yalnızca alan adı taşır.

use ephemeris::SwissEph;
use jyotish_core::{
    eclipse_local, eclipses_between, natal_contacts, CalcSettings, CoreError, EclipseFacts,
    EclipseKind, EclipseLocal, NatalContact, Positions, SkyEventKind,
};
use serde::Serialize;
use specta::Type;

/// Bir tutulma satırının olguları. Satırla eşleşme: `facts.max_jd_ut` olayın `jd_ut`'sidir ve
/// `facts.kind` olayın türüdür.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct EclipseView {
    pub facts: EclipseFacts,
    /// Aramanın yerinden görünüm.
    pub local: EclipseLocal,
    /// Açık haritanın tutulma eksenine yakın grahaları; harita gönderilmediyse boş.
    pub contacts: Vec<NatalContact>,
}

/// `kinds` içindeki tutulma türlerinin `chunk` dilimindeki olguları, zaman sırasıyla. Tutulma
/// türü seçilmemişse motor çağrılmaz. `place`: (enlem, boylam).
pub fn eclipse_views(
    se: &mut SwissEph,
    settings: &CalcSettings,
    kinds: &[SkyEventKind],
    chunk: (f64, f64),
    place: (f64, f64),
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
            let local = eclipse_local(se, &facts, place.0, place.1)?;
            let contacts = natal.map_or_else(Vec::new, |n| natal_contacts(&facts, n));
            Ok(EclipseView {
                facts,
                local,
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
                begin_jd_ut: max_jd_ut - 0.1,
                end_jd_ut: max_jd_ut + 0.1,
                sun: place,
                moon: place,
                low_precision: false,
            },
            local: EclipseLocal {
                visible: false,
                max_jd_ut: None,
                magnitude: None,
            },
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
}
