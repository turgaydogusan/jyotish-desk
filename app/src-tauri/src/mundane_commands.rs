//! Mundane harita komutları (yol haritası Plan 30, §4.13): bir gök olayının (Sankranti, yeni ay,
//! dolunay, tutulma) anı için seçilen yerde harita.
//! İleri modül komutlarının kalıbı: hesap motor iş parçacığında, komut gövdesi `blocking`
//! havuzunda, hata `CommandError`. Harita anlık hesaplanır: `Chart`'a eklenmez ve saklanmaz
//! (K1); veritabanı şeması değişmez (Y6). "Bu yıl" Rust'ta okunur (C4).
//!
//! Ülke, başkent ve kuruluş haritası listesi yoktur: yeri astrolog seçer. Yer kişisel veridir:
//! loglanmaz. Bu dosyanın ürettiği hatalar var olan `invalid_transit_input` kodunu ve yalnızca
//! alan adını taşır (`place`, `moment`).

use std::sync::Arc;

use atlas::Timestamp;
use ephemeris::{Engine, SwissEph};
use jyotish_core::{CalcSettings, Chart, Sign, JD_UT_RANGE};
use serde::{Deserialize, Serialize};
use specta::Type;
use tauri::State;

use crate::client_commands::blocking;
use crate::commands::CommandError;
use crate::muhurta_commands::{day_start_jd, offset_at, today, MuhurtaPlace, J2000_JD};

/// Haritası açılabilen olay türü.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Type)]
pub enum MundaneKind {
    Sankranti,
    NewMoon,
    FullMoon,
    SolarEclipse,
    LunarEclipse,
}

/// Haritası açılan olay: türü ve anı (tutulmada en büyük evre).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Type)]
pub struct MundaneEvent {
    pub kind: MundaneKind,
    pub jd_ut: f64,
}

/// Olayın haritası ve yerin o andaki UTC ofseti (an bu ofsetle gösterilir).
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct MundaneView {
    pub event: MundaneEvent,
    pub chart: Chart,
    pub offset_secs: i32,
}

fn invalid(field: &str) -> CommandError {
    CommandError::new("invalid_transit_input", &[("field", field.to_owned())])
}

fn checked_jd(jd_ut: f64) -> Result<f64, CommandError> {
    // NaN ve sonsuz da aralık dışındadır.
    if JD_UT_RANGE.contains(&jd_ut) {
        Ok(jd_ut)
    } else {
        Err(invalid("moment"))
    }
}

/// Yerin bugünkü yılının Mesha Sankrantisi (Güneş'in sidereal Koç'a girişi): olay seçilmeden
/// açılan panelin haritası.
fn mesha_sankranti(
    engine: &Engine,
    place: &MuhurtaPlace,
    settings: &CalcSettings,
    now: Timestamp,
) -> Result<f64, CommandError> {
    let date: atlas::Date = today(place, now)
        .map_err(|_| invalid("place"))?
        .parse()
        .map_err(|_| invalid("moment"))?;
    let year = i32::from(date.year());
    let start = |y: i32| {
        day_start_jd(&format!("{y:04}-01-01"), place, "moment").map_err(|_| invalid("moment"))
    };
    let (from, to) = (start(year)?, start(year + 1)?);
    let settings = settings.clone();
    let moments = engine.call(move |se: &mut SwissEph| {
        jyotish_core::sankranti_moments(se, &settings, from, to)
    })??;
    moments
        .into_iter()
        .find(|(_, sign)| *sign == Sign::Aries)
        .map(|(jd, _)| jd)
        .ok_or_else(|| invalid("moment"))
}

/// `mundane_chart` gövdesi; `now` testte sabitlenir. Bloklar.
pub fn mundane_chart_blocking(
    engine: &Engine,
    event: Option<MundaneEvent>,
    place: MuhurtaPlace,
    settings: CalcSettings,
    now: Timestamp,
) -> Result<MundaneView, CommandError> {
    // Yer, andan ve motordan önce denetlenir.
    offset_at(&place, J2000_JD).map_err(|_| invalid("place"))?;
    let event = match event {
        Some(e) => MundaneEvent {
            kind: e.kind,
            jd_ut: checked_jd(e.jd_ut)?,
        },
        None => MundaneEvent {
            kind: MundaneKind::Sankranti,
            jd_ut: mesha_sankranti(engine, &place, &settings, now)?,
        },
    };
    let (jd_ut, lat, lon) = (event.jd_ut, place.lat, place.lon);
    let chart = engine.call(move |se: &mut SwissEph| {
        jyotish_core::compute_chart(se, jd_ut, lat, lon, &settings)
    })??;
    let offset_secs = offset_at(&place, jd_ut).map_err(|_| invalid("moment"))?;
    Ok(MundaneView {
        event,
        chart,
        offset_secs,
    })
}

/// Mundane harita: `event` anının `place` yerindeki haritası. `event` boşsa yerin bugünkü
/// yılının Mesha Sankrantisi hesaplanır ("bugün" Rust'ta okunur). `settings` açık haritanın
/// hesap ayarıdır. Harita saklanmaz; yer loglanmaz.
#[tauri::command]
#[specta::specta]
pub async fn mundane_chart(
    engine: State<'_, Arc<Engine>>,
    event: Option<MundaneEvent>,
    place: MuhurtaPlace,
    settings: CalcSettings,
) -> Result<MundaneView, CommandError> {
    let engine = Arc::clone(&engine);
    blocking(move || mundane_chart_blocking(&engine, event, place, settings, Timestamp::now()))
        .await
}
