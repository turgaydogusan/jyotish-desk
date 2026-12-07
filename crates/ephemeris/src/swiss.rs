use std::ffi::{CStr, CString};
use std::ops::RangeInclusive;
use std::os::raw::c_char;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, TryLockError};

use crate::{
    ffi, Ayanamsa, Body, BodyPosition, Eclipse, EclipseKind, EclipseSight, EclipseType, EphError,
    Ephemeris, HouseSystem, Houses, Precision, RiseSet, SiderealMode, SunDisc, Zodiac,
};

/// SE global durumunu koruyan süreç çapında kilit.
static SWE_LOCK: Mutex<()> = Mutex::new(());

const J2000: f64 = 2_451_545.0;

/// Moshier'in ET aralığı (`sweph.h`: 625000.5 … 2818000.5), UT dönüşümü için birer
/// günlük payla. Çekirdeğin 625002.0 sınırındaki 0,0002 günlük arama payı bu aralıktadır.
const ECLIPSE_JD_UT_RANGE: RangeInclusive<f64> = 625_001.5..=2_817_999.5;

fn validate_eclipse_jd(jd_ut: f64) -> Result<(), EphError> {
    if ECLIPSE_JD_UT_RANGE.contains(&jd_ut) {
        Ok(())
    } else {
        Err(EphError::Calc("invalid eclipse Julian day".into()))
    }
}

/// SE'nin yol tamponu sınırı: `AS_MAXCH - 1 - 13` (vendor/swisseph/sweph.c,
/// `swe_set_ephe_path`); daha uzun yollar sessizce derleme-zamanı varsayılanına düşer.
const MAX_PATH_BYTES: usize = ffi::AS_MAXCH - 1 - 13;

/// Kırılmalı tanım için standart atmosfer (swetest.c `datm` varsayılanı). Hint tanımında
/// (`SE_BIT_NO_REFRACTION`) SE bu değerleri kullanmaz.
const STD_PRESSURE_HPA: f64 = 1013.25;
const STD_TEMPERATURE_C: f64 = 15.0;

/// |enlem| bu değerin üstündeyse `swe_rise_trans` tam (yavaş) aramaya zorlanır. SE'nin hızlı
/// yöntemi (`rise_set_fast`, Güneş için 65°'ye dek varsayılan) iki Newton adımıdır ve sonucu
/// arama başlangıcına bağlıdır. Hint tanımında, arama bir önceki doğuşun hemen ardından
/// başlarsa hata 50°'ye dek ≤ 10 sn, 50–55°'de ≤ 30 sn, 60°'de 5 dk, 64°'de 14 dk olur
/// (ölçüldü, 1900–2100); `swetest -rise` de aynı yöntemi kullanır. Tam arama her enlemde
/// bağımsız bir ufuk geçişi hesabıyla < 0.1 sn uyuşur; maliyeti çağrı başına ~0.3 ms.
const SLOW_RISE_ABOVE_LAT_DEG: f64 = 50.0;

/// Swiss Ephemeris'in tek sahibi. Var olduğu sürece başka örnek açılamaz
/// (açmaya çalışan iş parçacığı bekler).
///
/// Süreç çapında kilidin `MutexGuard`'ını tuttuğu için `!Send`'dir: örneği
/// açan iş parçacığında kalmalıdır (üst katmanlar onu özel bir iş
/// parçacığı/aktör içinde sahiplenmelidir). Aynı iş parçacığında bir örnek
/// yaşarken yeniden `open` çağırmak kilitlenir (deadlock); önce örneği düşürün.
pub struct SwissEph {
    path: PathBuf,
    _guard: MutexGuard<'static, ()>,
}

fn read_cstr(buf: &[c_char]) -> String {
    // SAFETY: SE tamponu her zaman NUL ile sonlandırır; tampon AS_MAXCH uzunluğunda.
    unsafe { CStr::from_ptr(buf.as_ptr()) }
        .to_string_lossy()
        .into_owned()
}

/// [0, 360) aralığına indirger; `rem_euclid` küçük negatiflerde 360.0 verebilir.
fn norm360(x: f64) -> f64 {
    let r = x.rem_euclid(360.0);
    if r >= 360.0 {
        0.0
    } else {
        r
    }
}

impl SwissEph {
    /// Veri dizinini ayarlar ve self-check yapar. Güneş ya da Ay dosyası
    /// eksikse `DataFilesMissing` döner; sessiz Moshier yedeği yoktur.
    ///
    /// `SE_EPHE_PATH` ortam değişkeni tanımlıysa (SE onu argümana tercih eder)
    /// `EnvOverride` (boş değer de reddedilir; bilinçli olarak katıdır); yol UTF-8 değilse, NUL içeriyorsa ya da SE tamponuna
    /// sığmıyorsa (> 242 bayt) ya da SE yol ayırıcısı içeriyorsa (`;`, Unix'te ayrıca `:`)
    /// `InvalidPath` döner.
    ///
    /// Dikkat: aynı iş parçacığında başka bir `SwissEph` yaşarken çağırmak
    /// kilitlenir; önce onu düşürün. Dönen örnek `!Send`'dir.
    /// Beklemek istemeyen çağıranlar `try_open` kullanır.
    pub fn open(path: &Path) -> Result<Self, EphError> {
        let guard = SWE_LOCK
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        Self::open_locked(guard, path)
    }

    /// `open` gibi, ama süreçte başka bir örnek açıksa beklemez:
    /// `EphError::AlreadyOpen` döner.
    pub fn try_open(path: &Path) -> Result<Self, EphError> {
        let guard = match SWE_LOCK.try_lock() {
            Ok(g) => g,
            Err(TryLockError::Poisoned(p)) => p.into_inner(),
            Err(TryLockError::WouldBlock) => return Err(EphError::AlreadyOpen),
        };
        Self::open_locked(guard, path)
    }

    /// Kilit zaten alınmış; `open` ve `try_open` için ortak gövde.
    fn open_locked(guard: MutexGuard<'static, ()>, path: &Path) -> Result<Self, EphError> {
        if std::env::var_os("SE_EPHE_PATH").is_some() {
            return Err(EphError::EnvOverride);
        }
        let s = path.to_str().ok_or(EphError::InvalidPath)?;
        if s.len() > MAX_PATH_BYTES {
            return Err(EphError::InvalidPath);
        }
        // SE yolu PATH_SEPARATOR ile böler (sweodef.h): ';' her yerde, ':' Unix'te.
        if s.contains(';') || (cfg!(not(windows)) && s.contains(':')) {
            return Err(EphError::InvalidPath);
        }
        let c_path = CString::new(s).map_err(|_| EphError::InvalidPath)?;
        // SAFETY: kilit tutuluyor; SE yolu kendi tamponuna kopyalar.
        unsafe { ffi::swe_set_ephe_path(c_path.as_ptr()) };

        let mut eph = SwissEph {
            path: path.to_path_buf(),
            _guard: guard,
        };
        eph.self_check()?;
        Ok(eph)
    }

    fn self_check(&mut self) -> Result<(), EphError> {
        for body in [Body::Sun, Body::Moon] {
            let pos = self.body(J2000, body, Zodiac::Tropical)?;
            if pos.precision != Precision::SwissEph {
                return Err(EphError::DataFilesMissing {
                    path: self.path.display().to_string(),
                    detail: format!("{body:?} at J2000 fell back to Moshier"),
                });
            }
        }
        Ok(())
    }

    pub fn version() -> String {
        let mut buf: [c_char; ffi::AS_MAXCH] = [0; ffi::AS_MAXCH];
        // SAFETY: swe_version sabit bir sürüm dizgisini tampona yazar.
        unsafe { ffi::swe_version(buf.as_mut_ptr()) };
        read_cstr(&buf)
    }

    fn set_sid_mode(mode: SiderealMode) {
        let (m, t0, ayan_t0) = mode.se_params();
        // SAFETY: yalnızca kilit sahibi çağırır (tüm çağıranlar &mut self).
        unsafe { ffi::swe_set_sid_mode(m, t0, ayan_t0) };
    }
}

impl Ephemeris for SwissEph {
    fn body(&mut self, jd_ut: f64, body: Body, zodiac: Zodiac) -> Result<BodyPosition, EphError> {
        let mut iflag = ffi::SEFLG_SWIEPH | ffi::SEFLG_SPEED;
        if let Zodiac::Sidereal(mode) = zodiac {
            Self::set_sid_mode(mode);
            iflag |= ffi::SEFLG_SIDEREAL;
        }
        let mut xx = [0.0_f64; 6];
        let mut serr: [c_char; ffi::AS_MAXCH] = [0; ffi::AS_MAXCH];
        // SAFETY: xx 6 double, serr AS_MAXCH; kilit tutuluyor.
        let ret = unsafe {
            ffi::swe_calc_ut(
                jd_ut,
                body.se_id(),
                iflag,
                xx.as_mut_ptr(),
                serr.as_mut_ptr(),
            )
        };
        if ret < 0 {
            return Err(EphError::Calc(read_cstr(&serr)));
        }
        let precision = if ret & ffi::SEFLG_MOSEPH != 0 {
            Precision::Moshier
        } else {
            Precision::SwissEph
        };
        Ok(BodyPosition {
            lon: norm360(xx[0]),
            lat: xx[1],
            distance_au: xx[2],
            lon_speed: xx[3],
            lat_speed: xx[4],
            dist_speed: xx[5],
            precision,
        })
    }

    fn ayanamsa(&mut self, jd_ut: f64, mode: SiderealMode) -> Result<Ayanamsa, EphError> {
        Self::set_sid_mode(mode);
        let mut daya = 0.0_f64;
        let mut serr: [c_char; ffi::AS_MAXCH] = [0; ffi::AS_MAXCH];
        // SAFETY: daya tek double, serr AS_MAXCH; kilit tutuluyor.
        let ret = unsafe {
            ffi::swe_get_ayanamsa_ex_ut(jd_ut, ffi::SEFLG_SWIEPH, &mut daya, serr.as_mut_ptr())
        };
        if ret < 0 {
            return Err(EphError::Calc(read_cstr(&serr)));
        }
        let precision = if ret & ffi::SEFLG_MOSEPH != 0 {
            Precision::Moshier
        } else {
            Precision::SwissEph
        };
        Ok(Ayanamsa {
            deg: daya,
            precision,
        })
    }

    fn houses(
        &mut self,
        jd_ut: f64,
        geo_lat: f64,
        geo_lon: f64,
        system: HouseSystem,
        zodiac: Zodiac,
    ) -> Result<Houses, EphError> {
        // SWIEPH: ΔT ve sidereal ayanamsa `body` ile aynı ephemeris'ten gelir.
        let mut iflag = ffi::SEFLG_SWIEPH;
        if let Zodiac::Sidereal(mode) = zodiac {
            Self::set_sid_mode(mode);
            iflag |= ffi::SEFLG_SIDEREAL;
        }
        let mut cusps = [0.0_f64; 13];
        let mut ascmc = [0.0_f64; 10];
        let mut serr: [c_char; ffi::AS_MAXCH] = [0; ffi::AS_MAXCH];
        // SAFETY: cusps 13, ascmc 10 double (swehouse.c, swe_houses_ex2 açıklaması);
        // hız dizileri NULL kabul edilir; serr AS_MAXCH; kilit tutuluyor.
        let ret = unsafe {
            ffi::swe_houses_ex2(
                jd_ut,
                iflag,
                geo_lat,
                geo_lon,
                system.se_code(),
                cusps.as_mut_ptr(),
                ascmc.as_mut_ptr(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                serr.as_mut_ptr(),
            )
        };
        let mut porphyry_fallback = false;
        if ret < 0 {
            let msg = read_cstr(&serr);
            // swehouse.c: "within polar circle, switched to Porphyry" ve benzerleri.
            if system == HouseSystem::Placidus && msg.contains("Porphyry") {
                porphyry_fallback = true;
            } else {
                return Err(EphError::Calc(msg));
            }
        }
        let mut out = [0.0_f64; 12];
        for (o, c) in out.iter_mut().zip(&cusps[1..]) {
            *o = norm360(*c);
        }
        Ok(Houses {
            cusps: out,
            asc: norm360(ascmc[ffi::SE_ASC]),
            mc: norm360(ascmc[ffi::SE_MC]),
            porphyry_fallback,
        })
    }

    fn sun_rise_set(
        &mut self,
        after_jd_ut: f64,
        event: RiseSet,
        geo_lat: f64,
        geo_lon: f64,
        disc: SunDisc,
    ) -> Result<Option<f64>, EphError> {
        let mut rsmi = event.se_code() | disc.rsmi_bits();
        if geo_lat.abs() > SLOW_RISE_ABOVE_LAT_DEG {
            rsmi |= ffi::SE_BIT_FORCE_SLOW_METHOD;
        }
        let mut geopos = [geo_lon, geo_lat, 0.0_f64];
        let mut tret = 0.0_f64;
        let mut serr: [c_char; ffi::AS_MAXCH] = [0; ffi::AS_MAXCH];
        // SAFETY: geopos 3 double; tret tek double (swecl.c yalnızca *tret yazar, swetest.c
        // de tek double geçirir); starname NULL (gezegen); serr AS_MAXCH; kilit tutuluyor.
        let ret = unsafe {
            ffi::swe_rise_trans(
                after_jd_ut,
                Body::Sun.se_id(),
                std::ptr::null_mut(),
                ffi::SEFLG_SWIEPH,
                rsmi,
                geopos.as_mut_ptr(),
                STD_PRESSURE_HPA,
                STD_TEMPERATURE_C,
                &mut tret,
                serr.as_mut_ptr(),
            )
        };
        if ret == ffi::RISE_TRANS_NOT_FOUND {
            return Ok(None);
        }
        if ret < 0 {
            return Err(EphError::Calc(read_cstr(&serr)));
        }
        // ret ≥ 0 iken serr Moshier uyarısı içerebilir; hassasiyet Güneş/Ay konumundan alınır.
        Ok(Some(tret))
    }

    fn next_eclipse(
        &mut self,
        after_jd_ut: f64,
        kind: EclipseKind,
    ) -> Result<Option<Eclipse>, EphError> {
        validate_eclipse_jd(after_jd_ut)?;
        let mut tret = [0.0_f64; ffi::ECL_TRET_LEN];
        let mut serr: [c_char; ffi::AS_MAXCH] = [0; ffi::AS_MAXCH];
        // SAFETY: tret 10 double (swecl.c: "declare as tret[10] at least"); serr AS_MAXCH;
        // kilit tutuluyor. Sonlu ve sınırlı JD, C'nin lunasyon hesabındaki int dönüşümüne sığar.
        let ret = unsafe {
            ffi::jyotish_next_eclipse(
                after_jd_ut,
                ffi::SEFLG_SWIEPH,
                i32::from(kind == EclipseKind::Solar),
                tret.as_mut_ptr(),
                serr.as_mut_ptr(),
            )
        };
        if ret == ffi::ECL_SEARCH_EXHAUSTED {
            return Ok(None);
        }
        if ret < 0 {
            return Err(EphError::Calc(read_cstr(&serr)));
        }
        let eclipse_type = EclipseType::from_se(kind, ret)
            .ok_or_else(|| EphError::Calc(format!("eclipse search returned no type ({ret})")))?;
        // Güneş: tret[2] ve tret[3] tutulmanın yeryüzündeki başı ve sonu. Ay: tret[6] ve
        // tret[7] yarı gölge evresinin başı ve sonu (swecl.c, fonksiyon başlıkları).
        let (begin, end) = match kind {
            EclipseKind::Solar => (tret[2], tret[3]),
            EclipseKind::Lunar => (tret[6], tret[7]),
        };
        // Çok küçük parçalı tutulmada `dont_times` temas anlarını sıfır bırakabilir.
        Ok(Some(Eclipse {
            kind,
            eclipse_type,
            max_jd_ut: tret[0],
            begin_jd_ut: (begin != 0.0).then_some(begin),
            end_jd_ut: (end != 0.0).then_some(end),
        }))
    }

    fn eclipse_sight(
        &mut self,
        jd_ut: f64,
        kind: EclipseKind,
        geo_lat: f64,
        geo_lon: f64,
    ) -> Result<EclipseSight, EphError> {
        validate_eclipse_jd(jd_ut)?;
        if !((-90.0..=90.0).contains(&geo_lat) && (-180.0..=180.0).contains(&geo_lon)) {
            return Err(EphError::Calc("invalid eclipse coordinates".into()));
        }
        let mut geopos = [geo_lon, geo_lat, 0.0_f64];
        let mut attr = [0.0_f64; ffi::ECL_ATTR_LEN];
        let mut serr: [c_char; ffi::AS_MAXCH] = [0; ffi::AS_MAXCH];
        // SAFETY: geopos 3 double (boylam, enlem, yükseklik; SE yalnızca okur); attr 20 double
        // (swecl.c: "declare as attr[20] at least"; iki fonksiyon da yalnızca attr[0..=10]
        // yazar); serr AS_MAXCH; kilit tutuluyor. İki fonksiyon da `swe_set_topo` çağırır: bu
        // gözlemci yalnızca `SEFLG_TOPOCTR` ile yapılan hesapları etkiler ve bu sarmalayıcı o
        // bayrağı başka hiçbir yerde kullanmaz.
        let ret = unsafe {
            match kind {
                EclipseKind::Solar => ffi::swe_sol_eclipse_how(
                    jd_ut,
                    ffi::SEFLG_SWIEPH,
                    geopos.as_mut_ptr(),
                    attr.as_mut_ptr(),
                    serr.as_mut_ptr(),
                ),
                EclipseKind::Lunar => ffi::swe_lun_eclipse_how(
                    jd_ut,
                    ffi::SEFLG_SWIEPH,
                    geopos.as_mut_ptr(),
                    attr.as_mut_ptr(),
                    serr.as_mut_ptr(),
                ),
            }
        };
        if ret < 0 {
            return Err(EphError::Calc(read_cstr(&serr)));
        }
        // attr[0]: Güneş çapının örtülen kesri ya da tam gölge büyüklüğü; attr[6]: görünür
        // yükseklik (swecl.c, fonksiyon başlıkları).
        Ok(EclipseSight {
            magnitude: attr[0],
            altitude_deg: attr[6],
        })
    }

    fn swe_version(&self) -> String {
        Self::version()
    }
}

impl Drop for SwissEph {
    fn drop(&mut self) {
        // SAFETY: kilit hâlâ tutuluyor (_guard bu gövdeden sonra düşer).
        unsafe { ffi::swe_close() };
    }
}

#[cfg(test)]
mod tests {
    use super::norm360;

    #[test]
    fn norm360_never_returns_360() {
        assert_eq!(norm360(-1e-15), 0.0);
        assert_eq!(norm360(370.0), 10.0);
    }
}
