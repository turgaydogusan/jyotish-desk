# Tutulmalar: okuma kuralları, sahibin kararları ve gözden geçirme kaydı

Kaynak: yol haritası (`docs/superpowers/specs/2026-11-27-eksikler-yol-haritasi.md`) §4.12,
§5 (Plan 30), §8 (geriye uyum) ve Y3–Y5. Bu dizinde yalnızca gözden geçirme kaydı vardır; JSON
örneği yoktur ve testler bu dizini yüklemez. Bellekten yazılmış klasik tablo yoktur; arayüzde
“doğrulanmamış tablo” işareti gerekmez.

Bağlama ve ephemeris arayüzü `crates/ephemeris/src/{ffi,lib,swiss,types}.rs` içindedir. Okuma
kuralları `crates/jyotish-core/src/eclipse/{events,facts,local,natal}.rs` içinde, sahte gökyüzü
`crates/jyotish-core/src/fake.rs` içindedir. Olay aramasına ekleme
`app/src-tauri/src/{eclipse_view,search_commands}.rs`, gösterim
`app/ui/panels/{EventSearchPanel,EclipseFacts}.tsx` içindedir. Çekirdek birim testlerinin
yanında ephemeris doğrulaması `crates/ephemeris/tests/eclipses.rs`, gerçek motorla komut
denetimi `app/src-tauri/tests/eclipses.rs`, arayüz ve tarayıcı denetimleri aşağıdadır.

## Okuma kuralları ve sınırlar

1. **Olayın anı.** Girilen tarihlerin aralığı, seçilen yerde ilk günün başlangıcından son
   günü izleyen günün başlangıcına uzanır. Başlangıç dahil, son sınır hariçtir. Yerel 00:00 çözülemezse
   yerel öğle anından 12 saat çıkarılır (`day_start_jd`). Bu sınır günün ilk geçerli anı olmayabilir;
   sınıra yakın bir tutulma, yerel tarihine göre beklenenin aksine listeye girebilir ya da
   listeden düşebilir. `eclipse.swe_v1`, tutulmayı yerden bağımsız en büyük evre anıyla listeler.
   Satır, transit düğmesinin erişilebilir adı ve harita seçicisi bu anın aynı duvar dakikasını
   gösterir. Saat dilimi ya da kesirli yerel ortalama saat o anda uygulanır; görünürlük
   bilinmese de küresel en büyük evrenin dakikası gösterilir.
   Güneş tutulması tam, halka biçimli, halka-tam veya parçalı; Ay tutulması tam, parçalı
   veya yarı gölge olabilir.
   İki tür de isteğe bağlıdır, graha seçimi istemez ve önceki varsayılan seçimi değiştirmez.
   Ephemeris, sonraki adayın ilk bakışı desteklenen aralığın dışındaysa aramanın bittiğini
   bildirir. Hesap hataları aralık sonuna yakınken de hata olarak döner.
2. **Konumlar.** Güneş ve Ay en büyük evrede okunur: burç açık haritanın rasi çerçevesini
   izler, nakshatra her zaman sidereal boylamdandır. Tutulma olguları satırla tür ve an
   üzerinden eşleşir; olgular eksikse temel satır kalır. Yedek efemeris konumu uyarıyla yazılır.
3. **Yerel görünürlük.** Bir tutulmanın küresel anı ve konumları yere bağlı değildir;
   görünürlük, yerel en büyük evre ve büyüklük seçilen arama yerinden okunur. Güneş
   tutulmasında örtülen Güneş çapı kesri 4 dakikalık adımlarla ve küresel en büyük evrede
   ölçülür; en iyi örneğin çevresi 15 saniyelik adımlarla taranır. Ufuk altı sayılmaz;
   4 dakikadan kısa bir değme kaçabilir. Çok küçük parçalı bir tutulmada temas anları
   hesaplanmadıysa küresel olgular durur, yerel görünürlük bilinmiyor olarak gösterilir.
   Ay tutulmasında küresel en büyük evre ve yarı
   gölge boyunca 10 dakikalık adımlar denenir. Ay ufkun üzerindeyse küresel en büyük evreye
   en yakın görünür örnek yerel en büyük evre olur; yalnız yarı gölge görünürse tam gölge
   büyüklüğü yazılmaz. Yerel en büyük evrenin dakikası, o anın saat dilimi ya da kesirli
   yerel ortalama saatiyle bulunur. Küresel en büyük evreyle gerçek yerel takvim günleri
   farklıysa tarih de yazılır. Sonuç hava koşullarını ya da yerel engelleri hesaba katmaz.
4. **Doğum grahalarına yakınlık.** Doğum verisi varsa en kısa sidereal boylam ayrılığı
   kullanılır: **3° dahil**. Güneş tutulmasında kavuşum ekseni Güneş'in boylamıyla temsil
   edilir; Ay ayrı bir uç, karşı yön de temas sayılmaz. Ay tutulmasında Güneş ve Ay
   uçlarından grahaya daha yakın olanı esas alınır. 0°/360° geçişi dikkate alınır.
   Doğum boylamları yerine graha, uç ve ayrılık döner; doğum verisi yoksa liste boştur.
5. **Kapsam.** Bunlar gök olgularıdır; yorum, etki sıralaması ve törensel süre yoktur.
   Olgular haritaya eklenmez ve kendiliğinden saklanmaz. Olayı ayrı bir harita olarak açma
   ve kaydetme akışı [`mundane/REVIEW.md`](../mundane/REVIEW.md) belgesindedir.

## Denetim maddeleri

Otomatik denetim, sahibin seçimlerini veya gerçek uygulama denetimini onaylamaz.

- [x] **[otomatik]** Yayımlanmış örneklerde tutulma türleri ve en büyük evre anları, yıllık
  listelerde tarih ve tür uyuşur. (`crates/ephemeris/tests/eclipses.rs`:
  `solar_eclipse_maxima_match_the_published_instants`,
  `lunar_eclipse_maxima_match_the_published_instants`, `the_eclipses_of_a_year_are_those_of_the_almanac`)
- [x] **[otomatik]** Doğrudan motor çağrıları geçersiz an ve koordinatları C'ye geçmeden
  reddeder, arama başlangıç payını kabul eder ve desteklenen aralığın bitişini hesap
  hatasından ayırır. (`crates/ephemeris/tests/eclipses.rs`: `direct_eclipse_*`,
  `the_swiss_search_reports_exhaustion_at_the_upper_edge`;
  `crates/jyotish-core/src/eclipse/facts.rs`: `calculation_failures_propagate_even_within_the_final_400_days`)
- [x] **[otomatik]** Doğrulanmış kaynaklardan yenileme, derlenen tutulma araması simgesini
  ve depodaki kaynaklarla eşitliği korur. CI işi yalnızca vendor girdileri değiştiğinde
  çalışır. (`scripts/check-vendor-swisseph.sh`)
- [x] **[otomatik]** Güneş tutulması tümüyle görünürken ya da ufukta kesilirken yerel en büyük evre
  bulunur. Güneş tutulma boyunca ufkun altındaysa görünürlük yoktur. Ay tutulmasında
  Ay'ın ufkun üzerinde oluşu aranır. (`crates/jyotish-core/src/eclipse/local.rs`:
  `a_solar_eclipse_seen_whole_peaks_at_its_maximum`,
  `a_solar_eclipse_cut_by_the_horizon_peaks_where_the_sun_rises`,
  `a_solar_eclipse_below_the_horizon_or_off_the_path_is_not_seen`,
  `a_lunar_eclipse_is_seen_while_the_moon_is_up`)
- [x] **[otomatik]** 5 Ocak 1935 parçalı güneş tutulmasının temasları bilinmese de türü,
  en büyük evresi, duvar dakikası ve çevresindeki diğer olay satırları listelenir. Yerel bakış yapılmaz.
  (`crates/ephemeris/tests/eclipses.rs`: `a_grazing_solar_eclipse_has_a_maximum_without_contacts`;
  `crates/jyotish-core/src/eclipse/local.rs`: `missing_contacts_leave_local_visibility_unknown_without_sampling`;
  `app/src-tauri/tests/eclipses.rs`: `a_grazing_solar_eclipse_does_not_drop_the_other_event_rows`)
- [x] **[otomatik]** Güneş'in kavuşum ucu, Ay tutulmasının iki ucu, 3° sınırının dahil olması ve
  0°/360° geçişi doğru ayrılığı verir. (`crates/jyotish-core/src/eclipse/natal.rs`:
  `a_solar_eclipse_touches_the_grahas_near_the_sun`,
  `a_lunar_eclipse_touches_the_grahas_near_either_end`,
  `the_separation_wraps_around_the_start_of_the_zodiac`)
- [x] **[otomatik]** Türü ve anı verilen olaylar sırayla gelir; arama satırı en büyük evre anını
  ve Ay'ın konumunu taşır; yedek konum düşük hassasiyet olarak işaretlenir.
  (`crates/jyotish-core/src/eclipse/facts.rs`: `eclipses_come_in_time_order_with_their_type_and_instants`,
  `a_fallback_position_marks_the_eclipse_as_low_precision`;
  `crates/jyotish-core/src/eclipse/events.rs`: `an_eclipse_is_an_event_at_its_maximum_with_the_place_of_the_moon`)
- [x] **[otomatik]** Önceki olay türlerinin adları ve sırası değişmez; eski aramalar ve panel
  seçimi hâlâ okunur. (`crates/jyotish-core/src/search/compat.rs`:
  `the_earlier_kind_names_and_their_order_are_unchanged`,
  `an_event_search_written_before_the_eclipse_kinds_still_loads`,
  `a_saved_chart_search_written_before_the_eclipse_kinds_still_loads`;
  `app/ui/panels/EventSearchCompat.test.ts`: `panel settings written before the eclipse kinds load unchanged`)
- [x] **[otomatik]** Gerçek motorla 2024'ün dört olayı satırlarla eşleşir; İstanbul ve Dallas
  görünürlüğü, açık harita yokken boş temas listesi ve Dallas örneğinin doğum yakınlığı sınanır.
  (`app/src-tauri/tests/eclipses.rs`: `eclipse_rows_run_on_the_engine_thread_with_their_facts`)
- [x] **[otomatik]** Yerel en büyük evrede saat dilimi geçişi ve takvim günü, gerçek Ay
  tutulmasının iki en büyük evresinde de kesirli yerel ortalama saat sınanır. (`app/src-tauri/src/eclipse_view.rs`:
  `the_local_maximum_uses_its_own_offset_and_actual_local_date`; `app/src-tauri/tests/eclipses.rs`:
  `lunar_maxima_preserve_fractional_lmt_at_a_wall_minute_boundary`)
- [x] **[otomatik]** Satır türü, Güneş/Ay konumları, görünürlük, yerel en büyük evre ve doğum
  grahaları gösterilir; tutulma metinleri üç dilde vardır.
  (`app/ui/panels/EventSearchEclipses.test.tsx`: `an eclipse row names the type, places the Sun and the Moon and says whether it is seen`,
  `a visible solar eclipse gives the local maximum and the magnitude; natal grahas near it are listed`,
  `unknown local visibility keeps the eclipse type and is not reported as hidden`,
  `the row, transit button and chart chooser use the exact global minute (%s)`,
  `the local maximum uses its own wall minute and date at %s`,
  `the eclipse texts exist in the three languages`)
- [x] **[otomatik]** Taklit IPC ile tarayıcıda Güneş/Ay tutulması süzgeçleri seçilir ve olgular
  yalnızca uygun dört satırda gösterilir; Enter transit tarihini en büyük evre anına
  götürür, odak düğmede kalır.
  (`app/e2e/eclipse.desk.spec.ts`: `eclipses: the event search lists solar and lunar eclipses with their type, places, visibility and a row that moves the transit date`)
- **Fable kararı:** İnceleyenin NASA karşılaştırmaları bir yıllık liste denetimini karşılar.
  2024'teki dört tutulmanın en büyük evreleri 5 saniye içinde kaldı ve türleri eşleşti;
  basılı bir almanakla ek karşılaştırma isteğe bağlıdır.
- [ ] **[insan]** Sahibi, 3° dahil sidereal orbu ve Güneş için kavuşum ekseni, Ay için en yakın
  Güneş/Ay ucu seçimini onaylar veya istediği değişikliği kayda yazar.
- [ ] **[insan]** Sahibi gerçek uygulamada açık/koyu temada ve dar/geniş panelde satırdaki
  tür, Güneş/Ay konumları, görünürlük ve yakınlık notunun okunurluğunu ve görünümünü inceler.
- [ ] **[insan]** Sahibi gerçek uygulamada klavyeyle süzgeçleri, aramayı ve olay düğmelerini
  kullanır; satırla transit anı değişirken odağın nerede kaldığını denetler.
- [ ] **[insan]** Sahibi gerçek uygulamada VoiceOver ile satırların ve görünürlük ile yakınlık
  açıklamalarının sıra ve bağlamıyla duyurulduğunu denetler.

## Gözden geçirme kaydı

| Tarih | Gözden geçiren | Kapsam | Sonuç |
|---|---|---|---|
| | Sahibi | Yakınlık orbu ve eksen/uç seçimi | |
| 2026-12-07 | Fable | Fable kararı: NASA ile 2024 tutulmalarının karşılaştırması | Karşılandı: dört olayın en büyük evresi 5 saniye içinde, türleri eşleşti; basılı almanak isteğe bağlı. |
| | Sahibi | Gerçek uygulama: okunurluk, görünüm, klavye ve ekran okuyucu | |
