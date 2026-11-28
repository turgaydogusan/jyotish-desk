//! Tutulmalar (yol haritası Plan 30, §4.12): bir tarih aralığındaki güneş ve ay tutulmaları ve
//! olguları. Tutulmanın anı ve türü ephemeris motorundan gelir (`Ephemeris::next_eclipse`); bu
//! modül Güneş'in ve Ay'ın burcunu ve nakshatrasını ekler.
//!
//! Hepsi olgudur: yorum, hüküm ve sıralama yoktur; tutulmaya bağlı törensel süreler
//! hesaplanmaz. Sonuç `Chart`'a eklenmez ve saklanmaz (K1).

pub mod events;
pub mod facts;

pub use events::eclipse_events;
pub use facts::{
    eclipses_between, EclipseFacts, EclipseKind, EclipseType, LuminaryPlace, ECLIPSE_METHOD,
};
