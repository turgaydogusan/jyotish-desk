//! Sarvatobhadra chakra (yol haritası §4.15, Plan 31): 28'li nakshatra bölümü, 81 hücrelik
//! ızgara ve vedha.
//!
//! - `nakshatra28`: Abhijit'li yirmi sekiz bölüm; motorun 27'li bölümü (`zodiac::nakshatra_pada`)
//!   olduğu gibi durur.
//! - `collect`: haritayı hesaplayan toplayıcı ve saf rapor fonksiyonu.
//! - `grid`: 9 × 9 ızgaranın sabit içeriği ve hücre aramaları.
//! - `vedha`: karşılıklı kenarlardaki nakshatralar arasındaki engel ve grahanın hareket kuralı.
//!
//! Izgara, Abhijit yayı ve vedha kuralı klasik tanımdan bellekten aktarılmıştır ve sahibin
//! basılı kaynak onayını bekler (Y4): `tests/golden/modules/sarvatobhadra/REVIEW.md`. Onaya dek
//! panel "doğrulanmamış tablo" notu taşır. Sonuç saklanmaz ve `Chart`'a eklenmez (K1).

pub mod collect;
pub mod grid;
pub mod nakshatra28;
pub mod vedha;

pub use collect::{
    compute_sarvatobhadra, sarvatobhadra, Sarvatobhadra, SbcPlacement, SbcPoint, SbcVedha,
};
pub use grid::{
    sbc_cell_of_nakshatra, sbc_content, sbc_corner, sbc_tithi_days, SbcCellRef, SbcContent,
    SbcCorner, SARVATOBHADRA_GRID, SBC_CONSONANTS, SBC_VOWELS,
};
pub use nakshatra28::{nakshatra28, ABHIJIT_NUMBER, NAKSHATRA28_BOUNDS};
pub use vedha::{
    sbc_side, vedha_of, vedha_targets, SbcSide, VedhaDirection, VedhaHit, VedhaSide, VedhaTargets,
    SARVATOBHADRA_METHOD,
};
