//! Yıl lordu (yol haritası §4.14, Plan 28). Beş görev vardır: muntha lordu, doğum lagnasının
//! lordu, yıl lagnasının lordu, üçlülük lordu (yıl lagnasının burcundan; gündüz ve gece ayrı) ve
//! gün-gece lordu (gündüz Güneş'in, gece Ay'ın burcunun lordu). Bir graha birden çok görev
//! tutabilir: adaylar görevleri tutan ayrı grahalardır. Yıl lordu, yıl lagnasına Tajika bakışı
//! olan adayların panchavargiya balası en yüksek olanıdır.
//!
//! Üçlülük tablosu ve seçim kuralları bellekten aktarılmıştır ve sahibin basılı kaynak onayını
//! bekler (`tests/golden/modules/varsha/REVIEW.md`). Lagnaya bakış burçtan burca sayılır; orb
//! aranmaz. Yorum ve hüküm yoktur: modül adayları, puanlarını ve seçimi hangi kuralın verdiğini
//! döner.

use serde::{Deserialize, Serialize};

use crate::dignity::sign_lord;
use crate::graha::Graha;
use crate::zodiac::Sign;

use super::muntha::YearFacts;
use super::panchavargiya::{panchavargiya_bala, PanchavargiyaBala};
use super::tajika::{tajika_aspect_kind, TajikaAspectKind};

use Graha::{Jupiter, Mars, Mercury, Moon, Saturn, Sun, Venus};

/// Yıl lordu adayının tuttuğu görev.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub enum YearOffice {
    MunthaLord,
    NatalLagnaLord,
    AnnualLagnaLord,
    TrirashiLord,
    DayNightLord,
}

impl YearOffice {
    /// Görev sırası; eşitlik bu sırayla bozulur.
    pub const ALL: [YearOffice; 5] = [
        YearOffice::MunthaLord,
        YearOffice::NatalLagnaLord,
        YearOffice::AnnualLagnaLord,
        YearOffice::TrirashiLord,
        YearOffice::DayNightLord,
    ];
}

/// Üçlülük lordları: yıl lagnasının burcu başına (gündüz lordu, gece lordu), Koç'tan Balık'a.
pub const TRIRASHI_LORDS: [(Graha, Graha); 12] = [
    (Sun, Jupiter),
    (Venus, Moon),
    (Saturn, Mercury),
    (Venus, Mars),
    (Jupiter, Sun),
    (Moon, Venus),
    (Mercury, Saturn),
    (Mars, Venus),
    (Saturn, Saturn),
    (Mars, Mars),
    (Jupiter, Jupiter),
    (Moon, Moon),
];

/// Yıl lagnasının burcunun üçlülük lordu.
pub fn trirashi_lord(annual_lagna: Sign, day: bool) -> Graha {
    let (by_day, by_night) = TRIRASHI_LORDS[annual_lagna.index()];
    if day {
        by_day
    } else {
        by_night
    }
}

/// Gün-gece lordu: gündüz Güneş'in, gece Ay'ın bulunduğu burcun lordu.
pub fn day_night_lord(sun_sign: Sign, moon_sign: Sign, day: bool) -> Graha {
    sign_lord(if day { sun_sign } else { moon_sign })
}

/// Bir aday: tuttuğu görevler, puanı ve yıl lagnasına bakışı.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct YearLordCandidate {
    pub graha: Graha,
    /// Görev sırasında, en az bir görev.
    pub offices: Vec<YearOffice>,
    pub bala: PanchavargiyaBala,
    /// Adayın burcu, yıl lagnasının burcundan sayınca, 1..=12.
    pub lagna_house: u8,
    /// Yıl lagnasına Tajika bakışı; 2, 6, 8 ve 12. burçtaki aday bakmaz.
    pub lagna_aspect: Option<TajikaAspectKind>,
}

/// Seçimi veren kural.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub enum YearLordRule {
    /// Lagnaya bakan adayların balası en yüksek olanı.
    Strongest,
    /// Bala eşit: daha çok görev tutan.
    MoreOffices,
    /// Bala ve görev sayısı eşit: görev sırasında önce gelen.
    OfficeOrder,
    /// Hiçbir aday lagnaya bakmıyor: muntha lordu.
    MunthaLord,
}

/// Yıl lordu ve dökümü.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct YearLord {
    /// Adaylar, ilk görevlerinin sırasında.
    pub candidates: Vec<YearLordCandidate>,
    pub lord: Graha,
    pub rule: YearLordRule,
}

/// İki balanın eşit sayıldığı fark.
const BALA_TIE: f64 = 1e-9;

/// Adaylardan yıl lordunu seçer; `candidates` görev sırasındadır ve ilki muntha lordudur.
fn choose(candidates: &[YearLordCandidate]) -> (Graha, YearLordRule) {
    let aspecting: Vec<&YearLordCandidate> = candidates
        .iter()
        .filter(|c| c.lagna_aspect.is_some())
        .collect();
    let Some(best) = aspecting.iter().map(|c| c.bala.bala).reduce(f64::max) else {
        return (candidates[0].graha, YearLordRule::MunthaLord);
    };
    let top: Vec<&YearLordCandidate> = aspecting
        .into_iter()
        .filter(|c| best - c.bala.bala <= BALA_TIE)
        .collect();
    if top.len() == 1 {
        return (top[0].graha, YearLordRule::Strongest);
    }
    let most = top.iter().map(|c| c.offices.len()).max().unwrap_or(0);
    let busiest: Vec<&YearLordCandidate> = top
        .into_iter()
        .filter(|c| c.offices.len() == most)
        .collect();
    if busiest.len() == 1 {
        (busiest[0].graha, YearLordRule::MoreOffices)
    } else {
        (busiest[0].graha, YearLordRule::OfficeOrder)
    }
}

/// Yıl lordu. `facts` yılın lagna olgularıdır; `lons`, yıllık haritanın yedi grahasının
/// `TAJIKA_GRAHAS` sırasında rasi çerçevesindeki boylamlarıdır; `day`, dönüş anının gündüz olup
/// olmadığıdır (`is_day_chart`).
pub fn year_lord(facts: &YearFacts, lons: &[f64; 7], day: bool) -> YearLord {
    let balas = panchavargiya_bala(lons);
    let sign_of = |g: Graha| Sign::of(lons[g as usize]);
    let holders = [
        facts.muntha.lord,
        facts.natal_lagna_lord,
        facts.lagna_lord,
        trirashi_lord(facts.lagna_sign, day),
        day_night_lord(sign_of(Sun), sign_of(Moon), day),
    ];
    let mut candidates: Vec<YearLordCandidate> = Vec::new();
    for (office, graha) in YearOffice::ALL.into_iter().zip(holders) {
        if let Some(c) = candidates.iter_mut().find(|c| c.graha == graha) {
            c.offices.push(office);
            continue;
        }
        let lagna_house = sign_of(graha).house_from(facts.lagna_sign);
        candidates.push(YearLordCandidate {
            graha,
            offices: vec![office],
            bala: balas[graha as usize],
            lagna_house,
            lagna_aspect: tajika_aspect_kind(lagna_house),
        });
    }
    let (lord, rule) = choose(&candidates);
    YearLord {
        candidates,
        lord,
        rule,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::varsha::{year_facts, PanchaPart, PanchaStanding};

    #[test]
    fn the_trirashi_table_follows_the_three_lords_of_each_element() {
        // İkinci yazım: her elementin (ateş, toprak, hava, su) gündüz, gece ve ortak lordu
        // vardır. Elementin ilk burcu (gündüz, gece), ikinci burcu (gece, gündüz), üçüncü burcu
        // iki durumda da ortak lordu alır.
        let elements = [
            (Sun, Jupiter, Saturn),
            (Venus, Moon, Mars),
            (Saturn, Mercury, Jupiter),
            (Venus, Mars, Moon),
        ];
        for sign in Sign::ALL {
            let i = sign.index();
            let (by_day, by_night, shared) = elements[i % 4];
            let expected = match i / 4 {
                0 => (by_day, by_night),
                1 => (by_night, by_day),
                _ => (shared, shared),
            };
            assert_eq!(TRIRASHI_LORDS[i], expected, "{sign:?}");
            assert_eq!(trirashi_lord(sign, true), expected.0);
            assert_eq!(trirashi_lord(sign, false), expected.1);
        }
        // Tablodan üç satır, elle: Koç gündüz Güneş, gece Jüpiter; Akrep gündüz Mars, gece
        // Venüs; Kova iki durumda da Jüpiter.
        assert_eq!(TRIRASHI_LORDS[0], (Sun, Jupiter));
        assert_eq!(TRIRASHI_LORDS[7], (Mars, Venus));
        assert_eq!(TRIRASHI_LORDS[10], (Jupiter, Jupiter));
    }

    #[test]
    fn the_day_night_lord_is_the_lord_of_the_sun_sign_by_day_and_the_moon_sign_by_night() {
        assert_eq!(day_night_lord(Sign::Aries, Sign::Taurus, true), Mars);
        assert_eq!(day_night_lord(Sign::Aries, Sign::Taurus, false), Venus);
        assert_eq!(day_night_lord(Sign::Leo, Sign::Cancer, true), Sun);
        assert_eq!(day_night_lord(Sign::Leo, Sign::Cancer, false), Moon);
    }

    fn candidate(graha: Graha, offices: &[YearOffice], bala: f64, house: u8) -> YearLordCandidate {
        let part = PanchaPart {
            lord: graha,
            standing: PanchaStanding::Own,
            points: 0.0,
        };
        YearLordCandidate {
            graha,
            offices: offices.to_vec(),
            bala: PanchavargiyaBala {
                graha,
                kshetra: part,
                uccha: 0.0,
                hadda: part,
                drekkana: part,
                navamsha: part,
                total: bala * 4.0,
                bala,
            },
            lagna_house: house,
            lagna_aspect: tajika_aspect_kind(house),
        }
    }

    #[test]
    fn the_strongest_candidate_that_aspects_the_lagna_is_chosen() {
        use YearOffice::{AnnualLagnaLord, DayNightLord, MunthaLord, NatalLagnaLord, TrirashiLord};
        // En güçlü aday lagnaya bakıyor.
        let all = [
            candidate(Sun, &[MunthaLord], 9.0, 3),
            candidate(Venus, &[NatalLagnaLord, DayNightLord], 12.0, 5),
            candidate(Saturn, &[AnnualLagnaLord], 14.0, 7),
            candidate(Jupiter, &[TrirashiLord], 11.0, 1),
        ];
        assert_eq!(choose(&all), (Saturn, YearLordRule::Strongest));
        // En güçlü aday (Satürn, 8. burçta) lagnaya bakmıyor: sıradaki güçlü bakan aday.
        let blind = [
            candidate(Sun, &[MunthaLord], 9.0, 3),
            candidate(Venus, &[NatalLagnaLord, DayNightLord], 12.0, 5),
            candidate(Saturn, &[AnnualLagnaLord], 14.0, 8),
            candidate(Jupiter, &[TrirashiLord], 11.0, 1),
        ];
        assert_eq!(choose(&blind), (Venus, YearLordRule::Strongest));
        // Lagnaya tek aday bakıyor: balası en düşük olsa da o seçilir.
        let single = [
            candidate(Sun, &[MunthaLord], 9.0, 2),
            candidate(Venus, &[NatalLagnaLord, DayNightLord], 12.0, 6),
            candidate(Saturn, &[AnnualLagnaLord], 14.0, 8),
            candidate(Jupiter, &[TrirashiLord], 5.0, 11),
        ];
        assert_eq!(choose(&single), (Jupiter, YearLordRule::Strongest));
    }

    #[test]
    fn ties_go_to_more_offices_then_to_the_office_order_and_no_aspect_to_the_muntha_lord() {
        use YearOffice::{AnnualLagnaLord, DayNightLord, MunthaLord, NatalLagnaLord, TrirashiLord};
        // Bala eşit (12): iki görev tutan Venüs.
        let offices = [
            candidate(Sun, &[MunthaLord], 12.0, 3),
            candidate(Venus, &[NatalLagnaLord, DayNightLord], 12.0, 5),
            candidate(Saturn, &[AnnualLagnaLord], 10.0, 7),
            candidate(Jupiter, &[TrirashiLord], 11.0, 1),
        ];
        assert_eq!(choose(&offices), (Venus, YearLordRule::MoreOffices));
        // Bala ve görev sayısı eşit: görev sırasında önce gelen (doğum lagnasının lordu Mars,
        // yıl lagnasının lordu Satürn'den öncedir).
        let order = [
            candidate(Sun, &[MunthaLord], 9.0, 3),
            candidate(Mars, &[NatalLagnaLord], 13.0, 4),
            candidate(Saturn, &[AnnualLagnaLord], 13.0, 7),
            candidate(Jupiter, &[TrirashiLord, DayNightLord], 11.0, 1),
        ];
        assert_eq!(choose(&order), (Mars, YearLordRule::OfficeOrder));
        // Eşitlik yalnızca lagnaya bakanlar arasında aranır: bakmayan eşit aday sayılmaz.
        let blind_tie = [
            candidate(Sun, &[MunthaLord], 9.0, 3),
            candidate(Mars, &[NatalLagnaLord], 13.0, 6),
            candidate(Saturn, &[AnnualLagnaLord], 13.0, 7),
            candidate(Jupiter, &[TrirashiLord, DayNightLord], 11.0, 1),
        ];
        assert_eq!(choose(&blind_tie), (Saturn, YearLordRule::Strongest));
        // Hiçbir aday lagnaya bakmıyor (2, 6, 8, 12): muntha lordu.
        let none = [
            candidate(Sun, &[MunthaLord], 4.0, 2),
            candidate(Venus, &[NatalLagnaLord, DayNightLord], 12.0, 6),
            candidate(Saturn, &[AnnualLagnaLord], 14.0, 8),
            candidate(Jupiter, &[TrirashiLord], 11.0, 12),
        ];
        assert_eq!(choose(&none), (Sun, YearLordRule::MunthaLord));
        // Tek graha beş görevi de tutuyor ve lagnaya bakıyor.
        let one = [candidate(Mars, &YearOffice::ALL, 7.0, 1)];
        assert_eq!(choose(&one), (Mars, YearLordRule::Strongest));
    }

    #[test]
    fn the_five_offices_are_gathered_into_distinct_candidates() {
        // Doğum lagnası Boğa, yıl lagnası Kova, yıl 3: muntha Aslan (lordu Güneş); doğum
        // lagnasının lordu Venüs, yıl lagnasının lordu Satürn. Gece: Kova'nın üçlülük lordu
        // Jüpiter; Ay Boğa'da, gün-gece lordu Venüs.
        let facts = year_facts(Sign::Taurus, Sign::Aquarius, 3);
        // Güneş Koç 10°, Ay Boğa 3°, Mars Akrep 5°, Merkür Koç 20°, Jüpiter Aslan 16°,
        // Venüs Balık 27°, Satürn Kova 10°.
        let lons = [10.0, 33.0, 215.0, 20.0, 136.0, 357.0, 310.0];
        let y = year_lord(&facts, &lons, false);
        let summary: Vec<_> = y
            .candidates
            .iter()
            .map(|c| (c.graha, c.offices.clone(), c.lagna_house, c.lagna_aspect))
            .collect();
        use TajikaAspectKind::{OpenEnemy, SecretFriend};
        use YearOffice::{AnnualLagnaLord, DayNightLord, MunthaLord, NatalLagnaLord, TrirashiLord};
        assert_eq!(
            summary,
            [
                // Kova'dan sayınca: Koç 3., Balık 2., Kova 1., Aslan 7. burç.
                (Sun, vec![MunthaLord], 3, Some(SecretFriend)),
                (Venus, vec![NatalLagnaLord, DayNightLord], 2, None),
                (Saturn, vec![AnnualLagnaLord], 1, Some(OpenEnemy)),
                (Jupiter, vec![TrirashiLord], 7, Some(OpenEnemy)),
            ]
        );
        // Balalar (20 üzerinden): Güneş 13,75; Venüs 14,0625; Satürn 14,4444; Jüpiter 13,8611.
        // Satürn Kova 10°: kshetra kendi burcu 30; uccha: düşüş Koç 20°, 70° uzakta → 7,7778;
        // hadda Kova 7–13 Venüs, Venüs Kova'dan 2. burçta: nötr → 7,5; drekkana Kova'nın ikinci
        // dilimi Merkür, Merkür Kova'dan 3. burçta: dost → 7,5; navamsha Kova 10° dördüncü
        // navamsha, Terazi'den dördüncü burç Oğlak: kendi → 5. Toplam 57,7778.
        let bala: Vec<f64> = y.candidates.iter().map(|c| c.bala.bala).collect();
        let expected = [
            13.75,
            14.0625,
            (50.0 + 70.0 / 9.0) / 4.0,
            10.0 + 139.0 / 36.0,
        ];
        for (got, want) in bala.iter().zip(expected) {
            assert!((got - want).abs() < 1e-9, "{got} vs {want}");
        }
        // Venüs lagnaya bakmaz; bakanların en güçlüsü Satürn'dür.
        assert_eq!((y.lord, y.rule), (Saturn, YearLordRule::Strongest));
        // Gündüz okunsaydı: Kova'nın üçlülük lordu yine Jüpiter; gün-gece lordu Güneş'in
        // burcunun (Koç) lordu Mars olurdu ve beşinci aday olarak eklenirdi.
        let by_day = year_lord(&facts, &lons, true);
        let grahas: Vec<_> = by_day.candidates.iter().map(|c| c.graha).collect();
        assert_eq!(grahas, [Sun, Venus, Saturn, Jupiter, Mars]);
        assert_eq!(by_day.candidates[1].offices, [NatalLagnaLord]);
        assert_eq!(by_day.candidates[4].offices, [DayNightLord]);
    }
}
