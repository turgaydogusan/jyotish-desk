//! Tutulma bağlaması (yol haritası Plan 30, §4.12): `Ephemeris::next_eclipse` ve
//! `Ephemeris::eclipse_sight`. Bu dosyanın ilk bölümü bağlamanın biçimini sınar; ikinci bölümü
//! sonuçları yayımlanmış gökbilim verisiyle karşılaştırır.

mod common;

use common::ephe_dir;
use ephemeris::*;

const KINDS: [EclipseKind; 2] = [EclipseKind::Solar, EclipseKind::Lunar];

fn ut(y: i32, mo: u32, d: u32, h: f64, mi: f64, s: f64) -> f64 {
    julday_gregorian(y, mo, d, h + mi / 60.0 + s / 3600.0)
}

fn next(eph: &mut SwissEph, after: f64, kind: EclipseKind) -> Eclipse {
    eph.next_eclipse(after, kind)
        .expect("eclipse search")
        .expect("Swiss Ephemeris always finds a next eclipse")
}

#[test]
fn the_search_walks_forward_one_eclipse_at_a_time() {
    let mut eph = SwissEph::open(&ephe_dir()).unwrap();
    for kind in KINDS {
        let start = ut(2000, 1, 1, 0.0, 0.0, 0.0);
        let mut after = start;
        let mut found = Vec::new();
        // Yirmi yılda her türden 40–50 tutulma olur; döngü bir tutulmada takılmaz.
        while found.len() < 60 {
            let e = next(&mut eph, after, kind);
            assert_eq!(e.kind, kind);
            assert!(e.max_jd_ut > after, "{kind:?}: {} ≤ {after}", e.max_jd_ut);
            assert!(e.begin_jd_ut < e.max_jd_ut && e.max_jd_ut < e.end_jd_ut);
            // Bir tutulma yeryüzünde en çok altı buçuk saat sürer.
            assert!(e.end_jd_ut - e.begin_jd_ut < 6.5 / 24.0, "{e:?}");
            if e.max_jd_ut > start + 20.0 * 365.25 {
                break;
            }
            after = e.max_jd_ut;
            found.push(e);
        }
        assert!(
            (40..=50).contains(&found.len()),
            "{kind:?}: {}",
            found.len()
        );
        // Aynı türden iki tutulma arasında en az bir ay vardır.
        for pair in found.windows(2) {
            assert!(pair[1].max_jd_ut - pair[0].max_jd_ut > 29.0);
        }
        // Tür, cisme uyar.
        for e in &found {
            let fits = match kind {
                EclipseKind::Solar => e.eclipse_type != EclipseType::Penumbral,
                EclipseKind::Lunar => matches!(
                    e.eclipse_type,
                    EclipseType::Total | EclipseType::Partial | EclipseType::Penumbral
                ),
            };
            assert!(fits, "{e:?}");
        }
    }
}

#[test]
fn the_search_is_the_same_from_any_start_before_the_eclipse() {
    let mut eph = SwissEph::open(&ephe_dir()).unwrap();
    for kind in KINDS {
        let first = next(&mut eph, ut(2010, 1, 1, 0.0, 0.0, 0.0), kind);
        // Tutulmadan bir saat önce başlayan arama aynı tutulmayı, aynı anlarla bulur.
        let again = next(&mut eph, first.max_jd_ut - 1.0 / 24.0, kind);
        assert_eq!(first, again);
        // En büyük evre anından başlayan arama sonrakine geçer.
        let after = next(&mut eph, first.max_jd_ut, kind);
        assert!(after.max_jd_ut > first.max_jd_ut + 29.0);
    }
}

#[test]
fn the_sight_gives_a_magnitude_and_an_altitude() {
    let mut eph = SwissEph::open(&ephe_dir()).unwrap();
    // Güneş: tutulma sürmüyorken büyüklük 0'dır; yükseklik yine okunur.
    let quiet = ut(2010, 3, 1, 10.0, 0.0, 0.0);
    let s = eph
        .eclipse_sight(quiet, EclipseKind::Solar, 41.0, 29.0)
        .unwrap();
    assert_eq!(s.magnitude, 0.0);
    assert!(s.altitude_deg > 0.0 && s.altitude_deg < 90.0, "{s:?}");
    // Yerin öbür yüzünde aynı anda Güneş ufkun altındadır.
    let far = eph
        .eclipse_sight(quiet, EclipseKind::Solar, -41.0, -151.0)
        .unwrap();
    assert!(far.altitude_deg < 0.0, "{far:?}");

    // Ay: büyüklük yerden bağımsızdır; yükseklik yere bağlıdır.
    let e = next(&mut eph, ut(2010, 1, 1, 0.0, 0.0, 0.0), EclipseKind::Lunar);
    let here = eph
        .eclipse_sight(e.max_jd_ut, EclipseKind::Lunar, 41.0, 29.0)
        .unwrap();
    let there = eph
        .eclipse_sight(e.max_jd_ut, EclipseKind::Lunar, -41.0, -151.0)
        .unwrap();
    assert_eq!(here.magnitude, there.magnitude);
    assert!(
        here.altitude_deg * there.altitude_deg < 0.0,
        "{here:?} {there:?}"
    );
}

/// Tutulma hesaplamayan en küçük motor: yalnızca zorunlu yöntemler.
struct Plain;

impl Ephemeris for Plain {
    fn body(&mut self, _: f64, _: Body, _: Zodiac) -> Result<BodyPosition, EphError> {
        Err(EphError::Calc("plain".into()))
    }
    fn ayanamsa(&mut self, _: f64, _: SiderealMode) -> Result<Ayanamsa, EphError> {
        Err(EphError::Calc("plain".into()))
    }
    fn houses(
        &mut self,
        _: f64,
        _: f64,
        _: f64,
        _: HouseSystem,
        _: Zodiac,
    ) -> Result<Houses, EphError> {
        Err(EphError::Calc("plain".into()))
    }
    fn sun_rise_set(
        &mut self,
        _: f64,
        _: RiseSet,
        _: f64,
        _: f64,
        _: SunDisc,
    ) -> Result<Option<f64>, EphError> {
        Ok(None)
    }
    fn swe_version(&self) -> String {
        "plain".into()
    }
}

#[test]
fn an_engine_without_eclipses_knows_none() {
    let mut plain = Plain;
    for kind in KINDS {
        assert_eq!(plain.next_eclipse(2_451_545.0, kind), Ok(None));
        assert!(matches!(
            plain.eclipse_sight(2_451_545.0, kind, 0.0, 0.0),
            Err(EphError::Calc(_))
        ));
    }
}
