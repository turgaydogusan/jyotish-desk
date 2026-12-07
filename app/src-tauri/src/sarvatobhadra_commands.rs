//! Sarvatobhadra chakra komutu (yol haritası §4.15, Plan 31). Kalıp `natal_extras_commands` ile
//! aynıdır: tek `ChartInput` ve isteğe bağlı geçiş anı, hesap motor iş parçacığında, komut
//! gövdesi `blocking` havuzunda, hata `CommandError`. Sonuç `Chart`'a eklenmez ve saklanmaz;
//! panel açıkken istenir (K1). Girdiler doğum verisidir: loglanmaz.

use std::sync::Arc;

use ephemeris::{Engine, SwissEph};
use jyotish_core::{ChartInput, Sarvatobhadra};
use tauri::State;

use crate::client_commands::blocking;
use crate::commands::CommandError;

/// `compute_sarvatobhadra` komutunun gövdesi; bloklar.
pub fn compute_sarvatobhadra_blocking(
    engine: &Engine,
    input: ChartInput,
    transit_jd_ut: Option<f64>,
) -> Result<Sarvatobhadra, CommandError> {
    let report = engine.call(move |se: &mut SwissEph| {
        jyotish_core::compute_sarvatobhadra(se, &input, transit_jd_ut)
    })??;
    Ok(report)
}

/// Sarvatobhadra chakra: dokuz doğum grahasının 81 hücrelik ızgaradaki yeri (28'li nakshatra
/// bölümü, Abhijit dahil). `transit_jd_ut` verilirse (transit anı: `TransitView.snapshot.jd_ut`)
/// o andaki dokuz grahanın yeri ve verdikleri vedhalar da döner; arayüz an hesabı yapmaz.
/// Lagna gerekmez; doğum saati bilinmiyorsa sonuç `approximate` işaretlidir.
#[tauri::command]
#[specta::specta]
pub async fn compute_sarvatobhadra(
    engine: State<'_, Arc<Engine>>,
    input: ChartInput,
    transit_jd_ut: Option<f64>,
) -> Result<Sarvatobhadra, CommandError> {
    let engine = Arc::clone(&engine);
    blocking(move || compute_sarvatobhadra_blocking(&engine, input, transit_jd_ut)).await
}
