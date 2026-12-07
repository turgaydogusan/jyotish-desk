//! Geriye uyum (yol haritası Plan 30, §8): `SkyEventKind` genişleyince önceki sürümlerin yazdığı
//! JSON okunmayı sürdürür. Olay türleri üç yerde durur: arayüzün panel ayarında (düzenle birlikte
//! saklanır; arayüzün toleranslı ayrıştırıcısı okur), olay aramasının isteğinde (`EventSpec`;
//! saklanmaz) ve hiçbir kayıtlı aramada: kayıtlı arama bir `ChartQuery`'dir ve olay türü
//! taşımaz. Bu testler adların ve sıranın değişmediğini, eski JSON'un okunduğunu sabitler.

use super::*;
use crate::graha::Graha;

/// Plan 22'den Plan 29'a dek yazılan dokuz ad, `SkyEventKind::ALL` sırasıyla.
const EARLIER_KINDS: [&str; 9] = [
    "SignIngress",
    "NakshatraIngress",
    "StationRetrograde",
    "StationDirect",
    "Conjunction",
    "NewMoon",
    "FullMoon",
    "TransitToNatal",
    "HouseFromNatalMoon",
];

#[test]
fn the_earlier_kind_names_and_their_order_are_unchanged() {
    // Önceki dokuz tür aynı adla ve aynı sırada, listenin başındadır; yeniler sona eklenmiştir.
    let names: Vec<String> = SkyEventKind::ALL
        .iter()
        .map(|k| serde_json::to_string(k).unwrap())
        .collect();
    let earlier: Vec<String> = EARLIER_KINDS.iter().map(|n| format!("\"{n}\"")).collect();
    assert_eq!(names[..9], earlier[..]);
    assert_eq!(names[9..], ["\"SolarEclipse\"", "\"LunarEclipse\""]);
    // Sıralama da (`Ord`) önceki türler için aynıdır: yeni türler hepsinden sonra gelir.
    let mut sorted = SkyEventKind::ALL;
    sorted.sort();
    assert_eq!(sorted, SkyEventKind::ALL);
    // Önceki türlerin "graha ister" ve "harita ister" yanıtları değişmedi.
    let uses: Vec<bool> = SkyEventKind::ALL[..9]
        .iter()
        .map(|k| k.uses_grahas())
        .collect();
    assert_eq!(
        uses,
        [true, true, true, true, true, false, false, true, false]
    );
    let natal: Vec<bool> = SkyEventKind::ALL[..9]
        .iter()
        .map(|k| k.needs_natal())
        .collect();
    assert_eq!(
        natal,
        [false, false, false, false, false, false, false, true, true]
    );
}

#[test]
fn an_event_search_written_before_the_eclipse_kinds_still_loads() {
    // Önceki sürümün yazdığı istek: dokuz türün hepsi, yeni türler yok.
    let old = r#"{"from_jd_ut":2451545.0,"to_jd_ut":2451910.0,"kinds":["SignIngress","NakshatraIngress","StationRetrograde","StationDirect","Conjunction","NewMoon","FullMoon","TransitToNatal","HouseFromNatalMoon"],"grahas":["Jupiter","Saturn"]}"#;
    let spec: EventSpec = serde_json::from_str(old).unwrap();
    assert_eq!(spec.kinds, SkyEventKind::ALL[..9]);
    assert_eq!(spec.grahas, [Graha::Jupiter, Graha::Saturn]);
    assert!(spec.validate(true).is_ok());
    // Aynı JSON yeniden yazılır: alan eklenmedi, ad değişmedi.
    assert_eq!(serde_json::to_string(&spec).unwrap(), old);

    // Önceki sürümün yazdığı bir olay da okunur ve aynı biçimde yazılır (`SkyEvent`'e alan
    // eklenmedi).
    let event = r#"{"kind":"FullMoon","jd_ut":2451552.5,"grahas":["Sun","Moon"],"sign":"Cancer","nakshatra":8,"house":null}"#;
    let parsed: SkyEvent = serde_json::from_str(event).unwrap();
    assert_eq!(parsed.kind, SkyEventKind::FullMoon);
    assert_eq!(serde_json::to_string(&parsed).unwrap(), event);

    // Yeni türler aynı yoldan okunur.
    let new = r#"{"from_jd_ut":2451545.0,"to_jd_ut":2451910.0,"kinds":["SolarEclipse","LunarEclipse"],"grahas":[]}"#;
    let spec: EventSpec = serde_json::from_str(new).unwrap();
    assert_eq!(
        spec.kinds,
        [SkyEventKind::SolarEclipse, SkyEventKind::LunarEclipse]
    );
    assert!(spec.validate(false).is_ok());
}

#[test]
fn a_saved_chart_search_written_before_the_eclipse_kinds_still_loads() {
    // Kayıtlı arama bir `ChartQuery`'dir (`saved_searches.query_json`); olay türü taşımaz.
    // Önceki sürümün yazdığı kayıt aynen okunur, denetimden geçer ve aynı JSON'a yazılır.
    let saved = r#"{"all_of":[{"cond":{"GrahaInSign":{"graha":"Mars","signs":["Aries","Scorpio"],"varga":"D1"}},"negate":false},{"cond":{"MoonPhase":{"tithis":[15,30],"paksha":null}},"negate":true}],"scope":{"tags":["aile"],"kind":"Natal","exclude_prashna":true}}"#;
    let query: ChartQuery = serde_json::from_str(saved).unwrap();
    assert_eq!(query.all_of.len(), 2);
    assert!(query.validate().is_ok());
    assert_eq!(serde_json::to_string(&query).unwrap(), saved);
}
