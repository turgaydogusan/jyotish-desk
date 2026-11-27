//! Tajika bakışları (yol haritası §4.14, Plan 28): bakışın türü burçtan burca sayımla, kesinliği
//! iki grahanın deeptamsha ortalamasıyla okunur. Aynı sayım Tajika dostluğunu da verir
//! (`tajika_relation`): panchavargiya bala lordun grahaya durumunu buradan okur. Gündüz-gece
//! ayrımı (`is_day_chart`) yıl lordunun ve sahamların ortak girdisidir.
//!
//! Tablolar bellekten aktarılmıştır ve sahibin basılı kaynak onayını bekler
//! (`tests/golden/modules/varsha/REVIEW.md`). Yalnızca yedi graha bakar; düğümlerin Tajika
//! bakışı ve deeptamshası yoktur. Burçlar rasi çerçevesindedir (K5).

use serde::{Deserialize, Serialize};

use crate::graha::Graha;
use crate::zodiac::{angular_distance, normalize, Sign};

/// Tajika hesaplarına giren yedi graha, `Graha::ALL` sırasında.
pub const TAJIKA_GRAHAS: [Graha; 7] = [
    Graha::Sun,
    Graha::Moon,
    Graha::Mars,
    Graha::Mercury,
    Graha::Jupiter,
    Graha::Venus,
    Graha::Saturn,
];

/// Deeptamsha (derece), `TAJIKA_GRAHAS` sırasında: Güneş 15, Ay 12, Mars 8, Merkür 7,
/// Jüpiter 9, Venüs 7, Satürn 9.
pub const DEEPTAMSHA_DEG: [f64; 7] = [15.0, 12.0, 8.0, 7.0, 9.0, 7.0, 9.0];

/// Grahanın deeptamshası; düğümler için `None`.
pub fn deeptamsha(graha: Graha) -> Option<f64> {
    DEEPTAMSHA_DEG.get(graha as usize).copied()
}

/// Tajika bakışının türü.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub enum TajikaAspectKind {
    /// 5. ve 9. burç: açık dost bakış.
    OpenFriend,
    /// 3. ve 11. burç: gizli dost bakış.
    SecretFriend,
    /// 4. ve 10. burç: gizli düşman bakış.
    SecretEnemy,
    /// 1. ve 7. burç: açık düşman bakış (kavuşum ve karşıtlık).
    OpenEnemy,
}

/// Bakanın burcundan sayınca `house`. burçtaki noktaya bakışın türü; 2, 6, 8 ve 12. burca bakış
/// yoktur. `house` 1..=12 dışındaysa `None`.
pub fn tajika_aspect_kind(house: u8) -> Option<TajikaAspectKind> {
    match house {
        5 | 9 => Some(TajikaAspectKind::OpenFriend),
        3 | 11 => Some(TajikaAspectKind::SecretFriend),
        4 | 10 => Some(TajikaAspectKind::SecretEnemy),
        1 | 7 => Some(TajikaAspectKind::OpenEnemy),
        _ => None,
    }
}

/// Bakışın tam açısı: `house`. burç `(house − 1) × 30°` ileridedir. Bakış yoksa `None`.
pub fn tajika_aspect_angle(house: u8) -> Option<f64> {
    tajika_aspect_kind(house).map(|_| f64::from(house - 1) * 30.0)
}

/// Tajika dostluğu: yıllık haritadaki burç sayımından.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub enum TajikaRelation {
    Friend,
    Neutral,
    Enemy,
}

/// Bir grahadan sayınca `house`. burçtaki grahanın ona durumu: 3, 5, 9, 11 dost; 1, 4, 7, 10
/// düşman; 2, 6, 8, 12 nötr. Sayım iki yönden de aynı sonucu verir.
pub fn tajika_relation(house: u8) -> TajikaRelation {
    match tajika_aspect_kind(house) {
        Some(TajikaAspectKind::OpenFriend | TajikaAspectKind::SecretFriend) => {
            TajikaRelation::Friend
        }
        Some(TajikaAspectKind::SecretEnemy | TajikaAspectKind::OpenEnemy) => TajikaRelation::Enemy,
        None => TajikaRelation::Neutral,
    }
}

/// İki graha arasındaki Tajika bakışı.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct TajikaAspect {
    pub from: Graha,
    pub to: Graha,
    /// `to`'nun burcu, `from`'un burcundan sayınca, 1..=12.
    pub house: u8,
    pub kind: TajikaAspectKind,
    /// Bakışın tam açısı, derece.
    pub angle: f64,
    /// `from`'dan `to`'ya ileri yayın tam açıdan uzaklığı, derece.
    pub deviation: f64,
    /// İki grahanın deeptamsha ortalaması, derece.
    pub orb: f64,
    /// `deviation <= orb`.
    pub within_orb: bool,
}

/// `from`'dan `to`'ya Tajika bakışı; boylamlar rasi çerçevesindedir. Burçlar bakışmıyorsa
/// (2, 6, 8, 12) ya da iki uçtan biri düğümse `None`. Bakış karşılıklıdır: uçlar yer
/// değiştirince tür, uzaklık ve orb aynıdır.
pub fn tajika_aspect(from: (Graha, f64), to: (Graha, f64)) -> Option<TajikaAspect> {
    let orb = (deeptamsha(from.0)? + deeptamsha(to.0)?) / 2.0;
    let house = Sign::of(to.1).house_from(Sign::of(from.1));
    let kind = tajika_aspect_kind(house)?;
    let angle = tajika_aspect_angle(house)?;
    let deviation = angular_distance(normalize(to.1 - from.1), angle);
    Some(TajikaAspect {
        from: from.0,
        to: to.0,
        house,
        kind,
        angle,
        deviation,
        orb,
        within_orb: deviation <= orb,
    })
}

/// Yedi grahanın bakışan çiftleri; `lons`, `TAJIKA_GRAHAS` sırasında rasi çerçevesindeki
/// boylamlardır. Her çift bir kez, sırada önce gelen grahadan sayılarak yazılır.
pub fn tajika_aspects(lons: &[f64; 7]) -> Vec<TajikaAspect> {
    let mut out = Vec::new();
    for i in 0..7 {
        for j in i + 1..7 {
            let from = (TAJIKA_GRAHAS[i], lons[i]);
            let to = (TAJIKA_GRAHAS[j], lons[j]);
            out.extend(tajika_aspect(from, to));
        }
    }
    out
}

/// Gündüz haritası mı: Güneş ufkun üstündeyse doğru. Güneş ekliptiğin üstünde yürür; ekliptiğin
/// lagnadan geriye doğru yarısı ufkun üstündedir: Güneş lagnadan ileri sayınca 180° ile 360°
/// arasındaysa (7–12. eşit evler) gündüzdür. İki boylam aynı çerçevede verilir. Tam ufukta:
/// batarken gündüz, doğarken gece sayılır.
pub fn is_day_chart(lagna_lon: f64, sun_lon: f64) -> bool {
    normalize(sun_lon - lagna_lon) >= 180.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_kind_of_the_aspect_follows_the_sign_count() {
        use TajikaAspectKind::{OpenEnemy, OpenFriend, SecretEnemy, SecretFriend};
        let kinds: Vec<_> = (1..=12).map(tajika_aspect_kind).collect();
        assert_eq!(
            kinds,
            [
                Some(OpenEnemy),
                None,
                Some(SecretFriend),
                Some(SecretEnemy),
                Some(OpenFriend),
                None,
                Some(OpenEnemy),
                None,
                Some(OpenFriend),
                Some(SecretEnemy),
                Some(SecretFriend),
                None,
            ]
        );
        assert_eq!(tajika_aspect_kind(0), None);
        assert_eq!(tajika_aspect_kind(13), None);
        // Açılar: 3. burç 60°, 4. 90°, 5. 120°, 7. 180°, 9. 240°, 10. 270°, 11. 300°.
        let angles: Vec<_> = (1..=12).filter_map(tajika_aspect_angle).collect();
        assert_eq!(angles, [0.0, 60.0, 90.0, 120.0, 180.0, 240.0, 270.0, 300.0]);
    }

    #[test]
    fn the_count_is_mutual_and_gives_the_tajika_relation() {
        // İkinci yazım: a'dan b'ye sayım h ise b'den a'ya sayım 14 − h'dir (h = 1 için 1);
        // tür ve dostluk iki yönden de aynıdır.
        for h in 1..=12_u8 {
            let back = if h == 1 { 1 } else { 14 - h };
            assert_eq!(tajika_aspect_kind(h), tajika_aspect_kind(back), "house {h}");
            assert_eq!(tajika_relation(h), tajika_relation(back), "house {h}");
        }
        let relations: Vec<_> = (1..=12).map(tajika_relation).collect();
        use TajikaRelation::{Enemy, Friend, Neutral};
        assert_eq!(
            relations,
            [
                Enemy, Neutral, Friend, Enemy, Friend, Neutral, Enemy, Neutral, Friend, Enemy,
                Friend, Neutral
            ]
        );
    }

    #[test]
    fn deeptamsha_belongs_to_the_seven_grahas() {
        let values: Vec<_> = Graha::ALL.into_iter().map(deeptamsha).collect();
        assert_eq!(
            values,
            [
                Some(15.0),
                Some(12.0),
                Some(8.0),
                Some(7.0),
                Some(9.0),
                Some(7.0),
                Some(9.0),
                None,
                None
            ]
        );
        assert_eq!(TAJIKA_GRAHAS, Graha::ALL[..7]);
    }

    #[test]
    fn an_aspect_between_two_grahas_has_a_deviation_and_a_mean_orb() {
        // Güneş Koç 10°, Jüpiter Aslan 16° (136°): 5. burç, açık dost bakış; tam açı 120°,
        // uzaklık 126° − 120° = 6°; orb (15 + 9) ÷ 2 = 12° → orb içinde.
        let a = tajika_aspect((Graha::Sun, 10.0), (Graha::Jupiter, 136.0)).unwrap();
        assert_eq!(
            a,
            TajikaAspect {
                from: Graha::Sun,
                to: Graha::Jupiter,
                house: 5,
                kind: TajikaAspectKind::OpenFriend,
                angle: 120.0,
                deviation: 6.0,
                orb: 12.0,
                within_orb: true,
            }
        );
        // Ters yönden: Jüpiter'den Güneş 9. burçtadır; tür, uzaklık ve orb aynıdır.
        let back = tajika_aspect((Graha::Jupiter, 136.0), (Graha::Sun, 10.0)).unwrap();
        assert_eq!(
            (
                back.house,
                back.kind,
                back.angle,
                back.deviation,
                back.orb,
                back.within_orb
            ),
            (9, TajikaAspectKind::OpenFriend, 240.0, 6.0, 12.0, true)
        );
        // Mars Boğa 2° (32°), Venüs Aslan 29° (149°): 4. burç, gizli düşman; tam açı 90°,
        // uzaklık 117° − 90° = 27°; orb (8 + 7) ÷ 2 = 7,5° → burç bakışı var, orb dışında.
        let wide = tajika_aspect((Graha::Mars, 32.0), (Graha::Venus, 149.0)).unwrap();
        assert_eq!(
            (
                wide.house,
                wide.kind,
                wide.deviation,
                wide.orb,
                wide.within_orb
            ),
            (4, TajikaAspectKind::SecretEnemy, 27.0, 7.5, false)
        );
        // Orbun sınırı içeridedir: Ay 0°, Satürn 190,5°: 7. burç, uzaklık 10,5° = (12 + 9) ÷ 2.
        let edge = tajika_aspect((Graha::Moon, 0.0), (Graha::Saturn, 190.5)).unwrap();
        assert_eq!(
            (edge.deviation, edge.orb, edge.within_orb),
            (10.5, 10.5, true)
        );
        // Kavuşum: aynı burç, 1. sayım; açı 0°.
        let together = tajika_aspect((Graha::Mercury, 95.0), (Graha::Venus, 91.0)).unwrap();
        assert_eq!(
            (together.house, together.kind, together.deviation),
            (1, TajikaAspectKind::OpenEnemy, 4.0)
        );
        // 2, 6, 8 ve 12. burca bakış yoktur; düğümler bakmaz ve bakılmaz.
        assert_eq!(tajika_aspect((Graha::Sun, 10.0), (Graha::Moon, 40.0)), None);
        assert_eq!(
            tajika_aspect((Graha::Sun, 10.0), (Graha::Moon, 160.0)),
            None
        );
        assert_eq!(
            tajika_aspect((Graha::Rahu, 10.0), (Graha::Moon, 130.0)),
            None
        );
        assert_eq!(
            tajika_aspect((Graha::Sun, 10.0), (Graha::Ketu, 130.0)),
            None
        );
    }

    #[test]
    fn the_pair_list_counts_each_aspecting_pair_once() {
        // Yedi graha aynı burçta: 21 çiftin hepsi kavuşumdur.
        let together = tajika_aspects(&[5.0; 7]);
        assert_eq!(together.len(), 21);
        assert!(together.iter().all(|a| a.house == 1 && a.deviation == 0.0));
        // Ardışık burçlarda yedi graha (Koç … Terazi, hepsi 15°): i < j çiftinde sayım
        // j − i + 1'dir; bakışan sayımlar 3, 4, 5, 7'dir (farklar 2, 3, 4, 6).
        let lons: [f64; 7] = std::array::from_fn(|i| i as f64 * 30.0 + 15.0);
        let list = tajika_aspects(&lons);
        let expected = (0..7)
            .flat_map(|i| (i + 1..7).map(move |j| (i, j)))
            .filter(|(i, j)| matches!(j - i, 2 | 3 | 4 | 6))
            .count();
        assert_eq!((list.len(), expected), (13, 13));
        assert!(list.iter().all(|a| (a.from as usize) < (a.to as usize)));
        // Hepsi tam açıdadır.
        assert!(list.iter().all(|a| a.deviation == 0.0 && a.within_orb));
    }

    #[test]
    fn day_and_night_are_read_from_the_sun_and_the_lagna() {
        // Lagna 100°. Güneş 280°'de batıyor (gündüz sayılır), 10°'de (lagnadan 270° ileride)
        // tepeye yakındır; 100°'de doğuyor (gece sayılır), 190°'de ufkun altındadır.
        assert!(is_day_chart(100.0, 280.0));
        assert!(is_day_chart(100.0, 10.0));
        assert!(is_day_chart(100.0, 99.999));
        assert!(!is_day_chart(100.0, 100.0));
        assert!(!is_day_chart(100.0, 190.0));
        assert!(!is_day_chart(100.0, 279.999));
        // Çerçeve kaydırması sonucu değiştirmez (iki boylam birlikte kayar).
        for shift in [24.0, 200.0, 359.0] {
            assert!(is_day_chart(100.0 + shift, 10.0 + shift));
            assert!(!is_day_chart(100.0 + shift, 190.0 + shift));
        }
    }
}
