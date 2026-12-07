//! Varshaphala raporunun Tajika bölümü, gerçek `Engine` ile (yol haritası §4.14, Plan 28; ileri
//! modüller spec'i §13). Tek test: süreçte yalnızca bir SE örneği açılabilir. Ayrı dosyadır:
//! `tests/varsha.rs` ve `tests/modules.rs` değişmez. Üç çapraz denetim: gündüz-gece okuması
//! yıllık haritanın gün doğumu ve batımıyla; yıl lordu seçimi adayların dökümünden yeniden;
//! sahamlar yıllık haritanın boylamlarından ayrı bir yazımla.

use std::path::PathBuf;

use atlas::Timestamp;
use ephemeris::Engine;
use jyotish_core::dignity::sign_lord;
use jyotish_core::varsha::{
    SahamId, SahamPoint, TajikaReport, YearLordRule, YearOffice, MAX_VARSHA_AGE, TAJIKA_METHOD,
};
use jyotish_core::{Chart, ChartInput, Graha, Sign};
use jyotish_desk_lib::muhurta_commands::MuhurtaPlace;
use jyotish_desk_lib::varsha_commands::compute_varsha_blocking;
use serde_json::Value;
use store::TzChoice;

/// Ufka bu denli yakın (gün) dönüşlerde iki gündüz tanımı ayrışabilir: lagna Güneş'in merkezinin
/// geometrik ufkudur; gün doğumu kırılmayı ve diskin kenarını da sayar.
const HORIZON_MARGIN_DAYS: f64 = 10.0 / 1440.0;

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

fn wrap(deg: f64) -> f64 {
    deg.rem_euclid(360.0)
}

/// Sahamın ikinci yazımı: iki yayın toplamı çıkan → eksilen yayını veriyorsa lagna aradadır.
fn saham_by_arcs(minuend: f64, subtrahend: f64, lagna: f64) -> (f64, bool) {
    let whole = wrap(minuend - subtrahend);
    let between = (wrap(lagna - subtrahend) + wrap(minuend - lagna) - whole).abs() < 1e-9;
    let shift = if between { 0.0 } else { 30.0 };
    (wrap(minuend - subtrahend + lagna + shift), !between)
}

fn check_year_lord(id: &str, chart: &Chart, t: &TajikaReport, holders: [Graha; 3]) {
    let y = &t.year_lord;
    let holder = |office: YearOffice| {
        y.candidates
            .iter()
            .find(|c| c.offices.contains(&office))
            .unwrap_or_else(|| panic!("{id}: {office:?} has no candidate"))
            .graha
    };
    // Tablo riski taşımayan üç görev Plan 27'nin olgularıdır; gün-gece lordu haritadan okunur.
    assert_eq!(holder(YearOffice::MunthaLord), holders[0], "{id}");
    assert_eq!(holder(YearOffice::NatalLagnaLord), holders[1], "{id}");
    assert_eq!(holder(YearOffice::AnnualLagnaLord), holders[2], "{id}");
    let luminary = if t.day { Graha::Sun } else { Graha::Moon };
    assert_eq!(
        holder(YearOffice::DayNightLord),
        sign_lord(chart.grahas[luminary as usize].sign),
        "{id}: day-night lord"
    );
    assert!(!holder(YearOffice::TrirashiLord).is_node(), "{id}");
    let offices: usize = y.candidates.iter().map(|c| c.offices.len()).sum();
    assert_eq!(offices, 5, "{id}: five offices");
    for c in &y.candidates {
        let g = &chart.grahas[c.graha as usize];
        assert_eq!(c.lagna_house, g.sign.house_from(chart.lagna.sign), "{id}");
        assert_eq!(
            c.lagna_aspect.is_some(),
            !matches!(c.lagna_house, 2 | 6 | 8 | 12),
            "{id}: {:?}",
            c.graha
        );
        let b = &c.bala;
        let sum =
            b.kshetra.points + b.uccha + b.hadda.points + b.drekkana.points + b.navamsha.points;
        assert!((sum - b.total).abs() < 1e-9 && (b.total / 4.0 - b.bala).abs() < 1e-9);
        assert!(b.bala > 3.0 && b.bala <= 20.0, "{id}: bala {}", b.bala);
        assert_eq!(b.kshetra.lord, sign_lord(g.sign), "{id}: sign lord");
    }
    // Seçim, dökümden yeniden: lagnaya bakanların en güçlüsü; hiçbiri bakmıyorsa muntha lordu.
    let seeing: Vec<_> = y
        .candidates
        .iter()
        .filter(|c| c.lagna_aspect.is_some())
        .collect();
    match y.rule {
        YearLordRule::MunthaLord => {
            assert!(seeing.is_empty(), "{id}");
            assert_eq!(y.lord, holders[0], "{id}");
        }
        _ => {
            let chosen = seeing
                .iter()
                .find(|c| c.graha == y.lord)
                .unwrap_or_else(|| panic!("{id}: the lord must aspect the lagna"));
            assert!(
                seeing
                    .iter()
                    .all(|c| c.bala.bala <= chosen.bala.bala + 1e-9),
                "{id}: a stronger aspecting candidate exists"
            );
        }
    }
}

fn check_sahams(id: &str, chart: &Chart, t: &TajikaReport) {
    let lagna = chart.lagna.lon;
    assert_eq!(t.sahams.len(), 12, "{id}");
    let mut found: Vec<(SahamId, f64)> = Vec::new();
    for s in &t.sahams {
        let value = |p: SahamPoint| match p {
            SahamPoint::Graha(g) => chart.grahas[g as usize].lon,
            SahamPoint::Lagna => lagna,
            SahamPoint::Saham(other) => {
                found
                    .iter()
                    .find(|(x, _)| *x == other)
                    .unwrap_or_else(|| panic!("{id}: {other:?} not yet computed"))
                    .1
            }
        };
        let (lon, shifted) = saham_by_arcs(value(s.minuend), value(s.subtrahend), lagna);
        let off = wrap(lon - s.lon);
        assert!(off.min(360.0 - off) < 1e-6, "{id}: {:?} lon", s.id);
        assert_eq!(shifted, s.shifted, "{id}: {:?} thirty degree rule", s.id);
        assert_eq!(s.sign, Sign::of(s.lon), "{id}: {:?}", s.id);
        assert_eq!(s.lord, sign_lord(s.sign), "{id}: {:?}", s.id);
        assert_eq!(
            s.house,
            s.sign.house_from(chart.lagna.sign),
            "{id}: {:?}",
            s.id
        );
        // Gece biçimi yalnızca gece haritasında kullanılır.
        assert!(!(s.swapped && t.day), "{id}: {:?}", s.id);
        found.push((s.id, s.lon));
    }
    // Punya'nın gündüz biçimi Ay − Güneş + lagna, gece biçimi Güneş − Ay + lagna'dır.
    let (sun, moon) = (chart.grahas[0].lon, chart.grahas[1].lon);
    let (a, b) = if t.day { (moon, sun) } else { (sun, moon) };
    let off = wrap(saham_by_arcs(a, b, lagna).0 - found[0].1);
    assert_eq!(found[0].0, SahamId::Punya);
    assert!(off.min(360.0 - off) < 1e-6, "{id}: punya");
}

#[test]
fn the_tajika_section_agrees_with_the_annual_chart_on_the_real_engine() {
    let engine = Engine::spawn(root().join("../../data/ephe")).expect("spawn engine");
    let now = Timestamp::from_second(1_795_600_800).expect("timestamp");
    let (mut days, mut nights, mut near_horizon, mut fallbacks, mut reports) = (0, 0, 0, 0, 0);
    for (name, input) in golden_inputs() {
        let place = MuhurtaPlace {
            lat: input.lat,
            lon: input.lon,
            tz: TzChoice::Fixed(0),
        };
        for age in (0..=MAX_VARSHA_AGE).step_by(3) {
            let id = format!("{name} age {age}");
            let view =
                compute_varsha_blocking(&engine, input.clone(), Some(age), place.clone(), now)
                    .unwrap_or_else(|e| panic!("{id}: {e:?}"));
            let r = view.report;
            let chart = r.chart.as_ref().expect("annual chart");
            let facts = r.facts.expect("facts");
            let t = r.tajika.as_ref().expect("tajika");
            assert_eq!(t.method, TAJIKA_METHOD);
            reports += 1;
            // Gündüz-gece: yıllık haritanın panchangı dönüşten önceki son gün doğumunu ve onu
            // izleyen gün batımını taşır; dönüş gün batımından önceyse gündüzdür.
            if let (Some(rise), Some(set)) =
                (chart.panchang.sunrise_jd_ut, chart.panchang.sunset_jd_ut)
            {
                let near = (r.start_jd_ut - rise).abs() < HORIZON_MARGIN_DAYS
                    || (r.start_jd_ut - set).abs() < HORIZON_MARGIN_DAYS;
                if near {
                    near_horizon += 1;
                } else {
                    assert_eq!(
                        t.day,
                        r.start_jd_ut < set,
                        "{id}: day by sunrise and sunset"
                    );
                }
            }
            if t.day {
                days += 1;
            } else {
                nights += 1;
            }
            check_year_lord(
                &id,
                chart,
                t,
                [facts.muntha.lord, facts.natal_lagna_lord, facts.lagna_lord],
            );
            if t.year_lord.rule == YearLordRule::MunthaLord {
                fallbacks += 1;
            }
            check_sahams(&id, chart, t);
        }
    }
    eprintln!(
        "tajika: {reports} reports, {days} day, {nights} night, {near_horizon} near the horizon, {fallbacks} muntha-lord fallbacks"
    );
    // Örneklem iki durumu da görmüş olmalı.
    assert!(days > 10 && nights > 10, "{days} day, {nights} night");

    // Doğum saati bilinmiyorsa bölüm yoktur (K2).
    let (_, mut unknown) = golden_inputs().remove(0);
    unknown.time_known = false;
    let place = MuhurtaPlace {
        lat: unknown.lat,
        lon: unknown.lon,
        tz: TzChoice::Fixed(0),
    };
    let view = compute_varsha_blocking(&engine, unknown, Some(26), place, now).expect("varsha");
    assert!(view.report.tajika.is_none() && view.report.chart.is_none());
}
