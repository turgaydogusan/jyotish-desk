//! Varshaphala II el örnekleri (yol haritası §4.14, Plan 28; ileri modüller spec'i §13): beklenen
//! değerler kuraldan elle türetilir (`derivation`), başka yazılımın çıktısı olamaz (K9). Alt
//! klasörler `tests/golden/modules/varsha/` altındadır: `panchavargiya/` (beş kalem ve bala),
//! `year_lord/` (beş görev, adaylar ve seçim) ve `saham/` (on iki saham, gece biçimi ve 30°
//! kuralı). Tablolar ve onay bekleyen varyant noktaları `varsha/REVIEW.md`'dedir. Boylamlar
//! sidereal sayılır (rasi çerçevesi).

use std::path::PathBuf;

use jyotish_core::varsha::{
    is_day_chart, panchavargiya_bala, sahams, year_facts, year_lord, PanchaPart, PanchaStanding,
    SahamId, TajikaAspectKind, YearLordRule, YearOffice, SAHAM_FORMULAS,
};
use jyotish_core::{Graha, Sign};
use serde::de::DeserializeOwned;
use serde::Deserialize;

/// Örnek silmek testi düşürür.
const MIN_PANCHAVARGIYA: usize = 8;
const MIN_YEAR_LORD: usize = 5;
const MIN_SAHAM: usize = 4;
/// Örneklerdeki puanlar altı ondalığa yuvarlanmıştır.
const POINT_TOLERANCE: f64 = 1e-6;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Fixture<X, I> {
    id: String,
    source: String,
    rule_ref: String,
    derivation: Vec<String>,
    input: I,
    expected: X,
}

/// Bir dizinin el örnekleri, ortak denetimleriyle: en az sayı, dosya adı, kaynak, gönderme ve
/// türetme adımları.
fn load<X: DeserializeOwned, I: DeserializeOwned>(series: &str, min: usize) -> Vec<Fixture<X, I>> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/golden/modules/varsha")
        .join(series);
    let mut paths: Vec<PathBuf> = std::fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("cannot read {}: {e}", dir.display()))
        .map(|e| e.expect("dir entry").path())
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .collect();
    paths.sort();
    assert!(
        paths.len() >= min,
        "{series}: {} hand fixtures, at least {min} required",
        paths.len()
    );
    paths
        .into_iter()
        .map(|p| {
            let text =
                std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
            let f: Fixture<X, I> =
                serde_json::from_str(&text).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
            assert_eq!(
                p.file_stem().and_then(|s| s.to_str()),
                Some(f.id.as_str()),
                "id must equal the file name"
            );
            // Başka yazılımın çıktısı fixture olamaz (K9).
            assert_eq!(f.source, "hand", "{}: only hand-derived fixtures", f.id);
            assert!(!f.rule_ref.trim().is_empty(), "{}: rule_ref", f.id);
            assert!(
                !f.derivation.is_empty() && f.derivation.iter().all(|s| !s.trim().is_empty()),
                "{}: derivation steps",
                f.id
            );
            f
        })
        .collect()
}

fn close(got: f64, want: f64, id: &str, what: &str) {
    assert!(
        (got - want).abs() <= POINT_TOLERANCE,
        "{id}: {what}: got {got}, expected {want}"
    );
}

/// Yedi grahanın boylamı (Güneş … Satürn) ve puanı sorulan graha.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct BalaInput {
    lons: [f64; 7],
    graha: Graha,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct BalaExpected {
    kshetra: PanchaPart,
    uccha: f64,
    hadda: PanchaPart,
    drekkana: PanchaPart,
    navamsha: PanchaPart,
    total: f64,
    bala: f64,
}

fn bala_fixtures() -> Vec<Fixture<BalaExpected, BalaInput>> {
    load("panchavargiya", MIN_PANCHAVARGIYA)
}

#[test]
fn panchavargiya_fixtures_match_the_engine() {
    for f in bala_fixtures() {
        let got = panchavargiya_bala(&f.input.lons)[f.input.graha as usize];
        assert_eq!(got.graha, f.input.graha, "{}", f.id);
        let parts = [
            ("kshetra", got.kshetra, f.expected.kshetra),
            ("hadda", got.hadda, f.expected.hadda),
            ("drekkana", got.drekkana, f.expected.drekkana),
            ("navamsha", got.navamsha, f.expected.navamsha),
        ];
        for (name, part, want) in parts {
            assert_eq!(
                (part.lord, part.standing),
                (want.lord, want.standing),
                "{}: {name}",
                f.id
            );
            close(part.points, want.points, &f.id, name);
        }
        close(got.uccha, f.expected.uccha, &f.id, "uccha");
        close(got.total, f.expected.total, &f.id, "total");
        close(got.bala, f.expected.bala, &f.id, "bala");
        // Örneğin kendi aritmetiği: beş kalemin toplamı ve dörde bölümü.
        let sum = f.expected.kshetra.points
            + f.expected.uccha
            + f.expected.hadda.points
            + f.expected.drekkana.points
            + f.expected.navamsha.points;
        assert!((sum - f.expected.total).abs() < 5e-6, "{}: parts sum", f.id);
        assert!(
            (f.expected.total / 4.0 - f.expected.bala).abs() < 5e-6,
            "{}: total over four",
            f.id
        );
    }
}

/// İki lagna boylamı, tamamlanan yıl ve yıllık haritanın yedi grahası.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct LordInput {
    natal_lagna_lon: f64,
    annual_lagna_lon: f64,
    age: u8,
    lons: [f64; 7],
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct CandidateExpected {
    graha: Graha,
    offices: Vec<YearOffice>,
    bala: f64,
    lagna_house: u8,
    lagna_aspect: Option<TajikaAspectKind>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct LordExpected {
    day: bool,
    /// Beş görevi tutan grahalar, görev sırasında.
    holders: [Graha; 5],
    candidates: Vec<CandidateExpected>,
    lord: Graha,
    rule: YearLordRule,
}

fn lord_fixtures() -> Vec<Fixture<LordExpected, LordInput>> {
    load("year_lord", MIN_YEAR_LORD)
}

#[test]
fn year_lord_fixtures_match_the_engine() {
    for f in lord_fixtures() {
        let i = &f.input;
        let facts = year_facts(
            Sign::of(i.natal_lagna_lon),
            Sign::of(i.annual_lagna_lon),
            i.age,
        );
        let day = is_day_chart(i.annual_lagna_lon, i.lons[0]);
        assert_eq!(day, f.expected.day, "{}: day", f.id);
        let got = year_lord(&facts, &i.lons, day);
        assert_eq!(
            got.candidates.len(),
            f.expected.candidates.len(),
            "{}: candidates",
            f.id
        );
        for (c, want) in got.candidates.iter().zip(&f.expected.candidates) {
            assert_eq!(
                (c.graha, &c.offices, c.lagna_house, c.lagna_aspect),
                (
                    want.graha,
                    &want.offices,
                    want.lagna_house,
                    want.lagna_aspect
                ),
                "{}: candidate",
                f.id
            );
            close(c.bala.bala, want.bala, &f.id, "candidate bala");
        }
        assert_eq!(
            (got.lord, got.rule),
            (f.expected.lord, f.expected.rule),
            "{}",
            f.id
        );
        // Örneğin kendi tutarlılığı: beş görevin her biri bir adayın görevidir ve adayların
        // görevleri `holders` ile aynı grahayı gösterir.
        for (office, holder) in YearOffice::ALL.into_iter().zip(f.expected.holders) {
            let owner = f
                .expected
                .candidates
                .iter()
                .find(|c| c.offices.contains(&office))
                .unwrap_or_else(|| panic!("{}: {office:?} has no candidate", f.id));
            assert_eq!(owner.graha, holder, "{}: {office:?}", f.id);
        }
    }
}

#[test]
fn the_fixtures_cover_the_standings_the_offices_and_the_rules() {
    let bala = bala_fixtures();
    let parts: Vec<PanchaPart> = bala
        .iter()
        .flat_map(|f| {
            [
                f.expected.kshetra,
                f.expected.hadda,
                f.expected.drekkana,
                f.expected.navamsha,
            ]
        })
        .collect();
    for standing in [
        PanchaStanding::Own,
        PanchaStanding::Friend,
        PanchaStanding::Neutral,
        PanchaStanding::Enemy,
    ] {
        assert!(
            parts.iter().any(|p| p.standing == standing),
            "no fixture with {standing:?}"
        );
    }
    // Derin yücelme (20), derin düşüş (0) ve kesirli bir uccha puanı.
    assert!(bala.iter().any(|f| f.expected.uccha == 20.0));
    assert!(bala.iter().any(|f| f.expected.uccha == 0.0));
    assert!(bala.iter().any(|f| f.expected.uccha.fract() != 0.0));
    // En az bir örnekte graha kendi burcundadır.
    assert!(bala
        .iter()
        .any(|f| f.expected.kshetra.standing == PanchaStanding::Own));

    let lords = lord_fixtures();
    assert!(lords.iter().any(|f| f.expected.day));
    assert!(lords.iter().any(|f| !f.expected.day));
    assert!(lords
        .iter()
        .any(|f| f.expected.rule == YearLordRule::Strongest));
    assert!(lords
        .iter()
        .any(|f| f.expected.rule == YearLordRule::MunthaLord));
    // Balası seçilenden yüksek ama lagnaya bakmayan bir aday.
    assert!(lords.iter().any(|f| {
        let chosen = f
            .expected
            .candidates
            .iter()
            .find(|c| c.graha == f.expected.lord)
            .expect("the lord is a candidate");
        f.expected
            .candidates
            .iter()
            .any(|c| c.lagna_aspect.is_none() && c.bala > chosen.bala)
    }));
    // Üç görev tutan bir aday ve beş ayrı adaylı bir örnek.
    assert!(lords
        .iter()
        .any(|f| f.expected.candidates.iter().any(|c| c.offices.len() >= 3)));
    assert!(lords.iter().any(|f| f.expected.candidates.len() == 5));
    // Eşitlik kuralları (daha çok görev, görev sırası) gerçek konumlarda uccha puanının
    // sürekliliği yüzünden kurulamaz: `year_lord.rs`'in birim testlerindedir.
}

/// Yıl lagnası ve yıllık haritanın yedi grahası.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct SahamInput {
    lagna_lon: f64,
    lons: [f64; 7],
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct SahamRow {
    id: SahamId,
    swapped: bool,
    shifted: bool,
    lon: f64,
    sign: Sign,
    lord: Graha,
    house: u8,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct SahamExpected {
    day: bool,
    sahams: Vec<SahamRow>,
}

fn saham_fixtures() -> Vec<Fixture<SahamExpected, SahamInput>> {
    load("saham", MIN_SAHAM)
}

#[test]
fn saham_fixtures_match_the_engine() {
    for f in saham_fixtures() {
        let day = is_day_chart(f.input.lagna_lon, f.input.lons[0]);
        assert_eq!(day, f.expected.day, "{}: day", f.id);
        let got = sahams(f.input.lagna_lon, &f.input.lons, day);
        assert_eq!(got.len(), f.expected.sahams.len(), "{}", f.id);
        for (s, want) in got.iter().zip(&f.expected.sahams) {
            assert_eq!(
                (s.id, s.swapped, s.shifted, s.sign, s.lord, s.house),
                (
                    want.id,
                    want.swapped,
                    want.shifted,
                    want.sign,
                    want.lord,
                    want.house
                ),
                "{}",
                f.id
            );
            close(s.lon, want.lon, &f.id, "saham lon");
            // Örneğin kendi tutarlılığı: burç boylamdan okunur.
            assert_eq!(want.sign, Sign::of(want.lon), "{}: {:?}", f.id, want.id);
        }
    }
}

#[test]
fn the_saham_fixtures_list_the_whole_table_by_day_and_by_night() {
    let fixtures = saham_fixtures();
    assert!(fixtures.iter().any(|f| f.expected.day));
    assert!(fixtures.iter().any(|f| !f.expected.day));
    for f in &fixtures {
        // Her örnek on iki sahamı tablo sırasında yazar.
        let ids: Vec<SahamId> = f.expected.sahams.iter().map(|s| s.id).collect();
        let table: Vec<SahamId> = SAHAM_FORMULAS.iter().map(|x| x.id).collect();
        assert_eq!(ids, table, "{}", f.id);
        // Gece biçimi yalnızca gece haritasında ve yalnızca işaretli sahamlarda kullanılır.
        for (row, formula) in f.expected.sahams.iter().zip(SAHAM_FORMULAS) {
            assert_eq!(
                row.swapped,
                formula.night_swap && !f.expected.day,
                "{}: {:?}",
                f.id,
                row.id
            );
        }
    }
    let rows: Vec<&SahamRow> = fixtures.iter().flat_map(|f| &f.expected.sahams).collect();
    // 30° kuralı iki yönde de görülür; Roga'da lagna yayın ucudur ve hiç eklenmez.
    assert!(rows.iter().filter(|r| r.shifted).count() >= 10);
    assert!(rows.iter().filter(|r| !r.shifted).count() >= 10);
    assert!(rows
        .iter()
        .filter(|r| r.id == SahamId::Roga)
        .all(|r| !r.shifted));
    // Punya, gündüz ve gece örneklerinin ikisinde de vardır ve gece biçimi görülür.
    assert!(rows.iter().any(|r| r.id == SahamId::Punya && r.swapped));
    assert!(rows.iter().any(|r| r.id == SahamId::Punya && !r.swapped));
}
