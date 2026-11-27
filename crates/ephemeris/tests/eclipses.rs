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

// ---------------------------------------------------------------------------------------------
// Yayımlanmış gökbilim verisiyle doğrulama (Plan 30 Task 2). Anlar ve türler yayımlanmış tutulma
// kataloglarındaki "en büyük tutulma" değerleridir (UT, saniyeye yuvarlı); bu plan yazılırken
// Meeus'un "Astronomical Algorithms" bölüm 54 yöntemiyle bağımsız olarak yeniden türetildi
// (yöntemin hassasiyeti ~1 dakika; en büyük fark 43 sn, türlerin hepsi aynı). Başka bir astroloji
// yazılımının çıktısı değildir (K9).

/// Yayımlanmış an saniyeye yuvarlıdır ve kataloglar ΔT için birkaç saniye ayrışan değerler
/// kullanır; ay tutulmasında gölgenin büyütülme kuralı da birkaç saniye oynatır.
const PUBLISHED_TOLERANCE_SECONDS: f64 = 30.0;

struct Published {
    /// Aramanın başladığı gün (tutulmadan birkaç gün önce).
    from: (i32, u32, u32),
    /// En büyük evre: (yıl, ay, gün, saat, dakika, saniye), UT.
    max: (i32, u32, u32, f64, f64, f64),
    eclipse_type: EclipseType,
}

const fn published(
    from: (i32, u32, u32),
    max: (i32, u32, u32, f64, f64, f64),
    eclipse_type: EclipseType,
) -> Published {
    Published {
        from,
        max,
        eclipse_type,
    }
}

const SOLAR: [Published; 7] = [
    published(
        (1999, 8, 1),
        (1999, 8, 11, 11.0, 3.0, 4.0),
        EclipseType::Total,
    ),
    published(
        (2005, 4, 1),
        (2005, 4, 8, 20.0, 35.0, 47.0),
        EclipseType::Hybrid,
    ),
    published(
        (2006, 3, 20),
        (2006, 3, 29, 10.0, 11.0, 18.0),
        EclipseType::Total,
    ),
    published(
        (2012, 5, 10),
        (2012, 5, 20, 23.0, 52.0, 47.0),
        EclipseType::Annular,
    ),
    published(
        (2017, 8, 10),
        (2017, 8, 21, 18.0, 25.0, 32.0),
        EclipseType::Total,
    ),
    published(
        (2023, 10, 1),
        (2023, 10, 14, 17.0, 59.0, 32.0),
        EclipseType::Annular,
    ),
    published(
        (2024, 4, 1),
        (2024, 4, 8, 18.0, 17.0, 16.0),
        EclipseType::Total,
    ),
];

const LUNAR: [Published; 6] = [
    published(
        (2000, 1, 10),
        (2000, 1, 21, 4.0, 43.0, 31.0),
        EclipseType::Total,
    ),
    published(
        (2017, 8, 1),
        (2017, 8, 7, 18.0, 20.0, 28.0),
        EclipseType::Partial,
    ),
    published(
        (2018, 7, 20),
        (2018, 7, 27, 20.0, 21.0, 44.0),
        EclipseType::Total,
    ),
    published(
        (2019, 1, 10),
        (2019, 1, 21, 5.0, 12.0, 16.0),
        EclipseType::Total,
    ),
    published(
        (2020, 6, 1),
        (2020, 6, 5, 19.0, 25.0, 2.0),
        EclipseType::Penumbral,
    ),
    published(
        (2022, 11, 1),
        (2022, 11, 8, 10.0, 59.0, 11.0),
        EclipseType::Total,
    ),
];

fn assert_published(eph: &mut SwissEph, kind: EclipseKind, list: &[Published]) {
    for p in list {
        let (y, mo, d) = p.from;
        let e = next(eph, ut(y, mo, d, 0.0, 0.0, 0.0), kind);
        let (y, mo, d, h, mi, s) = p.max;
        let want = ut(y, mo, d, h, mi, s);
        let diff = (e.max_jd_ut - want).abs() * 86_400.0;
        assert!(
            diff <= PUBLISHED_TOLERANCE_SECONDS,
            "{kind:?} {y}-{mo}-{d}: got {:.6}, want {want:.6}, diff {diff:.1} s",
            e.max_jd_ut
        );
        assert_eq!(e.eclipse_type, p.eclipse_type, "{kind:?} {y}-{mo}-{d}");
    }
}

#[test]
fn solar_eclipse_maxima_match_the_published_instants() {
    let mut eph = SwissEph::open(&ephe_dir()).unwrap();
    assert_published(&mut eph, EclipseKind::Solar, &SOLAR);
}

#[test]
fn lunar_eclipse_maxima_match_the_published_instants() {
    let mut eph = SwissEph::open(&ephe_dir()).unwrap();
    assert_published(&mut eph, EclipseKind::Lunar, &LUNAR);
}

/// Bir takvim yılının (UT) tutulmaları: (ay, gün, tür).
fn year(eph: &mut SwissEph, year: i32, kind: EclipseKind) -> Vec<(u32, u32, EclipseType)> {
    let (start, end) = (
        ut(year, 1, 1, 0.0, 0.0, 0.0),
        ut(year + 1, 1, 1, 0.0, 0.0, 0.0),
    );
    let mut out = Vec::new();
    let mut after = start;
    loop {
        let e = next(eph, after, kind);
        if e.max_jd_ut >= end {
            return out;
        }
        // Yılın başından gün sayısı → ay ve gün (yılın günleri testte elle sayılır).
        let day_of_year = (e.max_jd_ut - start).floor() as u32;
        let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
        let lengths = [
            31,
            if leap { 29 } else { 28 },
            31,
            30,
            31,
            30,
            31,
            31,
            30,
            31,
            30,
            31,
        ];
        let (mut month, mut day) = (1, day_of_year);
        for len in lengths {
            if day < len {
                break;
            }
            day -= len;
            month += 1;
        }
        out.push((month, day + 1, e.eclipse_type));
        after = e.max_jd_ut;
    }
}

#[test]
fn the_eclipses_of_a_year_are_those_of_the_almanac() {
    use EclipseType::{Annular, Partial, Penumbral, Total};
    let mut eph = SwissEph::open(&ephe_dir()).unwrap();
    // 2000: dört parçalı güneş tutulması, iki tam ay tutulması.
    assert_eq!(
        year(&mut eph, 2000, EclipseKind::Solar),
        [
            (2, 5, Partial),
            (7, 1, Partial),
            (7, 31, Partial),
            (12, 25, Partial)
        ]
    );
    assert_eq!(
        year(&mut eph, 2000, EclipseKind::Lunar),
        [(1, 21, Total), (7, 16, Total)]
    );
    // 2024: bir tam ve bir halka biçimli güneş tutulması; bir yarı gölge ve bir parçalı ay tutulması.
    assert_eq!(
        year(&mut eph, 2024, EclipseKind::Solar),
        [(4, 8, Total), (10, 2, Annular)]
    );
    assert_eq!(
        year(&mut eph, 2024, EclipseKind::Lunar),
        [(3, 25, Penumbral), (9, 18, Partial)]
    );
}

const DALLAS: (f64, f64) = (32.7767, -96.7970);
const ISTANBUL: (f64, f64) = (41.0082, 28.9784);
const SIDE: (f64, f64) = (36.7673, 31.3890);
const LOS_ANGELES: (f64, f64) = (34.0522, -118.2437);
const DELHI: (f64, f64) = (28.6139, 77.2090);

/// Tutulma boyunca dakikada bir bakış: en büyük büyüklük ve anı.
fn deepest(eph: &mut SwissEph, e: &Eclipse, (lat, lon): (f64, f64)) -> (f64, f64) {
    let mut best = (0.0, e.begin_jd_ut);
    let mut t = e.begin_jd_ut;
    while t <= e.end_jd_ut {
        let s = eph.eclipse_sight(t, e.kind, lat, lon).unwrap();
        if s.magnitude > best.0 {
            best = (s.magnitude, t);
        }
        t += 1.0 / 1440.0;
    }
    best
}

#[test]
fn a_solar_eclipse_is_seen_where_the_published_path_runs() {
    let mut eph = SwissEph::open(&ephe_dir()).unwrap();
    // 8 Nisan 2024: tam tutulma Dallas'tan görüldü; tamlığın ortası 18:42:40 UT dolayındadır
    // (yayımlanmış şehir çizelgeleri: tamlık 13:40:43–13:44:35 CDT). Türkiye'den görülmedi.
    let e = next(&mut eph, ut(2024, 4, 1, 0.0, 0.0, 0.0), EclipseKind::Solar);
    let (magnitude, at) = deepest(&mut eph, &e, DALLAS);
    assert!(magnitude >= 1.0, "dallas {magnitude}");
    let diff = (at - ut(2024, 4, 8, 18.0, 42.0, 40.0)).abs() * 86_400.0;
    assert!(diff <= 120.0, "dallas mid-totality off by {diff:.0} s");
    assert_eq!(deepest(&mut eph, &e, ISTANBUL).0, 0.0);

    // 29 Mart 2006: tam tutulma Side'den (Antalya) görüldü, 10:57 UT dolayında; İstanbul'da
    // parçalıydı.
    let e = next(&mut eph, ut(2006, 3, 20, 0.0, 0.0, 0.0), EclipseKind::Solar);
    let (magnitude, at) = deepest(&mut eph, &e, SIDE);
    assert!(magnitude >= 1.0, "side {magnitude}");
    let diff = (at - ut(2006, 3, 29, 10.0, 57.0, 0.0)).abs() * 86_400.0;
    assert!(diff <= 120.0, "side mid-totality off by {diff:.0} s");
    let partial = deepest(&mut eph, &e, ISTANBUL).0;
    assert!(partial > 0.5 && partial < 1.0, "istanbul {partial}");
}

#[test]
fn a_lunar_eclipse_is_seen_where_the_moon_is_up() {
    let mut eph = SwissEph::open(&ephe_dir()).unwrap();
    // 27 Temmuz 2018: tam ay tutulması Avrupa, Afrika ve Asya'dan görüldü; Kuzey Amerika'dan
    // görülmedi (Ay tutulma boyunca ufkun altındaydı).
    let e = next(&mut eph, ut(2018, 7, 20, 0.0, 0.0, 0.0), EclipseKind::Lunar);
    let mut alt = |jd: f64, (lat, lon): (f64, f64)| {
        eph.eclipse_sight(jd, EclipseKind::Lunar, lat, lon)
            .unwrap()
            .altitude_deg
    };
    assert!(alt(e.max_jd_ut, ISTANBUL) > 0.0);
    assert!(alt(e.max_jd_ut, DELHI) > 0.0);
    for jd in [e.begin_jd_ut, e.max_jd_ut, e.end_jd_ut] {
        assert!(alt(jd, LOS_ANGELES) < 0.0);
    }
    // Tam tutulmanın tam gölge büyüklüğü 1'den büyüktür; yarı gölge evresinin ucunda 0'dır.
    let at_max = eph
        .eclipse_sight(e.max_jd_ut, EclipseKind::Lunar, 0.0, 0.0)
        .unwrap();
    assert!(at_max.magnitude > 1.0, "{at_max:?}");
    let at_begin = eph
        .eclipse_sight(e.begin_jd_ut, EclipseKind::Lunar, 0.0, 0.0)
        .unwrap();
    assert_eq!(at_begin.magnitude, 0.0);
}
