# İleri modüllerin el örnekleri

`crates/jyotish-core/tests/modules_golden.rs` bu dizindeki her modül klasörünü yükler. Kaynak:
ileri modüller tasarım belgesi §13 (dört katmanlı test stratejisinin ilk katmanı).

- Girdi sentetik konumlardır: dokuz grahanın sidereal boylamı ve (varsa) lagnanın sidereal
  boylamı. Ephemeris gerekmez; rasi çerçevesi sidereal sayılır.
- Beklenen değer **klasik kuraldan elle türetilir** ve `derivation` alanında adım adım yazılır.
  Başka bir yazılımın çıktısı buraya girmez; `source` yalnızca `hand` olabilir.
- Bir örnek motorla uyuşmazsa önce kural metni yeniden okunur. Beklenen değer motor çıktısına
  bakarak düzeltilmez.
- `derivation`, örneği yazan dışında bir gözden geçirmede kuraldan yeniden hesaplanır.
- Bilinmeyen alan reddedilir. Dosya adı `id` ile aynıdır. Modül başına en az örnek sayısı test
  dosyasında sabittir (`MIN_*`); örnek silmek testi düşürür.

## Şema

```json
{
  "id": "dosya-adiyla-ayni",
  "source": "hand",
  "rule_ref": "genel gönderme, ör. BPHS, bakışlar bölümü (alıntı yapılmaz)",
  "derivation": ["adım 1", "adım 2"],
  "input": {
    "lagna_lon": 15.0,
    "grahas": { "Sun": 0.0, "Moon": 0.0, "Mars": 0.0, "Mercury": 0.0, "Jupiter": 0.0,
                "Venus": 0.0, "Saturn": 0.0, "Rahu": 0.0, "Ketu": 0.0 }
  },
  "expected": { "...": "modüle göre" }
}
```

`lagna_lon: null` doğum saati bilinmeyen haritadır: lagnaya bağlı her beklenen değer `null` olur.

Shadbala örnekleri girdiye iki alan daha ekler: `astro` (saf hesabın astronomik girdisi:
doğum anı, gün doğumu, batımı ve sonraki gün doğumu gün kesri olarak; MC'nin sidereal boylamı;
yedi grahanın tropikal boylamı; ortalama boylamlar; doğum gününün ve iki güneş girişinin
varası) ve isteğe bağlı `lats` (ekliptik enlemler; yazılmayan graha 0°'dir). Diğer modüllerde
bu alanlar yazılmaz.

Ayara bağlı modüller (Jaimini, chara dasha) girdiye `advanced` bloğunu ekler:
`"advanced": {"karaka_scheme": "Eight", "jaimini_co_lords": true}`. Diğer modüllerde bu alan
yazılmaz. Chara dasha örneklerinde doğum anı ve yıl uzunluğu girdide yoktur: test sabit bir
doğum anı ve 365,25 günlük yıl kullanır, tarihleri el yıllarının birikimli toplamından kurar.

## Modüller

| Klasör | `expected` | En az |
|---|---|---|
| `foundation` | `waxing`, `nature` (dokuz graha), `kuja_dosha`, `house_lords` (12), `houses`, `houses_owned` | 6 |
| `drishti` | `sign_aspects` (on üç tam bakışın tamamı, tablo sırasıyla), `sphuta` (en az on değer: `from`, `to`, `angle`, `value`) | 4 |
| `jaimini` | `karakas` (rol sırasında: `role`, `graha`, `effective_deg`, `tie`), `karakamsha` (`atmakaraka`, `sign`, dokuz grahanın `houses_in_d1` ve `houses_in_d9` değeri), `co_lords` (Akrep ve Kova: `lord`, belirleyici ölçüt `step`), `arudhas` (on iki pada: `house`, `sign`, `lord`, `exception`; saat bilinmiyorsa `null`), `argala` (en az iki referans burç: dört çiftin iki graha listesi ve durumu, `third_house_malefic_argala`) | 8 |
| `chara_dasha` | `forward`, `order` (dasha sırası, lagnadan), `years` (ilk çevrim, `order` sırasında), `second_cycle` (ikinci çevrimde üretilen dashalar: `sign`, `years`), `sub_periods` (ilk iki dashanın alt dönem sırası); saat bilinmiyorsa `expected` `null` | 7 |
| `shadbala` | `grahas` (yedi graha: sthana balanın beş kalemi ve `sthana`, `dig`, zaman gücünün sekiz kalemi ve `temporal`, `cheshta`, `naisargika`, `drik`, `total`, `rank`, `war`), `time_lords`, `bhavas` (on iki bhava: `house`, `lord`, `lord_bala`, `dig`, `drishti`, `total`, `rank`); saat bilinmiyorsa `expected` `null` | 4 |
| `yogas` | `hits` (raporun bütün kayıtları, katalog sırasıyla: `id`, `grahas`, `houses`, `relations`, `conditions`), `absent` (bu örneğin "oluşmayan durum" olarak gösterdiği kurallar), `cancelled` (iptal örnekleri), `evaluated`, `skipped_time_unknown` | 15 |
| `kuta` | `scores` (sekiz kuta, tablo sırasıyla: `kuta`, `score`, `groom_class`, `bride_class`), `total`, `bhakoot_exception`, `nadi_exception`, `kuja_dosha` (`[damat rolü, gelin rolü]`), `overlay` (`groom` ve `bride`: dokuzar satır `[diğer tarafın lagnasından ev ya da null, Ay'ından ev]`), `approximate` | 8 |
| `muhurta` | `eighth_min`, `rahu`, `yamaganda`, `gulika` (`segment`, `from_min`, `to_min`), `abhijit` (`from_min`, `to_min`), `abhijit_weekday_exception`, `hora_min`, `hora_lords` (24), `tithi_group`, `nakshatra_nature`, `tara` (`number`, `favourable`), `chandra` (`house`, `favourable`) | 7 |
| `prashna` | `lagna` (`sign`, `deg_in_sign`, `kind`, `rising`, `lord`, dört `kendras`; lagna yoksa `null`), `focus` (`house`, `sign`, `lord`, `same_graha`, `links`, iki ev sayısı, `occupants`; odak evi ya da lagna yoksa `null`), `moon` (`sign`, `house`, `nakshatra`, `pada`, `tithi`, `paksha`, `aspected_by`) | 14 |
| `avastha` (alt klasörler: `lajjitadi`, `shayanadi`) | `lajjitadi/`: `baladi`, `jagradadi`, `lajjitadi` (yedi graha; durum ve kuralı sağlayan grahalar), `absent`; `shayanadi/`: `basis` (`birth_nakshatra`, `ghatis`, `lagna_sign_number`), `grahas` (yedi graha: `state`, `nakshatra`, `navamsa`, `total`); Shayanadi hesaplanmıyorsa `expected` `null` | 7 + 6 |
| `varsha` (alt klasörler: `muntha`, `mudda`) | `muntha/`: `sign`, `lord`, `natal_house`, `annual_house`, `lagna_sign`, `lagna_lord`, `natal_lagna_sign`, `natal_lagna_lord`; `mudda/`: `birth_nakshatra`, `remainder`, `first_lord`, `periods` (dokuz dönem: lord ve bitiş günü), `first_sub_periods` (ilk dönemin dokuz alt dönemi ya da `null`) | 5 + 9 |
| `varsha` (Plan 28 alt klasörleri: `panchavargiya`, `year_lord`, `saham`) | `panchavargiya/`: `kshetra`, `hadda`, `drekkana`, `navamsha` (her biri `lord`, `standing`, `points`), `uccha`, `total`, `bala`; `year_lord/`: `day`, `holders` (beş görevin grahası), `candidates` (`graha`, `offices`, `bala`, `lagna_house`, `lagna_aspect`), `lord`, `rule`; `saham/`: `day`, `sahams` (on iki satır: `id`, `swapped`, `shifted`, `lon`, `sign`, `lord`, `house`) | 8 + 5 + 4 |

Shadbala örnekleri çalışma kâğıdıdır (tasarım belgesi §7 "Test"): `shadbala/WORKSHEET.md` her
kalemin aritmetiğini adım adım yazar, JSON dosyaları aynı girdiyi ve sonuçları taşır. Tolerans
0,01 virupadır. Kâğıdı, motoru yazan dışında bir gözden geçiren kuraldan yeniden hesaplar ve
kâğıdın başındaki tabloya adını yazar.

Yoga örnekleri (tasarım belgesi §8 "Test") raporun tamamını yazar: her örnekte katalogdaki 41
kuralın hepsi `derivation`'da sırayla değerlendirilir. `absent`, o örneğin "oluşmayan durum"
olarak gösterdiği kuralları sayar; `cancelled`, temel koşulu sağlandığı hâlde iptal kuralıyla
oluşmayan Kemadruma ve Shakata'yı, bir de düşüş burcunda olup hiçbir koşulu sağlanmayan grahayı
(Neecha bhanga kaydı yok) gösterir. Ayrı bir test her kuralın en az bir örnekte oluştuğunu, en
az bir örnekte `absent` sayıldığını ve üç iptal durumunun bulunduğunu sabitler. `lagna_lon: null`
örneklerinde lagna isteyen 17 kural değerlendirilmez ve `houses` boştur. Tasarım belgesinin açık
bıraktığı yerlerdeki okuma kuralları ve bağımsız gözden geçirmenin kaydı `yogas/REVIEW.md`'dedir.

Uyum örnekleri (tasarım belgesi §9 "Test") iki harita taşır: üst düzeydeki `lagna_lon` ve
`grahas` damat rolünün haritasıdır, girdideki `bride` bloğu (aynı iki alan) gelin rolünün
haritasıdır; diğer modüllerde `bride` yazılmaz. Her örnek raporun tamamını yazar ve toplamı
`derivation`'da adım adım kurar. Ayrı bir test her kutanın en çok ve en düşük puanının, iki
istisnanın (var ve yok), vashyanın bölünen iki burcunun dört yarısının ve doğum saati bilinmeyen
haritanın iki rolde de örneklerde bulunduğunu sabitler. Okuma kuralları, motorun üç puan tablosu,
tabloların basılı kaynaklarla karşılaştırma kaydı ve bağımsız gözden geçirmenin kaydı
`kuta/REVIEW.md`'dedir.

Muhurta örnekleri (tasarım belgesi §10 "Test") konum ve graha taşımaz: girdileri sentetik bir
gündür. `input.day` gün doğumunu, gün batımını ve sonraki gün doğumunu dakika olarak (aynı gece
yarısından) ve varayı; `input.tithi` günün tithisini (1–30); `input.moon` günün Ay'ını;
`input.natal` doğum Ay'ını (ikisi de `nakshatra` ve `sign`) verir. Diğer modüllerin `lagna_lon` ve
`grahas` alanları bu örneklerde yazılmaz. Beklenen saatler de dakikadır. Ayrı bir test örneklerin
yedi varanın her birini, beş tithi grubunu, yedi nakshatra doğasını, elverişli ve elverişsiz tara
ile chandra balayı, Çarşamba istisnasını ve 59, 60 ve 61 dakikalık horaları kapsadığını, ve
tasarım belgesinin örneğinin (06:00–18:00 Pazartesi) aralarında bulunduğunu sabitler. Okuma
kuralları, motorun tabloları, sahibin onayını bekleyen varyant noktaları ve bağımsız gözden
geçirmenin kaydı `muhurta/REVIEW.md`'dedir.

Prashna örnekleri (tasarım belgesi §11 "Test") girdiye üç alan ekler ve `advanced` taşımaz:
`number` (sayı prashnası: lagna sayıdan türetilir; o zaman `lagna_lon` `null` yazılır),
`focus_house` (astrologun seçtiği ev; `null` olabilir) ve `retrograde` (hızı eksi sayılan
grahalar). `lord` nesnesi `graha`, `sign`, `house`, `dignity`, `retrograde` ve `combust` taşır
(yanma v1'in varsayılan orblarıyladır); kendra ve odak evi listeleri `[graha, sınıf]` çiftleridir.
Ayrı bir test örneklerin beş sayıyı (1, 9, 10, 54, 108), on iki lagna burcunu, lord ilişkisinin
beş bağını, "hiçbiri"ni ve aynı grahayı, odak evi seçilmemiş ve lagnasız haritayı, retro ve yanık
lordu ve iki pakshayı kapsadığını sabitler. Okuma kuralları, motorun tabloları, sahibin onayını
bekleyen varyant noktaları ve bağımsız gözden geçirmenin kaydı `prashna/REVIEW.md`'dedir.

Avastha örnekleri (yol haritası §4.4, Plan 24) ayrı bir test dosyasıyla yüklenir
(`crates/jyotish-core/tests/avastha_golden.rs`) ve iki alt klasörde durur. `lajjitadi/` örnekleri
ortak girdiyi (`lagna_lon`, `grahas`) kullanır; `shayanadi/` örnekleri girdiye
`minutes_since_sunrise` ekler (gün doğumundan doğuma geçen dakika; `null` o gün gün doğumu olmayan
yerdir). Ayrı testler altı Lajjitadi durumunun her birinin en az bir örnekte oluştuğunu ve en az
birinde "oluşmayan" olarak gösterildiğini, beş Baladi basamağının tek ve çift burçta, on iki
Shayanadi durumunun ve artanın sıfır olduğu durumun örneklerde bulunduğunu sabitler. Okuma
kuralları, motorun tabloları, sahibin onayını bekleyen varyant noktaları ve gözden geçirme kaydı
`avastha/REVIEW.md`'dedir.

Varshaphala örnekleri (yol haritası §4.14, Plan 27) ayrı bir test dosyasıyla yüklenir
(`crates/jyotish-core/tests/varsha_golden.rs`) ve iki alt klasörde durur; ortak girdiyi
kullanmazlar. `muntha/` örneklerinin girdisi iki lagna boylamı ve tamamlanan yıldır
(`natal_lagna_lon`, `annual_lagna_lon`, `age`); `mudda/` örneklerinin girdisi Ay'ın sidereal
boylamı, tamamlanan yıl ve yılın gün olarak uzunluğudur (`moon_lon`, `age`, `year_days`) ve
bitişler yılın başından gün sayısıdır. Ayrı bir test dokuz lordun her birinin bir örnekte yılı
açtığını, dokuz artan değerinin hepsinin, toplamın eksiye düştüğü durumun, 360 günlük ve dönüşten
dönüşe yılın, alt dönemlerin, doğum yılının, tam on iki yılın ve Balık'tan Koç'a dönen sayımın
örneklerde bulunduğunu sabitler. Dönüş anının örneği yoktur: gerçek motorla
`app/src-tauri/tests/varsha.rs`'te denetlenir. Okuma kuralları, tablolar, sahibin onayını bekleyen
varyant noktaları ve gözden geçirme kaydı `varsha/REVIEW.md`'dedir.

Varshaphala II örnekleri (yol haritası §4.14, Plan 28) de ayrı bir test dosyasıyla yüklenir
(`crates/jyotish-core/tests/tajika_golden.rs`) ve `varsha/` altında üç alt klasörde durur.
Girdiler sidereal sayılan boylamlardır: `panchavargiya/` yedi grahayı ve puanı sorulan grahayı
(`lons`, `graha`), `year_lord/` iki lagnayı, tamamlanan yılı ve yedi grahayı (`natal_lagna_lon`,
`annual_lagna_lon`, `age`, `lons`), `saham/` yıl lagnasını ve yedi grahayı (`lagna_lon`, `lons`)
alır. İki ayrı test dört durumun (kendi dilimi, dost, nötr, düşman), derin yücelmenin ve derin
düşüşün, gündüz ve gece yılının, lagnaya bakmayan güçlü adayın, muntha lorduna düşen seçimin, gece
biçiminin ve 30° kuralının iki yönünün örneklerde bulunduğunu sabitler. Eşitlik kuralları gerçek
konumlarla kurulamaz ve `year_lord.rs`'in birim testlerindedir. Gerçek motorla çapraz denetim
`app/src-tauri/tests/tajika.rs`'tedir. Tabloların her hücresi ve sahibin onayını bekleyen noktalar
`varsha/REVIEW.md`'nin Plan 28 bölümündedir.

Doğum anı ekleri (yol haritası §4.1–§4.3, Plan 23) ile bhava tablosu ve Sudarshana chakra
(§4.5–§4.6, Plan 25) bu dizinde JSON örneği taşımaz: `natal_extras/` ve `bhava/` klasörlerinde
yalnızca `REVIEW.md` vardır ve hiçbir test bu iki klasörü yüklemez. El örnekleri modüllerin birim
testleridir (`crates/jyotish-core/src/natal_extras/` ve `crates/jyotish-core/src/bhava/`
içindeki `mod tests`); her beklenen değerin türetmesi testin yorumunda adım adım yazılıdır.
Gerçek motorla çapraz denetim `app/src-tauri/tests/natal_extras.rs` ve
`app/src-tauri/tests/bhava.rs` dosyalarındadır. Okuma kuralları, bellekten yazılan tablolar,
sahibin onayını bekleyen noktalar, denetim maddeleri ve gözden geçirme kaydı
`natal_extras/REVIEW.md` ve `bhava/REVIEW.md`'dedir.

Geçiş araçları (yol haritası §4.7–§4.10, Plan 26) da bu dizinde JSON örneği taşımaz:
`transit_tools/` klasöründe yalnızca `REVIEW.md` vardır ve hiçbir test bu klasörü yüklemez. El
örnekleri birim testleridir (`crates/jyotish-core/src/transit_tools/` ve
`app/src-tauri/src/transit_tools_commands/step.rs` içindeki `mod tests`). Gerçek motorla çapraz
denetim `app/src-tauri/tests/sankranti.rs` ve `app/src-tauri/tests/ephemeris_table.rs`
dosyalarındadır; bu iki test arayüz fikstürlerini de üretir
(`app/ui/test/fixtures/sankranti.json`, `ephemeris.json`). Okuma kuralları, sahibin onayını
bekleyen seçimler ve denetim maddeleri `transit_tools/REVIEW.md`'dedir.

Transit takvimi (yol haritası §4.11, Plan 29) de bu dizinde JSON örneği taşımaz: `calendar/`
klasöründe yalnızca `REVIEW.md` vardır ve hiçbir test bu klasörü yüklemez. El örnekleri modülün
birim testleridir (`crates/jyotish-core/src/calendar/` içindeki `mod tests`, sahte gökyüzüyle);
gerçek motorla çapraz denetim (gün panchangı ve olay aramasıyla) `app/src-tauri/tests/calendar.rs`
dosyasındadır. Okuma kuralları (gün tanımı, gün doğumu olmayan gün, olayın günü), sahibin kararını
bekleyen noktalar, denetim maddeleri ve gözden geçirme kaydı `calendar/REVIEW.md`'dedir.

Sarvatobhadra chakra (yol haritası §4.15, Plan 31) da bu dizinde JSON örneği taşımaz:
`sarvatobhadra/` klasöründe yalnızca `REVIEW.md` vardır ve hiçbir test bu klasörü yüklemez. El
örnekleri modülün birim testleridir (`crates/jyotish-core/src/sarvatobhadra/` içindeki
`mod tests`, sahte gökyüzüyle); gerçek motorla çapraz denetim
`app/src-tauri/tests/sarvatobhadra.rs` dosyasındadır ve bu test arayüz fikstürünü de üretir
(`app/ui/test/fixtures/sarvatobhadra.json`). Izgaranın 81 hücresi, 28'li bölümün sınırları ve
28 × 3 vedha hedefi basılı kaynakla denetlenmemiş tablolardır: her biri ikinci bir yazımla
(kuşak kuralı, köşegen yürüyüşü) karşılaştırılır, hücre hücre `sarvatobhadra/REVIEW.md`'de
listelenir ve sahip basılı kaynakla onaylayana dek panel "doğrulanmamış tablo" notunu taşır. Okuma kuralları,
sahibin kararını bekleyen noktalar, denetim maddeleri ve gözden geçirme kaydı da oradadır.

Plan 30'da `eclipses/` ve `mundane/` için JSON test örneği yoktur; bu dizinler yüklenmez ve
yalnızca `REVIEW.md` içerir. Tutulmalar `crates/jyotish-core/src/eclipse/` birim testlerinde,
`crates/ephemeris/tests/eclipses.rs` ve `app/src-tauri/tests/eclipses.rs` dosyalarında;
mundane haritalar `app/src-tauri/tests/mundane.rs` dosyasında sınanır. Arayüz ve tarayıcı
testlerinin (`app/ui/`, `app/e2e/`) adları iki gözden geçirme kaydındadır.

Sonraki alt projeler kendi klasörünü ve `expected` yapısını ekler.
