//! Sarvatobhadra komutu, gerçek `Engine` ile uçtan uca (yol haritası Plan 31, §4.15) ve arayüz
//! testlerinin fikstürü: `app/ui/test/fixtures/sarvatobhadra.json`.
//! Güncellemek için: `UPDATE_FIXTURES=1 cargo test -p jyotish-desk --test sarvatobhadra`.
//! Tek test: süreçte yalnızca bir SE örneği açılabilir. Çapraz denetimler haritanın 27'li
//! nakshatrasına, `compute_transits`'in konumlarına ve ızgara tablosuna dayanır; beklenen
//! değerler başka bir yazılımdan alınmaz (K9).

use std::path::PathBuf;
use std::time::{Duration, Instant};

use ephemeris::{Engine, SwissEph};
use jyotish_core::{
    compute_transits, sbc_content, vedha_targets, CalcSettings, Chart, ChartInput, Graha,
    HouseSystem, Sarvatobhadra, SbcContent, VedhaDirection, ZodiacMode, ABHIJIT_NUMBER,
    NAKSHATRA28_BOUNDS, SARVATOBHADRA_METHOD,
};
use jyotish_desk_lib::commands::compute_chart_blocking;
use jyotish_desk_lib::sarvatobhadra_commands::compute_sarvatobhadra_blocking;
use serde_json::{json, Value};

/// Bütçe (D27): bir rapor, hata ayıklama derlemesinde.
const BUDGET: Duration = Duration::from_millis(15);

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// `tests/golden/*.json` fixture'larının anları (ad, girdi).
fn golden_inputs() -> Vec<(String, ChartInput)> {
    let dir = root().join("../../tests/golden");
    let mut out: Vec<(String, ChartInput)> = std::fs::read_dir(&dir)
        .expect("golden dir")
        .map(|e| e.expect("dir entry").path())
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .map(|p| {
            let v: Value =
                serde_json::from_str(&std::fs::read_to_string(&p).expect("read fixture"))
                    .expect("parse fixture");
            let num = |k: &str| v["input"][k].as_f64().expect("number");
            let input = ChartInput {
                jd_ut: num("jd_ut"),
                lat: num("lat"),
                lon: num("lon"),
                settings: serde_json::from_value(v["settings"].clone()).expect("settings"),
                time_known: true,
                lagna_number: None,
            };
            (v["id"].as_str().expect("id").to_owned(), input)
        })
        .collect();
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out
}

/// Her golden an iki zodyak kipinde.
fn cases() -> Vec<(String, ChartInput)> {
    let mut out = Vec::new();
    for (id, input) in golden_inputs() {
        let tropical = ChartInput {
            settings: CalcSettings {
                zodiac: ZodiacMode::TropicalRasiSiderealNakshatra,
                ..input.settings.clone()
            },
            ..input.clone()
        };
        out.push((format!("{id} (tropical rasi)"), tropical));
        out.push((id, input));
    }
    out
}

fn chart_of(engine: &Engine, input: &ChartInput) -> Chart {
    compute_chart_blocking(
        engine,
        input.jd_ut,
        input.lat,
        input.lon,
        input.settings.clone(),
    )
    .expect("chart")
}

/// 27'li numaradan 28'li numara (Tablo 1'in eşlemesi), testin kendi yazımıyla.
fn twenty_eight(n27: u8, sidereal_lon: f64) -> u8 {
    let abhijit = NAKSHATRA28_BOUNDS[usize::from(ABHIJIT_NUMBER) - 1];
    match n27 {
        1..=20 => n27,
        21 if sidereal_lon < abhijit.0 => 21,
        21 => ABHIJIT_NUMBER,
        22 if sidereal_lon < abhijit.1 => ABHIJIT_NUMBER,
        22 => 23,
        _ => n27 + 1,
    }
}

fn median_of_15(mut run: impl FnMut()) -> (Duration, Duration) {
    run();
    let mut times: Vec<Duration> = (0..15)
        .map(|_| {
            let t = Instant::now();
            run();
            t.elapsed()
        })
        .collect();
    times.sort();
    (times[times.len() / 2], times[times.len() - 1])
}

#[test]
fn sarvatobhadra_command_places_the_grahas_and_marks_the_vedhas() {
    let engine = Engine::spawn(root().join("../../data/ephe")).expect("spawn engine");
    let cases = cases();
    assert!(cases.len() >= 10, "{} cases", cases.len());
    placement_checks(&engine, &cases);
    vedha_checks(&engine, &cases);
    error_and_budget_checks(&engine, &cases);
    write_fixture(&engine, &cases);
}

fn placement_checks(engine: &Engine, cases: &[(String, ChartInput)]) {
    for (id, input) in cases {
        let chart = chart_of(engine, input);
        let report =
            compute_sarvatobhadra_blocking(engine, input.clone(), None).expect("sarvatobhadra");
        assert_eq!(report.method, SARVATOBHADRA_METHOD, "{id}");
        assert!(!report.approximate, "{id}");
        assert_eq!(report.natal.len(), 9, "{id}");
        assert_eq!(
            (report.transit.as_ref(), report.transit_jd_ut),
            (None, None),
            "{id}"
        );
        assert!(report.vedha.is_empty(), "{id}");
        for (p, g) in report.natal.iter().zip(&chart.grahas) {
            assert_eq!(p.graha, g.graha, "{id}");
            // 28'li numara, haritanın 27'li nakshatrasından Tablo 1'in eşlemesiyle çıkar.
            assert_eq!(
                p.nakshatra,
                twenty_eight(g.nakshatra, g.sidereal_lon),
                "{id} {:?}",
                g.graha
            );
            // Hücre, ızgaranın o nakshatrayı taşıyan hücresidir.
            assert_eq!(
                sbc_content(p.cell),
                Some(&SbcContent::Nakshatra(p.nakshatra)),
                "{id} {:?}",
                g.graha
            );
            // Pada 27'li bölümdendir; Abhijit'te yoktur.
            let pada = (p.nakshatra != ABHIJIT_NUMBER).then_some(g.pada);
            assert_eq!(p.pada, pada, "{id} {:?}", g.graha);
            assert_eq!(p.retrograde, g.speed < 0.0, "{id} {:?}", g.graha);
        }
        // Doğum saati bilinmiyor: yerleşim aynıdır, rapor yaklaşık işaretlidir (lagna gerekmez).
        let unknown = compute_sarvatobhadra_blocking(
            engine,
            ChartInput {
                time_known: false,
                ..input.clone()
            },
            None,
        )
        .expect("time unknown");
        assert!(unknown.approximate, "{id}");
        assert_eq!(unknown.natal, report.natal, "{id}");
        // Ev sistemi raporu değiştirmez: yerleşim nakshatradandır, evden değil.
        let other_houses = compute_sarvatobhadra_blocking(
            engine,
            ChartInput {
                settings: CalcSettings {
                    house_system: HouseSystem::Placidus,
                    ..input.settings.clone()
                },
                ..input.clone()
            },
            None,
        )
        .expect("placidus");
        assert_eq!(other_houses.natal, report.natal, "{id}");
    }
    // İki zodyak kipi aynı yerleşimi verir: nakshatra her zaman sidereal boylamdandır.
    for pair in cases.chunks(2) {
        let [(tropical_id, tropical), (_, sidereal)] = pair else {
            continue;
        };
        let a = compute_sarvatobhadra_blocking(engine, tropical.clone(), None).expect("tropical");
        let b = compute_sarvatobhadra_blocking(engine, sidereal.clone(), None).expect("sidereal");
        assert_eq!(a.natal, b.natal, "{tropical_id}");
    }
}

fn vedha_checks(engine: &Engine, cases: &[(String, ChartInput)]) {
    for (id, input) in cases {
        let chart = chart_of(engine, input);
        // Geçiş anı: doğumdan 1 000 gün sonrası.
        let later = input.jd_ut + 1000.0;
        let report = compute_sarvatobhadra_blocking(engine, input.clone(), Some(later))
            .expect("sarvatobhadra with a transit moment");
        assert_eq!(report.transit_jd_ut, Some(later), "{id}");
        let transit = report.transit.as_ref().expect("transit");
        assert_eq!(transit.len(), 9, "{id}");
        let snapshot = {
            let (settings, bhavas) = (input.settings.clone(), chart.bhavas.clone());
            engine
                .call(move |se: &mut SwissEph| compute_transits(se, later, &settings, &bhavas))
                .expect("engine")
                .expect("transits")
        };
        for (p, g) in transit.iter().zip(&snapshot.grahas) {
            assert_eq!(p.graha, g.graha, "{id}");
            assert_eq!(
                p.nakshatra,
                twenty_eight(g.nakshatra, g.sidereal_lon),
                "{id} {:?}",
                g.graha
            );
            assert_eq!(p.retrograde, g.speed < 0.0, "{id} {:?}", g.graha);
        }
        // Vedhayı dokuz geçiş grahası da verir, düğümler dahil (D16).
        let givers: Vec<Graha> = report.vedha.iter().map(|v| v.graha).collect();
        assert_eq!(givers, Graha::ALL, "{id}");
        for v in &report.vedha {
            let giver = transit
                .iter()
                .find(|p| p.graha == v.graha)
                .expect("placement");
            assert_eq!(v.from, giver.nakshatra, "{id} {:?}", v.graha);
            // Hareket yönü vuruşları değiştirmez: her graha karşı, sağ, solu verir.
            let targets = vedha_targets(v.from).expect("targets");
            let want = [
                (VedhaDirection::Front, targets.front),
                (VedhaDirection::Right, targets.right.nakshatra),
                (VedhaDirection::Left, targets.left.nakshatra),
            ];
            let got: Vec<(VedhaDirection, u8)> =
                v.hits.iter().map(|h| (h.direction, h.nakshatra)).collect();
            assert_eq!(got, want, "{id} {:?}", v.graha);
            // Yan vuruşlar köşegenin iç hücrelerini taşır; karşı vuruş taşımaz.
            assert!(v.hits[0].path.is_empty(), "{id} {:?}", v.graha);
            assert_eq!(v.hits[1].path, targets.right.path, "{id} {:?}", v.graha);
            assert_eq!(v.hits[2].path, targets.left.path, "{id} {:?}", v.graha);
            for cell in v.hits.iter().flat_map(|h| &h.path) {
                assert!(
                    !matches!(sbc_content(*cell), Some(SbcContent::Nakshatra(_))),
                    "{id} {:?} {cell:?}",
                    v.graha
                );
            }
            // Vurulan doğum grahaları, hedef hücrelerde duranlardır (`Graha::ALL` sırasında).
            let expected: Vec<Graha> = report
                .natal
                .iter()
                .filter(|n| v.hits.iter().any(|h| h.nakshatra == n.nakshatra))
                .map(|n| n.graha)
                .collect();
            assert_eq!(v.natal_hit, expected, "{id} {:?}", v.graha);
        }
    }
}

fn error_and_budget_checks(engine: &Engine, cases: &[(String, ChartInput)]) {
    let (_, delhi) = cases
        .iter()
        .find(|(id, _)| id == "new-delhi-2000-01-01")
        .expect("delhi");
    // Hata eşlemesi `compute_chart`'ınkidir; geçiş anı yalnızca alan adıyla reddedilir ve
    // haritadan önce denetlenir.
    let mut bad = delhi.clone();
    bad.lat = 91.0;
    let e = compute_sarvatobhadra_blocking(engine, bad.clone(), None).expect_err("bad latitude");
    assert_eq!(e.code, "invalid_location");
    for jd in [f64::NAN, f64::INFINITY, 0.0, 1e9] {
        let e = compute_sarvatobhadra_blocking(engine, bad.clone(), Some(jd))
            .expect_err("bad transit moment");
        assert_eq!(e.code, "invalid_transit_input");
        let params: Vec<(&str, &str)> = e
            .params
            .iter()
            .map(|(k, v)| (k.as_str(), v.as_str()))
            .collect();
        assert_eq!(params, [("field", "transit_jd_ut")]);
    }
    let old = ChartInput {
        settings: CalcSettings {
            schema_version: 1,
            ..delhi.settings.clone()
        },
        ..delhi.clone()
    };
    let e = compute_sarvatobhadra_blocking(engine, old, None).expect_err("old schema");
    assert_eq!(e.code, "unsupported_schema_version");

    // Bütçe (D27): temel harita hesabı ve geçiş anı dahil ≤ 15 ms, hata ayıklama derlemesinde.
    let (median, max) = median_of_15(|| {
        compute_sarvatobhadra_blocking(engine, delhi.clone(), Some(delhi.jd_ut + 9000.0))
            .expect("sarvatobhadra");
    });
    eprintln!("compute_sarvatobhadra: median {median:?}, max {max:?}");
    assert!(median <= BUDGET, "compute_sarvatobhadra median {median:?}");
}

/// Fikstür: Delhi 2000-01-01, geçişsiz ve 2026 başındaki bir geçiş anıyla.
fn write_fixture(engine: &Engine, cases: &[(String, ChartInput)]) {
    let (_, delhi) = cases
        .iter()
        .find(|(id, _)| id == "new-delhi-2000-01-01")
        .expect("delhi");
    // 2026-11-24T00:00:00Z: Plan 26'nın fikstürleriyle aynı an.
    let transit_jd_ut = 2_461_368.5;
    let natal: Sarvatobhadra =
        compute_sarvatobhadra_blocking(engine, delhi.clone(), None).expect("natal");
    let with_transit: Sarvatobhadra =
        compute_sarvatobhadra_blocking(engine, delhi.clone(), Some(transit_jd_ut))
            .expect("transit");
    let fresh = json!({
        "input": delhi,
        "transit_jd_ut": transit_jd_ut,
        "natal": natal,
        "with_transit": with_transit,
    });
    let path = root().join("../ui/test/fixtures/sarvatobhadra.json");
    if std::env::var_os("UPDATE_FIXTURES").is_some() {
        let text = serde_json::to_string(&fresh).expect("serialize fixture") + "\n";
        std::fs::write(&path, text).expect("write fixture");
        return;
    }
    let committed: Value = std::fs::read_to_string(&path)
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or(Value::Null);
    assert!(
        approx_eq(&committed, &fresh),
        "app/ui/test/fixtures/sarvatobhadra.json is stale; run: UPDATE_FIXTURES=1 cargo test -p jyotish-desk --test sarvatobhadra"
    );
}

/// Yapısal eşitlik; sayılar göreli 1e-9 toleransla, diğer değerler birebir (`ui_fixture.rs`
/// ile aynı kural).
fn approx_eq(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => match (x.as_f64(), y.as_f64()) {
            (Some(x), Some(y)) => (x - y).abs() <= 1e-9 * x.abs().max(1.0),
            _ => x == y,
        },
        (Value::Array(x), Value::Array(y)) => {
            x.len() == y.len() && x.iter().zip(y).all(|(x, y)| approx_eq(x, y))
        }
        (Value::Object(x), Value::Object(y)) => {
            x.len() == y.len()
                && x.iter()
                    .all(|(k, v)| y.get(k).is_some_and(|w| approx_eq(v, w)))
        }
        _ => a == b,
    }
}
