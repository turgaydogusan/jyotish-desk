//! Tutulmalar (yol haritası Plan 30, §4.12): bir tarih aralığındaki güneş ve ay tutulmaları ve
//! olguları. Tutulmanın anı ve türü ephemeris motorundan gelir (`Ephemeris::next_eclipse`); bu
//! modül Güneş'in ve Ay'ın burcunu ve nakshatrasını (`facts`), tutulmanın bir yerden görünümünü
//! (`local`) ve doğum grahalarına yakınlığını (`natal`) ekler.
//!
//! Hepsi olgudur: yorum, hüküm ve sıralama yoktur; tutulmaya bağlı törensel süreler
//! hesaplanmaz. Sonuç `Chart`'a eklenmez ve saklanmaz (K1).

pub mod events;
pub mod facts;
pub mod local;
pub mod natal;

pub use events::eclipse_events;
pub use facts::{
    eclipses_between, EclipseFacts, EclipseKind, EclipseType, LuminaryPlace, ECLIPSE_METHOD,
};
pub use local::{
    eclipse_local, EclipseLocal, LUNAR_SIGHT_STEP_DAYS, MAX_ECLIPSE_DAYS, SOLAR_FINE_STEP_DAYS,
    SOLAR_SIGHT_STEP_DAYS,
};
pub use natal::{natal_contacts, NatalContact, ECLIPSE_NATAL_ORB_DEG};
