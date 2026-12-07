//! Sarvatobhadra chakra (yol haritası §4.15, Plan 31): 28'li nakshatra bölümü, 81 hücrelik
//! ızgara ve vedha.
//!
//! - `nakshatra28`: Abhijit'li yirmi sekiz bölüm; motorun 27'li bölümü (`zodiac::nakshatra_pada`)
//!   olduğu gibi durur.
//!
//! Izgara, Abhijit yayı ve vedha kuralı klasik tanımdan bellekten aktarılmıştır ve sahibin
//! basılı kaynak onayını bekler (Y4): `tests/golden/modules/sarvatobhadra/REVIEW.md`. Onaya dek
//! panel "doğrulanmamış tablo" notu taşır. Sonuç saklanmaz ve `Chart`'a eklenmez (K1).

pub mod nakshatra28;

pub use nakshatra28::{nakshatra28, ABHIJIT_NUMBER, NAKSHATRA28_BOUNDS};
