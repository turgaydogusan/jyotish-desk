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
    mundane_chart_blocking, MundaneEvent, MundaneKind, MundaneView,
};
use jyotish_desk_lib::search_commands::{event_search_blocking, EventSearchSpec, SearchRegistry};
use jyotish_desk_lib::transit_tools_commands::sankranti::sankranti_list_blocking;
use store::{HomePlace, Place, TzChoice};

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
    assert_eq!(default.offset_secs, 19_800);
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
    assert_eq!(view.offset_secs, -18_000);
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
}
