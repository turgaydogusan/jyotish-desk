//! Olay aramasının tutulma satırları, gerçek `Engine` ile uçtan uca (yol haritası Plan 30,
//! §4.12) ve arayüz testlerinin fikstürü: `app/ui/test/fixtures/eclipses.json`.
//! Güncellemek için: `UPDATE_FIXTURES=1 cargo test -p jyotish-desk --test eclipses`.
//! Motor testleri sırayla koşar: süreçte tek SE örneği açılabilir. Beklenen değerler yayımlanmış gökbilim
//! verisidir (tutulma tarihleri, türleri ve görüldükleri bölgeler) ya da ephemeris'in kendi
//! boylamlarından yeniden türetilir; başka bir yazılımdan alınmaz (K9).

use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use atlas::Timestamp;
use ephemeris::{Body, Engine, Ephemeris, SwissEph, Zodiac};
use jyotish_core::{
    angular_distance, compute_positions, CalcSettings, ChartInput, EclipseKind, EclipseType, Graha,
    SkyEventKind, ECLIPSE_NATAL_ORB_DEG,
};
use jyotish_desk_lib::muhurta_commands::MuhurtaPlace;
use jyotish_desk_lib::search_commands::{
    event_search_blocking, EventSearchSpec, EventSearchView, SearchRegistry,
};
use serde_json::{json, Value};
use store::TzChoice;

/// Bütçe: beş yılın tutulmaları (yaklaşık 22 tutulma, her biri yerel bakışla), hata ayıklama
/// derlemesinde. Ölçüm (makine yük altındayken): 30 ms; yüz yıl 0,76 sn.
const BUDGET: Duration = Duration::from_millis(500);
const UNIX_EPOCH_JD: f64 = 2_440_587.5;
const ECLIPSES: [SkyEventKind; 2] = [SkyEventKind::SolarEclipse, SkyEventKind::LunarEclipse];
static ENGINE_TEST: Mutex<()> = Mutex::new(());

fn place(lat: f64, lon: f64, tz: &str) -> MuhurtaPlace {
    MuhurtaPlace {
        lat,
        lon,
        tz: TzChoice::Iana(tz.into()),
    }
}

fn istanbul() -> MuhurtaPlace {
    place(41.0082, 28.9784, "Europe/Istanbul")
}

fn dallas() -> MuhurtaPlace {
    place(32.7767, -96.7970, "America/Chicago")
}

/// 2026-11-24T00:00:00Z.
fn now() -> Timestamp {
    Timestamp::from_second(1_795_478_400).expect("timestamp")
}

/// Anın UT takvim günü (`MM-DD`).
fn ut_day(jd_ut: f64) -> String {
    let secs = ((jd_ut - UNIX_EPOCH_JD) * 86_400.0).floor() as i64;
    Timestamp::from_second(secs)
        .expect("timestamp")
        .strftime("%m-%d")
        .to_string()
}

fn spec(
    from: &str,
    to: &str,
    place: MuhurtaPlace,
    kinds: &[SkyEventKind],
    natal: Option<ChartInput>,
) -> EventSearchSpec {
    EventSearchSpec {
        from_date: Some(from.into()),
        to_date: Some(to.into()),
        place,
        kinds: kinds.to_vec(),
        grahas: Vec::new(),
        settings: CalcSettings::default(),
        natal,
    }
}

#[test]
fn a_grazing_solar_eclipse_does_not_drop_the_other_event_rows() {
    let _guard = ENGINE_TEST.lock().unwrap_or_else(|e| e.into_inner());
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let engine = Engine::spawn(root.join("../../data/ephe")).expect("spawn engine");
    let utc = MuhurtaPlace {
        tz: TzChoice::Fixed(0),
        ..istanbul()
    };
    let view = event_search_blocking(
        &engine,
        &SearchRegistry::default(),
        spec(
            "1935-01-01",
            "1935-01-31",
            utc,
            &[
                SkyEventKind::SolarEclipse,
                SkyEventKind::NewMoon,
                SkyEventKind::FullMoon,
            ],
            None,
        ),
        1,
        now(),
    )
    .expect("missing contacts must not abort event search");
    assert_eq!(view.eclipses.len(), 1);
    let e = &view.eclipses[0];
    assert_eq!(e.facts.eclipse_type, EclipseType::Partial);
    assert_eq!(ut_day(e.facts.max_jd_ut), "01-05");
    assert!(view.events.iter().any(|row| row.event == e.facts.event()));
    assert!(view
        .events
        .iter()
        .any(|row| row.event.kind == SkyEventKind::NewMoon));
    assert!(view
        .events
        .iter()
        .any(|row| row.event.kind == SkyEventKind::FullMoon));
    assert_eq!((e.facts.begin_jd_ut, e.facts.end_jd_ut), (None, None));
    assert_eq!(e.local, None);
    assert_eq!(e.local_max, None);
    assert_eq!(
        serde_json::to_value(e).unwrap().get("global_wall_minute"),
        Some(&json!("1935-01-05 05:35"))
    );
}

#[test]
fn lunar_maxima_preserve_fractional_lmt_at_a_wall_minute_boundary() {
    let _guard = ENGINE_TEST.lock().unwrap_or_else(|e| e.into_inner());
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let engine = Engine::spawn(root.join("../../data/ephe")).expect("spawn engine");
    let lmt = MuhurtaPlace {
        lon: 28.9269,
        tz: TzChoice::Lmt,
        ..istanbul()
    };
    let view = event_search_blocking(
        &engine,
        &SearchRegistry::default(),
        spec(
            "2024-09-18",
            "2024-09-18",
            lmt,
            &[SkyEventKind::LunarEclipse],
            None,
        ),
        1,
        now(),
    )
    .expect("event search");
    assert_eq!(view.eclipses.len(), 1);
    let eclipse = &view.eclipses[0];
    assert_eq!(
        eclipse.local.unwrap().max_jd_ut,
        Some(eclipse.facts.max_jd_ut)
    );
    assert_eq!(view.events[0].offset_secs, 6_942);
    assert_eq!(view.events[0].event, eclipse.facts.event());
    // Kesirli ofsetle 04:40:00.037; saniyeye yuvarlanmış ofsetle 04:39:59.581.
    let value = serde_json::to_value(eclipse).unwrap();
    assert_eq!(
        value.get("global_wall_minute"),
        Some(&json!("2024-09-18 04:40"))
    );
    assert_eq!(
        value.get("local_max"),
        Some(&json!({
            "wall_minute": "2024-09-18 04:40",
            "different_date": false,
        }))
    );
}

#[test]
fn eclipse_rows_run_on_the_engine_thread_with_their_facts() {
    let _guard = ENGINE_TEST.lock().unwrap_or_else(|e| e.into_inner());
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let engine = Engine::spawn(root.join("../../data/ephe")).expect("spawn engine");
    let registry = SearchRegistry::default();
    let mut id = 0;
    let mut run = |spec: EventSearchSpec| -> EventSearchView {
        id += 1;
        event_search_blocking(&engine, &registry, spec, id, now()).expect("event search")
    };

    // 2024'ün tutulmaları, İstanbul'dan. Yayımlanmış liste: 25 Mart yarı gölge ay tutulması,
    // 8 Nisan tam güneş tutulması, 18 Eylül parçalı ay tutulması, 2 Ekim halka biçimli güneş tutulması.
    let view = run(spec(
        "2024-01-01",
        "2024-12-31",
        istanbul(),
        &ECLIPSES,
        None,
    ));
    let rows: Vec<(String, SkyEventKind)> = view
        .events
        .iter()
        .map(|e| (ut_day(e.event.jd_ut), e.event.kind))
        .collect();
    assert_eq!(
        rows,
        [
            ("03-25".to_owned(), SkyEventKind::LunarEclipse),
            ("04-08".to_owned(), SkyEventKind::SolarEclipse),
            ("09-18".to_owned(), SkyEventKind::LunarEclipse),
            ("10-02".to_owned(), SkyEventKind::SolarEclipse),
        ]
    );
    let types: Vec<EclipseType> = view.eclipses.iter().map(|e| e.facts.eclipse_type).collect();
    assert_eq!(
        types,
        [
            EclipseType::Penumbral,
            EclipseType::Total,
            EclipseType::Partial,
            EclipseType::Annular
        ]
    );
    // Her olgu kendi satırıyla eşleşir: an, tür, Ay'ın burcu ve nakshatrası.
    assert_eq!(view.eclipses.len(), view.events.len());
    for (row, e) in view.events.iter().zip(&view.eclipses) {
        assert_eq!(row.event.jd_ut, e.facts.max_jd_ut);
        assert_eq!(row.event.kind, e.facts.kind.event_kind());
        assert_eq!(row.event.grahas, [Graha::Sun, Graha::Moon]);
        assert_eq!(row.event.sign, Some(e.facts.moon.sign));
        assert_eq!(row.event.nakshatra, Some(e.facts.moon.nakshatra));
        assert!(
            e.facts.begin_jd_ut.unwrap() < e.facts.max_jd_ut
                && e.facts.max_jd_ut < e.facts.end_jd_ut.unwrap()
        );
        assert!(!e.facts.low_precision);
        // Harita gönderilmedi: yakınlık listesi boştur.
        assert!(e.contacts.is_empty());
    }
    // Görünürlük (yayımlanmış görünürlük bölgeleri): 25 Mart tutulması Amerika'dan görüldü,
    // İstanbul'da Ay batmıştı; 8 Nisan Kuzey Amerika'dan; 18 Eylül Avrupa'dan da görüldü;
    // 2 Ekim Büyük Okyanus ve Güney Amerika'dan.
    let visible: Vec<bool> = view
        .eclipses
        .iter()
        .map(|e| e.local.unwrap().visible)
        .collect();
    assert_eq!(visible, [false, false, true, false]);
    for e in &view.eclipses {
        let local = e.local.unwrap();
        assert_eq!(local.visible, local.max_jd_ut.is_some());
        assert_eq!(local.visible, e.local_max.is_some());
        if !local.visible {
            assert_eq!(local.magnitude, None);
        }
    }
    // 18 Eylül: İstanbul'da Ay en büyük evrede ufkun üstündedir; tam gölge büyüklüğü küçüktür
    // (yayımlanmış değer 0,085 dolayında).
    let september = &view.eclipses[2];
    let local = september.local.unwrap();
    assert_eq!(local.max_jd_ut, Some(september.facts.max_jd_ut));
    let magnitude = local.magnitude.expect("umbral magnitude");
    assert!((0.05..0.12).contains(&magnitude), "{magnitude}");

    // Çapraz denetim, ephemeris'in kendi boylamlarıyla: en büyük evrede Güneş ile Ay güneş
    // tutulmasında kavuşmuş (uzanım < 1°), ay tutulmasında karşı karşıyadır (180°'ye < 1°); Ay
    // düğüme yakındır (ekliptik enlemi < 1,6°).
    let moments: Vec<(EclipseKind, f64, f64, f64)> = view
        .eclipses
        .iter()
        .map(|e| {
            (
                e.facts.kind,
                e.facts.max_jd_ut,
                e.facts.sun.sidereal_lon,
                e.facts.moon.sidereal_lon,
            )
        })
        .collect();
    let checked = moments.clone();
    let sky = engine
        .call(move |se: &mut SwissEph| {
            checked
                .iter()
                .map(|&(_, jd, _, _)| {
                    let zodiac = Zodiac::Sidereal(CalcSettings::default().ayanamsa.sidereal_mode());
                    let sun = se.body(jd, Body::Sun, zodiac).expect("sun");
                    let moon = se.body(jd, Body::Moon, zodiac).expect("moon");
                    (sun.lon, moon.lon, moon.lat)
                })
                .collect::<Vec<_>>()
        })
        .expect("engine");
    for (&(kind, _, sun_lon, moon_lon), &(sun, moon, moon_lat)) in moments.iter().zip(&sky) {
        assert!(angular_distance(sun_lon, sun) < 1e-9 && angular_distance(moon_lon, moon) < 1e-9);
        let elongation = angular_distance(sun, moon);
        match kind {
            EclipseKind::Solar => assert!(elongation < 1.0, "{elongation}"),
            EclipseKind::Lunar => assert!(180.0 - elongation < 1.0, "{elongation}"),
        }
        assert!(moon_lat.abs() < 1.6, "{moon_lat}");
    }

    // Tutulmalar yeni ay ve dolunay satırlarının arasında, zaman sırasında durur: her güneş
    // tutulması bir yeni aya, her ay tutulması bir dolunaya en çok bir saat uzaktadır.
    let mixed_kinds = [
        SkyEventKind::NewMoon,
        SkyEventKind::FullMoon,
        SkyEventKind::SolarEclipse,
        SkyEventKind::LunarEclipse,
    ];
    let mixed = run(spec(
        "2024-01-01",
        "2024-12-31",
        istanbul(),
        &mixed_kinds,
        None,
    ));
    assert!(mixed
        .events
        .windows(2)
        .all(|w| w[0].event.jd_ut <= w[1].event.jd_ut));
    assert_eq!(mixed.eclipses, view.eclipses);
    for e in &view.eclipses {
        let syzygy = match e.facts.kind {
            EclipseKind::Solar => SkyEventKind::NewMoon,
            EclipseKind::Lunar => SkyEventKind::FullMoon,
        };
        let near = mixed
            .events
            .iter()
            .filter(|row| row.event.kind == syzygy)
            .map(|row| (row.event.jd_ut - e.facts.max_jd_ut).abs())
            .fold(f64::INFINITY, f64::min);
        assert!(near < 1.0 / 24.0, "{:?}: {near}", e.facts.kind);
    }

    // 8 Nisan 2024, Dallas: tam tutulma görünür; yerel en büyük evre 18:42:40 UT dolayındadır
    // (yayımlanmış şehir çizelgesi) ve Güneş çapının tamamı örtülür.
    // Açık harita: 8 Nisan 2000 öğlen (UT) doğumlu biri. Doğum Güneş'i her yıl 8 Nisan'da aynı
    // tropikal boylama döner; sidereal boylam 24 yılda presesyonla 24 × 50,3″ = 0,34° kayar:
    // doğum Güneş'i tutulma noktasına 1°'den yakındır.
    let natal = ChartInput {
        jd_ut: ephemeris::julday_gregorian(2000, 4, 8, 12.0),
        lat: 32.7767,
        lon: -96.7970,
        settings: CalcSettings::default(),
        time_known: true,
        lagna_number: None,
    };
    let april = run(spec(
        "2024-04-01",
        "2024-04-30",
        dallas(),
        &mixed_kinds,
        Some(natal.clone()),
    ));
    assert_eq!(april.eclipses.len(), 1);
    let total = &april.eclipses[0];
    assert_eq!(
        (total.facts.kind, total.facts.eclipse_type),
        (EclipseKind::Solar, EclipseType::Total)
    );
    let local = total.local.unwrap();
    assert!(local.visible);
    assert!(local.magnitude.expect("magnitude") >= 1.0);
    let local_max = local.max_jd_ut.expect("local maximum");
    let published = ephemeris::julday_gregorian(2024, 4, 8, 18.0 + 42.0 / 60.0 + 40.0 / 3600.0);
    assert!(
        (local_max - published).abs() * 86_400.0 <= 120.0,
        "{}",
        (local_max - published) * 86_400.0
    );
    // Yakınlık: listedeki her graha orbun içindedir ve liste, doğum boylamlarından yeniden
    // hesaplanan kümeyle aynıdır.
    let input = natal.clone();
    let positions = engine
        .call(move |se: &mut SwissEph| compute_positions(se, &input))
        .expect("engine")
        .expect("positions");
    let expected: Vec<Graha> = positions
        .grahas
        .iter()
        .filter(|p| {
            angular_distance(p.sidereal_lon, total.facts.sun.sidereal_lon) <= ECLIPSE_NATAL_ORB_DEG
        })
        .map(|p| p.graha)
        .collect();
    let got: Vec<Graha> = total.contacts.iter().map(|c| c.graha).collect();
    assert_eq!(got, expected);
    let sun = total
        .contacts
        .iter()
        .find(|c| c.graha == Graha::Sun)
        .expect("the natal Sun is near the eclipse");
    assert_eq!(sun.luminary, Graha::Sun);
    assert!(sun.separation_deg < 1.0, "{}", sun.separation_deg);

    // Bütçe: beş yıl, yalnızca tutulmalar (Ay yürüyüşü yok), yerel bakışla.
    let started = Instant::now();
    let five = run(spec(
        "2020-01-01",
        "2024-12-31",
        istanbul(),
        &ECLIPSES,
        None,
    ));
    let spent = started.elapsed();
    eprintln!(
        "event_search(eclipses, 5 years): {spent:?}, {} eclipses",
        five.events.len()
    );
    assert!(spent <= BUDGET, "eclipse search took {spent:?}");
    // Beş yılda 20–26 tutulma olur.
    assert!(
        (20..=26).contains(&five.events.len()),
        "{}",
        five.events.len()
    );
    assert_eq!(five.eclipses.len(), five.events.len());
    // Uzun aralık: Ay yürüyüşü olmadığı için 120 yıl aranabilir (ölçüm, sınır değil).
    let started = Instant::now();
    let century = run(spec(
        "1950-01-01",
        "2049-12-31",
        istanbul(),
        &ECLIPSES,
        None,
    ));
    eprintln!(
        "event_search(eclipses, 100 years): {:?}, {} eclipses",
        started.elapsed(),
        century.events.len()
    );
    assert!(!century.truncated);
    assert_eq!(century.eclipses.len(), century.events.len());

    // Hatalar yalnızca alan adını taşır.
    let bad_place = place(95.0, 28.9784, "Europe/Istanbul");
    id += 1;
    let e = event_search_blocking(
        &engine,
        &registry,
        spec("2024-01-01", "2024-12-31", bad_place, &ECLIPSES, None),
        id,
        now(),
    )
    .unwrap_err();
    assert_eq!(e.code, "invalid_search_input");
    assert_eq!(e.params["field"], "place");
    assert_eq!(e.params.len(), 1);

    // Fikstür: İstanbul 2024 (yeni ay ve dolunaylarla) ve Dallas Nisan 2024 (açık haritayla).
    let fresh = json!({
        "place": istanbul(),
        "year": mixed,
        "place_seen": dallas(),
        "seen": april,
    });
    let path = root.join("../ui/test/fixtures/eclipses.json");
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
        "app/ui/test/fixtures/eclipses.json is stale; run: UPDATE_FIXTURES=1 cargo test -p jyotish-desk --test eclipses"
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
