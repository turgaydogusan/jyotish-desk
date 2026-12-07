//! Mundane harita komutları (yol haritası Plan 30, §4.13): bir gök olayının (Sankranti, yeni ay,
//! dolunay, tutulma) anı için seçilen yerde harita.
//! İleri modül komutlarının kalıbı: hesap motor iş parçacığında, komut gövdesi `blocking`
//! havuzunda, hata `CommandError`. Harita anlık hesaplanır; açıkça istenirse var olan olay
//! haritası yoluyla saklanır. Veritabanı şeması değişmez (Y6). "Bu yıl" Rust'ta okunur (C4).
//!
//! Ülke, başkent ve kuruluş haritası listesi yoktur: yeri astrolog seçer. Yer kişisel veridir:
//! loglanmaz. Bu dosyanın ürettiği hatalar var olan `invalid_transit_input` kodunu ve yalnızca
//! alan adını taşır (`place`, `moment`).

use std::sync::{Arc, Mutex};

use atlas::{moment::local_datetime_at, DateTime, Timestamp, TzSpec};
use ephemeris::{Engine, SwissEph};
use jyotish_core::{CalcSettings, Chart, Sign, JD_UT_RANGE};
use serde::{Deserialize, Serialize};
use specta::Type;
use store::{
    BirthData, ChartKind, ChartRecord, FoldChoice, HomePlace, NewChart, Store, TimeCertainty,
    TzChoice,
};
use tauri::State;

use crate::client_commands::{blocking, lock, StoreState};
use crate::commands::CommandError;
use crate::muhurta_commands::{day_start_jd, today, MuhurtaPlace, J2000_JD};

const UNIX_EPOCH_JD: f64 = 2_440_587.5;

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

/// The event chart and its local wall time truncated to the displayed minute.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct MundaneView {
    pub event: MundaneEvent,
    pub chart: Chart,
    pub local_minute: String,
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

/// Snapshot of the displayed chart. The source chart identifies its owning client.
#[derive(Debug, Clone, Deserialize, Type)]
pub struct SaveMundaneRequest {
    pub chart_id: u32,
    pub event: MundaneEvent,
    pub place: HomePlace,
    pub settings: CalcSettings,
    pub label: String,
}

fn event_local_time(
    jd_ut: f64,
    lat: f64,
    lon: f64,
    tz: &TzChoice,
) -> Result<(Timestamp, DateTime), CommandError> {
    let jd_ut = checked_jd(jd_ut)?;
    let utc =
        Timestamp::from_nanosecond(((jd_ut - UNIX_EPOCH_JD) * 86_400.0 * 1e9).round() as i128)
            .map_err(|_| invalid("moment"))?;
    if !(-90.0..=90.0).contains(&lat) {
        return Err(invalid("place"));
    }
    let tz = match tz {
        TzChoice::Iana(id) => TzSpec::Iana(id.trim().to_owned()),
        TzChoice::Fixed(secs) => TzSpec::Fixed(*secs),
        TzChoice::Lmt => TzSpec::Lmt,
    };
    let local = local_datetime_at(&tz, lon, utc).map_err(|_| invalid("place"))?;
    Ok((utc, local))
}

fn event_birth(place: HomePlace, jd_ut: f64) -> Result<BirthData, CommandError> {
    let (utc, local) = event_local_time(jd_ut, place.place.lat, place.place.lon, &place.tz)?;
    let mut birth = BirthData {
        date: local.date().to_string(),
        time: Some(local.time().to_string()),
        time_certainty: TimeCertainty::Exact,
        place: place.place,
        tz: place.tz,
        fold: None,
        notes: String::new(),
    };
    // At a DST overlap the wall clock alone is ambiguous. Keep the side that round-trips.
    for fold in [None, Some(FoldChoice::Earlier), Some(FoldChoice::Later)] {
        birth.fold = fold;
        if store::resolve_birth(&birth)
            .ok()
            .and_then(|(_, resolved)| resolved.utc.parse::<Timestamp>().ok())
            == Some(utc)
        {
            return Ok(birth);
        }
    }
    Err(invalid("moment"))
}

/// Store the displayed moment and place without recalculating the event or opening the record.
pub fn save_mundane_chart_blocking(
    store: &Mutex<Store>,
    request: SaveMundaneRequest,
) -> Result<ChartRecord, CommandError> {
    let chart = NewChart {
        label: request.label,
        kind: ChartKind::Event,
        birth: event_birth(request.place, request.event.jd_ut)?,
    };
    let mut store = lock(store)?;
    let client_id = store.chart(request.chart_id)?.client_id;
    Ok(store.add_chart_with_settings(client_id, &chart, &request.settings)?)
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
    event_local_time(J2000_JD, place.lat, place.lon, &place.tz)?;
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
    let (_, local) = event_local_time(jd_ut, lat, lon, &place.tz)?;
    let chart = engine.call(move |se: &mut SwissEph| {
        jyotish_core::compute_chart(se, jd_ut, lat, lon, &settings)
    })??;
    Ok(MundaneView {
        event,
        chart,
        local_minute: local.strftime("%Y-%m-%d %H:%M").to_string(),
    })
}

/// Mundane harita: `event` anının `place` yerindeki haritası. `event` boşsa yerin bugünkü
/// yılının Mesha Sankrantisi hesaplanır ("bugün" Rust'ta okunur). `settings` açık haritanın
/// hesap ayarıdır. Hesap kaydetmez; yer loglanmaz.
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

#[tauri::command]
#[specta::specta]
pub async fn save_mundane_chart(
    store: State<'_, StoreState>,
    request: SaveMundaneRequest,
) -> Result<ChartRecord, CommandError> {
    let store = Arc::clone(&store);
    blocking(move || save_mundane_chart_blocking(&store, request)).await
}
