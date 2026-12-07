//! Mundane harita komutları, gerçek `Engine` ile uçtan uca (yol haritası Plan 30, §4.13).
//! Tek test: süreçte yalnızca bir SE örneği açılabilir. Çapraz denetimler Plan 26'nın Sankranti
//! listesine, var olan harita hesabına ve olay aramasına dayanır; beklenen değerler başka bir
//! yazılımdan alınmaz (K9).

use atlas::Timestamp;
use ephemeris::Engine;
use jyotish_core::{angular_distance, CalcSettings, Graha, Sign, SkyEventKind, ZodiacMode};
use jyotish_desk_lib::commands::compute_chart_blocking;
use jyotish_desk_lib::muhurta_commands::MuhurtaPlace;
use jyotish_desk_lib::mundane_commands::{
    mundane_chart_blocking, save_mundane_chart_blocking, MundaneEvent, MundaneKind, MundaneView,
    SaveMundaneRequest,
};
use jyotish_desk_lib::search_commands::{event_search_blocking, EventSearchSpec, SearchRegistry};
use jyotish_desk_lib::transit_tools_commands::sankranti::sankranti_list_blocking;
use serde_json::json;
use std::sync::Mutex;
use store::{
    BirthData, ChartKind, ChartRecord, FoldChoice, HomePlace, NewChart, NewClient, Place, Store,
    TimeCertainty, TzChoice,
};

/// Bir saniye, gün.
const SECOND: f64 = 1.0 / 86_400.0;
/// Bir yay saniyesi, derece.
const ARCSEC: f64 = 1.0 / 3600.0;

fn home(name: &str, lat: f64, lon: f64, tz: &str) -> HomePlace {
    HomePlace {
        place: Place {
            name: name.into(),
            country: String::new(),
            admin1: String::new(),
            lat,
            lon,
            geoname_id: None,
        },
        tz: TzChoice::Iana(tz.into()),
    }
}

fn at(place: &HomePlace) -> MuhurtaPlace {
    MuhurtaPlace {
        lat: place.place.lat,
        lon: place.place.lon,
        tz: place.tz.clone(),
    }
}

/// 2026-11-24T00:00:00Z: yerin bugünkü yılı 2026'dır.
fn now() -> Timestamp {
    Timestamp::from_second(1_795_478_400).expect("timestamp")
}

fn new_client(place: &HomePlace) -> NewClient {
    NewClient {
        name: "Example".into(),
        gender: None,
        chart: NewChart {
            label: "Natal".into(),
            kind: ChartKind::Natal,
            birth: BirthData {
                date: "2000-01-01".into(),
                time: None,
                time_certainty: TimeCertainty::Unknown,
                place: place.place.clone(),
                tz: place.tz.clone(),
                fold: None,
                notes: "Not copied".into(),
            },
        },
    }
}

fn event_store(place: &HomePlace) -> (Mutex<Store>, ChartRecord) {
    let mut store = Store::open_in_memory().expect("store");
    let (_, source) = store.create_client(&new_client(place)).expect("client");
    (Mutex::new(store), source)
}

fn save_request(
    source: &ChartRecord,
    place: &HomePlace,
    label: &str,
    settings: CalcSettings,
    jd_ut: f64,
) -> SaveMundaneRequest {
    SaveMundaneRequest {
        chart_id: source.id,
        chart_uuid: source.uuid.clone(),
        event: MundaneEvent {
            kind: MundaneKind::FullMoon,
            jd_ut,
        },
        place: place.clone(),
        settings,
        label: label.into(),
    }
}

fn sun_and_moon(view: &MundaneView) -> (f64, f64) {
    let lon = |g: Graha| {
        view.chart
            .grahas
            .iter()
            .find(|p| p.graha == g)
            .expect("graha")
            .sidereal_lon
    };
    (lon(Graha::Sun), lon(Graha::Moon))
}

#[test]
fn mundane_charts_open_at_the_event_moment() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let engine = Engine::spawn(root.join("../../data/ephe")).expect("spawn engine");
    let settings = CalcSettings::default();
    let delhi = home("Delhi", 28.6139, 77.2090, "Asia/Kolkata");
    let dallas = home("Dallas", 32.7767, -96.7970, "America/Chicago");
    let mut unsupported = delhi.clone();
    unsupported.tz = TzChoice::Fixed(0);
    let unsupported_now = "3003-04-26T00:00:00Z".parse().expect("accepted timestamp");
    let error = mundane_chart_blocking(
        &engine,
        None,
        at(&unsupported),
        settings.clone(),
        unsupported_now,
    )
    .expect_err("unsupported year");
    assert_eq!(error.code, "invalid_transit_input");
    assert_eq!(error.params.len(), 1);
    assert_eq!(error.params["field"], "moment");

    let chart = |event: Option<MundaneEvent>, place: &HomePlace, settings: &CalcSettings| {
        mundane_chart_blocking(&engine, event, at(place), settings.clone(), now())
            .expect("mundane chart")
    };

    // Olay seçilmeden: yerin bugünkü yılının (2026) Mesha Sankrantisi. An, Plan 26'nın
    // Sankranti listesindeki Koç satırının anıdır; Güneş sidereal 0°'dedir (Koç'un başı).
    let default = chart(None, &delhi, &settings);
    assert_eq!(default.event.kind, MundaneKind::Sankranti);
    let list = sankranti_list_blocking(&engine, Some(2026), at(&delhi), settings.clone(), now())
        .expect("sankranti list");
    let mesha = list
        .rows
        .iter()
        .find(|r| r.sankranti.sign == Sign::Aries)
        .expect("the year has a Mesha Sankranti");
    assert_eq!(default.event.jd_ut, mesha.sankranti.jd_ut);
    assert_eq!(default.local_minute, "2026-04-14 09:32");
    assert_eq!(default.chart.jd_ut, default.event.jd_ut);
    assert_eq!(
        (default.chart.geo_lat, default.chart.geo_lon),
        (28.6139, 77.2090)
    );
    let (sun, _) = sun_and_moon(&default);
    assert!(angular_distance(sun, 0.0) < ARCSEC, "{sun}");
    // Sankranti her zodyak kipinde siderealdir: tropikal-rasi ayarıyla da an aynıdır.
    let tropical = CalcSettings {
        zodiac: ZodiacMode::TropicalRasiSiderealNakshatra,
        ..settings.clone()
    };
    let same = chart(None, &delhi, &tropical);
    assert!((same.event.jd_ut - default.event.jd_ut).abs() < SECOND);
    // Harita, aynı anın ve yerin var olan harita hesabıdır.
    let direct = compute_chart_blocking(
        &engine,
        default.event.jd_ut,
        28.6139,
        77.2090,
        settings.clone(),
    )
    .expect("chart");
    assert_eq!(default.chart, direct);

    // Bir tutulmanın haritası: 8 Nisan 2024 tam güneş tutulması (olay aramasından), Dallas'ta.
    let registry = SearchRegistry::default();
    let found = event_search_blocking(
        &engine,
        &registry,
        EventSearchSpec {
            from_date: Some("2024-04-01".into()),
            to_date: Some("2024-04-30".into()),
            place: at(&dallas),
            kinds: vec![
                SkyEventKind::NewMoon,
                SkyEventKind::FullMoon,
                SkyEventKind::SolarEclipse,
            ],
            grahas: Vec::new(),
            settings: settings.clone(),
            natal: None,
        },
        1,
        now(),
    )
    .expect("event search");
    let row = |kind: SkyEventKind| {
        found
            .events
            .iter()
            .find(|e| e.event.kind == kind)
            .expect("row")
            .event
            .jd_ut
    };
    let eclipse = MundaneEvent {
        kind: MundaneKind::SolarEclipse,
        jd_ut: row(SkyEventKind::SolarEclipse),
    };
    let view = chart(Some(eclipse), &dallas, &settings);
    assert_eq!(view.event, eclipse);
    assert_eq!(view.chart.jd_ut, eclipse.jd_ut);
    // CDT: UTC−5.
    assert_eq!(view.local_minute, "2024-04-08 13:17");
    // Tutulma anında Güneş ile Ay kavuşmuştur (uzanım < 1°) ve ikisi de Balık'tadır.
    let (sun, moon) = sun_and_moon(&view);
    assert!(angular_distance(sun, moon) < 1.0, "{sun} {moon}");
    assert_eq!(
        (Sign::of(sun), Sign::of(moon)),
        (Sign::Pisces, Sign::Pisces)
    );
    // Aynı an başka bir yerde: grahalar aynı, lagna başka.
    let elsewhere = chart(Some(eclipse), &delhi, &settings);
    assert_eq!(sun_and_moon(&elsewhere), (sun, moon));
    assert_ne!(elsewhere.chart.lagna.sign, view.chart.lagna.sign);
    // Yeni ay ve dolunay satırları da aynı yoldan açılır: yeni ayda uzanım 0°, dolunayda 180°.
    let new_moon = chart(
        Some(MundaneEvent {
            kind: MundaneKind::NewMoon,
            jd_ut: row(SkyEventKind::NewMoon),
        }),
        &dallas,
        &settings,
    );
    let (sun, moon) = sun_and_moon(&new_moon);
    assert!(angular_distance(sun, moon) < ARCSEC);
    let full_moon = chart(
        Some(MundaneEvent {
            kind: MundaneKind::FullMoon,
            jd_ut: row(SkyEventKind::FullMoon),
        }),
        &dallas,
        &settings,
    );
    let (sun, moon) = sun_and_moon(&full_moon);
    assert!(180.0 - angular_distance(sun, moon) < ARCSEC);

    // Hatalar yalnızca alan adını taşır.
    let field = |event: Option<MundaneEvent>, place: MuhurtaPlace| {
        let e = mundane_chart_blocking(&engine, event, place, settings.clone(), now()).unwrap_err();
        assert_eq!(e.code, "invalid_transit_input");
        assert_eq!(e.params.len(), 1);
        e.params["field"].clone()
    };
    let bad_place = MuhurtaPlace {
        lat: 95.0,
        ..at(&delhi)
    };
    assert_eq!(field(None, bad_place.clone()), "place");
    assert_eq!(field(Some(eclipse), bad_place), "place");
    for jd_ut in [f64::NAN, 0.0, 9e9] {
        let event = MundaneEvent {
            kind: MundaneKind::FullMoon,
            jd_ut,
        };
        assert_eq!(field(Some(event), at(&delhi)), "moment");
    }

    // At 11:59:59.125 UT, a +0.75 s LMT offset stays before noon. Rounding the
    // offset to +1 s would show 12:00 even though the saved time is 11:59:59.875.
    let lmt = HomePlace {
        place: Place {
            lon: 0.003125,
            ..delhi.place.clone()
        },
        tz: TzChoice::Lmt,
    };
    let event = MundaneEvent {
        kind: MundaneKind::FullMoon,
        jd_ut: 2_451_545.0 - 0.875 * SECOND,
    };
    let preview = chart(Some(event), &lmt, &settings);
    let mut store = Store::open_in_memory().expect("store");
    let (_, source) = store.create_client(&new_client(&delhi)).expect("client");
    let saved = save_mundane_chart_blocking(
        &Mutex::new(store),
        SaveMundaneRequest {
            chart_id: source.id,
            chart_uuid: source.uuid,
            event,
            place: lmt,
            settings,
            label: "Full moon".into(),
        },
    )
    .expect("event chart");
    assert_eq!(saved.resolved.jd_ut, event.jd_ut);
    let minute = format!(
        "{} {}",
        saved.birth.date,
        &saved.birth.time.as_deref().expect("time")[..5]
    );
    assert_eq!(minute, "2000-01-01 11:59");
    assert_eq!(preview.local_minute, minute);
}

#[test]
fn saving_preserves_the_displayed_event_place_and_settings() {
    let mut store = Store::open_in_memory().expect("store");
    let delhi = home("Delhi", 28.6139, 77.209, "Asia/Kolkata");
    let dallas = home("Dallas", 32.7767, -96.797, "America/Chicago");
    let new_york = home("New York", 40.7128, -74.006, "America/New_York");
    let (client, source) = store.create_client(&new_client(&delhi)).expect("client");
    let mut prefs = store.app_prefs().expect("preferences");
    prefs.home_place = Some(dallas.clone());
    store.set_app_prefs(&prefs).expect("home place");
    let store = Mutex::new(store);
    let settings = CalcSettings {
        zodiac: ZodiacMode::TropicalRasiSiderealNakshatra,
        ..CalcSettings::default()
    };
    let event = MundaneEvent {
        kind: MundaneKind::SolarEclipse,
        jd_ut: 2_460_409.262_079,
    };
    let request = |place, event| SaveMundaneRequest {
        chart_id: source.id,
        chart_uuid: source.uuid.clone(),
        event,
        place,
        settings: settings.clone(),
        label: "Solar eclipse".into(),
    };
    for (place, offset) in [
        (delhi, 19_800),
        (dallas, -18_000),
        (new_york.clone(), -14_400),
    ] {
        let saved = save_mundane_chart_blocking(&store, request(place.clone(), event))
            .expect("event chart");
        assert_eq!(saved.kind, ChartKind::Event);
        assert_eq!(saved.client_id, client.id);
        assert_eq!(saved.label, "Solar eclipse");
        assert_eq!(saved.birth.place, place.place);
        assert_eq!(saved.birth.tz, place.tz);
        assert_eq!(saved.birth.time_certainty, TimeCertainty::Exact);
        assert!(saved.birth.notes.is_empty());
        assert_eq!(saved.resolved.jd_ut, event.jd_ut);
        assert_eq!(saved.resolved.offset_secs, offset);
        let s = store.lock().expect("store");
        assert_eq!(
            s.calc_settings(saved.id).expect("settings").settings(),
            &settings
        );
        assert_eq!(
            s.client(client.id).expect("client").last_chart_id,
            Some(source.id)
        );
    }

    // The later side of the New York overlap: 06:30 UTC is 01:30 EST, not EDT.
    let jd_ut = 2_440_587.5 + 1_730_615_400.125 / 86_400.0;
    let fold_event = MundaneEvent { jd_ut, ..event };
    let saved = save_mundane_chart_blocking(&store, request(new_york.clone(), fold_event))
        .expect("overlap");
    assert_eq!(saved.birth.fold, Some(FoldChoice::Later));
    assert_eq!(saved.birth.date, "2024-11-03");
    assert_eq!(saved.resolved.jd_ut, jd_ut);

    // Fractional local mean time offsets must not move the saved event.
    let lmt = HomePlace {
        tz: TzChoice::Lmt,
        ..new_york.clone()
    };
    let saved = save_mundane_chart_blocking(&store, request(lmt, event)).expect("local mean time");
    assert_eq!(saved.resolved.jd_ut, event.jd_ut);

    let wrong = HomePlace {
        tz: TzChoice::Fixed(i32::MIN),
        ..new_york.clone()
    };
    let err = save_mundane_chart_blocking(&store, request(wrong, event)).unwrap_err();
    assert_eq!(err.code, "invalid_transit_input");
    assert_eq!(err.params.len(), 1);
    assert_eq!(err.params["field"], "place");
    let err = save_mundane_chart_blocking(
        &store,
        request(
            new_york.clone(),
            MundaneEvent {
                jd_ut: 0.0,
                ..event
            },
        ),
    )
    .unwrap_err();
    assert_eq!(err.params.len(), 1);
    assert_eq!(err.params["field"], "moment");
    let mut invalid_settings = request(new_york, event);
    invalid_settings.settings.schema_version = 0;
    assert!(save_mundane_chart_blocking(&store, invalid_settings).is_err());
    assert_eq!(
        store
            .lock()
            .expect("store")
            .charts_of(client.id)
            .expect("charts")
            .len(),
        6
    );
}

#[test]
fn repeated_event_save_reuses_the_record_and_distinguishes_changed_inputs() {
    let chicago = home("Chicago", 41.8781, -87.6298, "America/Chicago");
    let new_york = home("New York", 40.7128, -74.006, "America/New_York");
    let (store, source) = event_store(&chicago);
    let settings = CalcSettings::default();
    let jd_ut = 2_451_545.0;
    let initial_count = store
        .lock()
        .expect("store")
        .charts_of(source.client_id)
        .expect("charts")
        .len();

    let first = save_mundane_chart_blocking(
        &store,
        save_request(&source, &chicago, "  Full moon  ", settings.clone(), jd_ut),
    )
    .expect("first save");
    let repeated = save_mundane_chart_blocking(
        &store,
        save_request(&source, &chicago, "  Full moon  ", settings.clone(), jd_ut),
    )
    .expect("repeated save");
    assert_eq!(repeated, first);
    assert_eq!(repeated.id, first.id);
    assert_eq!(repeated.uuid, first.uuid);
    assert_eq!(first.label, "Full moon");
    assert_eq!(
        store
            .lock()
            .expect("store")
            .charts_of(source.client_id)
            .expect("charts")
            .len(),
        initial_count + 1
    );

    let changed_label = save_mundane_chart_blocking(
        &store,
        save_request(&source, &chicago, "Other event", settings.clone(), jd_ut),
    )
    .expect("changed label");
    assert_ne!(changed_label.id, first.id);

    let changed_settings = save_mundane_chart_blocking(
        &store,
        save_request(
            &source,
            &chicago,
            "  Full moon  ",
            CalcSettings {
                zodiac: ZodiacMode::TropicalRasiSiderealNakshatra,
                ..settings.clone()
            },
            jd_ut,
        ),
    )
    .expect("changed settings");
    assert_ne!(changed_settings.id, first.id);

    let changed_place = save_mundane_chart_blocking(
        &store,
        save_request(&source, &new_york, "  Full moon  ", settings.clone(), jd_ut),
    )
    .expect("changed place");
    assert_ne!(changed_place.id, first.id);

    let changed_jd = save_mundane_chart_blocking(
        &store,
        save_request(&source, &chicago, "  Full moon  ", settings, jd_ut + 1.0),
    )
    .expect("changed moment");
    assert_ne!(changed_jd.id, first.id);
    assert_eq!(
        store
            .lock()
            .expect("store")
            .charts_of(source.client_id)
            .expect("charts")
            .len(),
        initial_count + 5
    );
}

#[test]
fn a_deleted_event_save_is_created_again() {
    let chicago = home("Chicago", 41.8781, -87.6298, "America/Chicago");
    let (store, source) = event_store(&chicago);
    let request = || {
        save_request(
            &source,
            &chicago,
            "Full moon",
            CalcSettings::default(),
            2_451_545.0,
        )
    };

    let deleted = save_mundane_chart_blocking(&store, request()).expect("first save");
    store
        .lock()
        .expect("store")
        .delete_chart(deleted.id)
        .expect("delete");
    let recreated = save_mundane_chart_blocking(&store, request()).expect("save after delete");

    assert_ne!(recreated.uuid, deleted.uuid);
    assert_eq!(
        store
            .lock()
            .expect("store")
            .charts_of(source.client_id)
            .expect("charts")
            .len(),
        2
    );
}

#[test]
fn a_natal_chart_with_identical_birth_is_not_reused() {
    let chicago = home("Chicago", 41.8781, -87.6298, "America/Chicago");
    let (store, source) = event_store(&chicago);
    let settings = CalcSettings::default();
    let request = || {
        save_request(
            &source,
            &chicago,
            "Full moon",
            settings.clone(),
            2_451_545.0,
        )
    };
    let event = save_mundane_chart_blocking(&store, request()).expect("event");
    let natal = store
        .lock()
        .expect("store")
        .add_chart_with_settings(
            source.client_id,
            &NewChart {
                label: event.label.clone(),
                kind: ChartKind::Natal,
                birth: event.birth.clone(),
            },
            &settings,
        )
        .expect("natal");
    assert_eq!(natal.birth, event.birth);
    store
        .lock()
        .expect("store")
        .delete_chart(event.id)
        .expect("delete event");

    let saved = save_mundane_chart_blocking(&store, request()).expect("new event");
    assert_ne!(saved.id, natal.id);
    assert_eq!(saved.kind, ChartKind::Event);
    assert_eq!(saved.birth, natal.birth);
}

#[test]
fn repeated_chicago_overlap_save_leaves_one_event_chart() {
    let chicago = home("Chicago", 41.8781, -87.6298, "America/Chicago");
    let (store, source) = event_store(&chicago);
    let jd_ut = 2_440_587.5 + 1_730_619_000.125 / 86_400.0;
    let request = || {
        save_request(
            &source,
            &chicago,
            "Full moon",
            CalcSettings::default(),
            jd_ut,
        )
    };

    let first = save_mundane_chart_blocking(&store, request()).expect("first overlap save");
    let second = save_mundane_chart_blocking(&store, request()).expect("second overlap save");
    let event_count = store
        .lock()
        .expect("store")
        .charts_of(source.client_id)
        .expect("charts")
        .into_iter()
        .filter(|chart| chart.kind == ChartKind::Event)
        .count();

    assert_eq!(first.id, second.id);
    assert_eq!(first.birth.fold, Some(FoldChoice::Later));
    assert_eq!(event_count, 1);
}

#[test]
fn a_queued_save_cannot_write_to_a_replacement_charts_client() {
    let place = home("Delhi", 28.6139, 77.209, "Asia/Kolkata");
    let input = new_client(&place);
    let mut store = Store::open_in_memory().expect("store");
    let (original, _) = store.create_client(&input).expect("original client");
    let source = store.add_chart(original.id, &input.chart).expect("source");
    let queued = serde_json::from_value::<SaveMundaneRequest>(json!({
        "chart_id": source.id,
        "chart_uuid": source.uuid,
        "event": { "kind": "FullMoon", "jd_ut": 2_451_545.0 },
        "place": place,
        "settings": CalcSettings::default(),
        "label": "Full moon"
    }))
    .expect("queued request");
    store.delete_chart(source.id).expect("delete source");
    let (other, replacement) = store.create_client(&input).expect("replacement client");
    assert_ne!(other.id, original.id);
    assert_eq!(replacement.id, source.id);
    assert_ne!(replacement.uuid, source.uuid);

    let store = Mutex::new(store);
    let error = save_mundane_chart_blocking(&store, queued).expect_err("stale source must fail");
    assert_eq!(error.code, "not_found");
    assert_eq!(error.params["what"], "chart");
    assert_eq!(error.params["id"], source.id.to_string());
    assert_eq!(error.params.len(), 2);
    let store = store.lock().unwrap();
    assert_eq!(store.charts_of(other.id).unwrap(), [replacement]);
    assert_eq!(store.charts_of(original.id).unwrap().len(), 1);
}
