use crate::ffi;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Body {
    Sun,
    Moon,
    Mercury,
    Venus,
    Mars,
    Jupiter,
    Saturn,
    MeanNode,
    TrueNode,
}

impl Body {
    pub(crate) fn se_id(self) -> i32 {
        match self {
            Self::Sun => 0,
            Self::Moon => 1,
            Self::Mercury => 2,
            Self::Venus => 3,
            Self::Mars => 4,
            Self::Jupiter => 5,
            Self::Saturn => 6,
            Self::MeanNode => 10,
            Self::TrueNode => 11,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SiderealMode {
    Lahiri,
    Raman,
    Krishnamurti,
    TrueChitra,
    /// Kullanıcı tanımlı: `t0_jd_ut` anında ayanamsa `ayan_t0_deg` derecedir.
    Custom {
        t0_jd_ut: f64,
        ayan_t0_deg: f64,
    },
}

impl SiderealMode {
    pub(crate) fn se_params(self) -> (i32, f64, f64) {
        match self {
            Self::Lahiri => (ffi::SE_SIDM_LAHIRI, 0.0, 0.0),
            Self::Raman => (ffi::SE_SIDM_RAMAN, 0.0, 0.0),
            Self::Krishnamurti => (ffi::SE_SIDM_KRISHNAMURTI, 0.0, 0.0),
            Self::TrueChitra => (ffi::SE_SIDM_TRUE_CITRA, 0.0, 0.0),
            Self::Custom {
                t0_jd_ut,
                ayan_t0_deg,
            } => (
                ffi::SE_SIDM_USER | ffi::SE_SIDBIT_USER_UT,
                t0_jd_ut,
                ayan_t0_deg,
            ),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Zodiac {
    Tropical,
    Sidereal(SiderealMode),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Precision {
    /// Swiss Ephemeris veri dosyalarıyla tam hassasiyet.
    SwissEph,
    /// Dosya aralığı dışında Moshier analitik yedeği (düşük hassasiyet).
    Moshier,
}

/// Ayanamsa değeri ve hesabın hassasiyeti.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ayanamsa {
    pub deg: f64,
    pub precision: Precision,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BodyPosition {
    pub lon: f64,
    pub lat: f64,
    pub distance_au: f64,
    pub lon_speed: f64,
    pub lat_speed: f64,
    pub dist_speed: f64,
    pub precision: Precision,
}

impl BodyPosition {
    pub fn is_retrograde(&self) -> bool {
        self.lon_speed < 0.0
    }
}

/// Ev sistemi. SE harf kodları `swehouse.c` içindeki `swe_house_name` ile aynıdır.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HouseSystem {
    /// 'W': lagna burcundan başlayan tam burç evleri.
    WholeSign,
    /// 'S': Porphyry bölümlerinin ortaları; dönen cusp'lar bhava başlangıcıdır (sandhi).
    Sripati,
    /// 'P': Placidus. Kutup dairesinde SE Porphyry'ye düşer (`Houses::porphyry_fallback`).
    Placidus,
}

impl HouseSystem {
    pub(crate) fn se_code(self) -> i32 {
        let c = match self {
            Self::WholeSign => b'W',
            Self::Sripati => b'S',
            Self::Placidus => b'P',
        };
        i32::from(c)
    }
}

/// Lagna, MC ve 12 ev başlangıcı, derece, [0, 360).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Houses {
    /// `cusps[0]` 1. evin başlangıcı, …, `cusps[11]` 12. evin başlangıcı.
    pub cusps: [f64; 12],
    pub asc: f64,
    pub mc: f64,
    /// Placidus kutup dairesinde hesaplanamadı; cusp'lar Porphyry'dir.
    pub porphyry_fallback: bool,
}

/// Güneş olayı.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RiseSet {
    Rise,
    Set,
}

impl RiseSet {
    pub(crate) fn se_code(self) -> i32 {
        match self {
            Self::Rise => ffi::SE_CALC_RISE,
            Self::Set => ffi::SE_CALC_SET,
        }
    }
}

/// Doğuş ve batışta ufka değen nokta.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SunDisc {
    /// Disk merkezi, kırılmasız, jeosantrik (`SE_BIT_HINDU_RISING`).
    CenterNoRefraction,
    /// Üst kenar, standart atmosfer kırılmasıyla (SE varsayılanı).
    UpperLimbRefracted,
}

impl SunDisc {
    pub(crate) fn rsmi_bits(self) -> i32 {
        match self {
            Self::CenterNoRefraction => ffi::SE_BIT_HINDU_RISING,
            Self::UpperLimbRefracted => 0,
        }
    }
}

/// Tutulan cisim.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EclipseKind {
    /// Güneş tutulması (yeni ayda).
    Solar,
    /// Ay tutulması (dolunayda).
    Lunar,
}

/// Tutulmanın türü. Güneş: `Total`, `Annular`, `Hybrid`, `Partial`. Ay: `Total`, `Partial`,
/// `Penumbral`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EclipseType {
    Total,
    /// Halka biçimli güneş tutulması.
    Annular,
    /// Halka-tam güneş tutulması: yolun bir bölümünde halka biçimli, bir bölümünde tam.
    Hybrid,
    Partial,
    /// Yarı gölge ay tutulması.
    Penumbral,
}

impl EclipseType {
    /// SE dönüş bitlerinden tür; bilinen bir tür biti yoksa `None`.
    pub(crate) fn from_se(kind: EclipseKind, retflag: i32) -> Option<Self> {
        let has = |bit: i32| retflag & bit != 0;
        match kind {
            // Hibrit biti tek başına gelir; yine de öteki bitlerden önce okunur.
            EclipseKind::Solar if has(ffi::SE_ECL_ANNULAR_TOTAL) => Some(Self::Hybrid),
            EclipseKind::Solar if has(ffi::SE_ECL_TOTAL) => Some(Self::Total),
            EclipseKind::Solar if has(ffi::SE_ECL_ANNULAR) => Some(Self::Annular),
            EclipseKind::Solar if has(ffi::SE_ECL_PARTIAL) => Some(Self::Partial),
            EclipseKind::Lunar if has(ffi::SE_ECL_TOTAL) => Some(Self::Total),
            EclipseKind::Lunar if has(ffi::SE_ECL_PARTIAL) => Some(Self::Partial),
            EclipseKind::Lunar if has(ffi::SE_ECL_PENUMBRAL) => Some(Self::Penumbral),
            _ => None,
        }
    }
}

/// Bir tutulmanın yerden bağımsız olguları; anlar UT JD.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Eclipse {
    pub kind: EclipseKind,
    pub eclipse_type: EclipseType,
    /// En büyük evre.
    pub max_jd_ut: f64,
    /// Güneş: yeryüzündeki başlangıç. Ay: yarı gölgenin başlangıcı. Hesaplanmadıysa `None`.
    pub begin_jd_ut: Option<f64>,
    /// Güneş: yeryüzündeki bitiş. Ay: yarı gölgenin bitişi. Hesaplanmadıysa `None`.
    pub end_jd_ut: Option<f64>,
}

/// Bir tutulmanın bir andaki, bir yerden görünümü.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EclipseSight {
    /// Güneş: Güneş çapının o yerden örtülü görünen kesri; tutulma o yerden görünmüyorsa ya da
    /// Güneş ufkun altındaysa 0. Ay: o andaki tam gölge büyüklüğü (yerden bağımsızdır; yarı
    /// gölge evresinde sıfır ya da eksidir).
    pub magnitude: f64,
    /// Tutulan cismin (Güneş ya da Ay) o yerdeki görünür yüksekliği, derece; ufkun altında eksi.
    pub altitude_deg: f64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eclipse_types_are_read_from_the_se_bits() {
        use EclipseKind::{Lunar, Solar};
        // swephexp.h: CENTRAL 1, NONCENTRAL 2, TOTAL 4, ANNULAR 8, PARTIAL 16, ANNULAR_TOTAL 32,
        // PENUMBRAL 64. Merkezî olma bitleri türü değiştirmez.
        for (kind, bits, want) in [
            (Solar, 4 | 1, Some(EclipseType::Total)),
            (Solar, 8 | 1, Some(EclipseType::Annular)),
            (Solar, 8 | 2, Some(EclipseType::Annular)),
            (Solar, 32 | 1, Some(EclipseType::Hybrid)),
            (Solar, 16, Some(EclipseType::Partial)),
            (Lunar, 4, Some(EclipseType::Total)),
            (Lunar, 16, Some(EclipseType::Partial)),
            (Lunar, 64, Some(EclipseType::Penumbral)),
            // Tür biti yok; ay tutulması halka biçimli ya da hibrit, güneş tutulması yarı gölge olmaz.
            (Solar, 0, None),
            (Solar, 1, None),
            (Solar, 64, None),
            (Lunar, 0, None),
            (Lunar, 8, None),
            (Lunar, 32, None),
        ] {
            assert_eq!(EclipseType::from_se(kind, bits), want, "{kind:?} {bits}");
        }
    }
}
