# Plan 30 — Tutulmalar ve mundane haritalar

- **Durum:** `trial-30` dalında teslim edilen uygulamanın kaydı.
- **Taban:** `698203a`; son uygulama ve REVIEW düzeltmesi `decdc89`. İlk denetim belgeleri `8ecce67`, önceki tarih ve görünürlük açıklaması `384f988`.
- **Spec:** [Eksikler yol haritası](../specs/2026-11-27-eksikler-yol-haritasi.md), §4.12, §4.13, §5 Plan 30 ve §8.
- **Teknoloji:** Rust, depodaki Swiss Ephemeris, Tauri/Specta, React/TypeScript, Vitest ve Playwright.

## Goal

Olay araması paneli (`EventSearchPanel`) açık harita gerektirir. Panel, seçilen tarih aralığında Güneş ve Ay tutulmalarını isteğe bağlı olarak listeler: türü, küresel en büyük evrenin arama yerindeki duvar dakikasını, Güneş ve Ay'ın burç ve nakshatrasını, yerel görünürlüğü ve varsa yerel en büyük evre ile büyüklüğü gösterir. Tutulmanın temas anları hesaplanamadığında satır korunur ve yerel görünürlük bilinmiyor olarak gösterilir. Tutulma seçiliyse panel açık haritanın doğum verisini kullanır ve tutulma eksenine yakın doğum grahalarını gösterir. Tutulma satırının tarih düğmesi transiti küresel en büyük evrenin kesin anına götürür.

Sankranti listesinden Güneş girişleri; Olay aramasından yeni ay, dolunay ve Güneş/Ay tutulmaları, kendi anlarında mundane harita olarak açılır. Varsayılan bulunulan yerdir; açık haritanın doğum yeri ve atlastan özel yer seçilebilir. Olay seçilmezse varsayılan yerle açılışta o yerin bugünkü yılına ait Mesha Sankrantisi gösterilir; yer değiştirilirse olay seçilmediği sürece yıl seçilen yere göre okunur. Panel olay adını, yeri, yerel tarih ve saati, D1 çizimini ve konum tablosunu gösterir. Açıkça kaydetme, gösterilen anı, yeri ve hesap ayarlarını aynı danışana bir `ChartKind::Event` olarak ekler; kaydı açmaz ve açık haritayı değiştirmez.

## Architecture

- **C → Rust:** `SwissEph`, C'ye geçmeden sonlu ve sınırlar içindeki UT JD'yi, gözlem çağrısında enlem/boylamı da doğrular. Küresel aramayı sabit boyutlu tamponlarla ve motor kilidi altında `jyotish_next_eclipse` adaptörüne iletir. Adaptör bir sonraki adayın ilk hesabı desteklenen ET üst sınırını aşınca ayrı bitiş durumu verir; tutulma aramasını uygulayan motorlarda yalnız bu durum `Ok(None)` olur, hesap hataları yayılır. Tutulma desteği olmayan motorların varsayılan `next_eclipse` yöntemi hata döndürür. Sıfır temas zamanları bilinmeyen uçlara çevrilir; küresel en büyük evre korunur. Sahte motor aynı `Ephemeris` arayüzünü uygular.
- **Çekirdek → Tauri → olay satırı:** `eclipses_between` küresel anı, türü ve Güneş/Ay konumlarını üretir; `eclipse_events` bunu `SkyEvent` satırlarına dönüştürür. Tauri `event_search`, her dilimde olayları ve `EventSearchView.eclipses` olgularını aynı motor işinde hesaplar, dilimler arasında motoru bırakır. Temas uçları eksikse örnekleme yapılmaz ve yerel durum bilinmiyor kalır. Tauri, `global_wall_minute` ile varsa `local_max` için her anın saat dilimini veya kesirli yerel ortalama saatini ayrı uygular. Arayüz tür ve tam `jd_ut` ile eşleştirir; küresel dakika satır, transit düğmesinin erişilebilir adı ve harita seçicisinde ortaktır, yerel dakika yalnız görünüm ayrıntısındadır. Olgu yoksa temel satır kalır. Açık harita koşulu panelindir; seçilen türler gerektirmiyorsa alt katmanda `natal` olmadan çağrı yapılabilir ve doğum yakınlığı listesi boş döner.
- **Olay satırı → mundane harita → kayıt:** `OpenAsChart`, kaynak UUID ile ilişkilendirilen oturum seçimini günceller ve `mundane` panelini açar. Seçici, önizleme ve kayıt durumu kaynak UUID ile ayrılır. `useMundaneChart` seçimi ve yeri hesap komutuna iletir. Rust seçili olayı yeniden aramaz; seçim yoksa `sankranti_moments` ile sidereal Koç girişini bulur; mevcut `compute_chart` motor iş parçacığında çalışır. Kayıt komutu kaynak `chart_id` ve `chart_uuid` çiftini, `Store::add_chart_with_settings` eklemesinde kullandığı aynı depo kilidi altında doğrular; uyuşmazlık `not_found` verir, başka danışana yazılmaz. Kırpılmış etiket, kanonik doğum/yeri/anı, `ChartKind::Event` ve güncel ayarlar aynıysa ilk eşleşen olay kaydı değiştirilmeden döner; bu kimliklerden biri değişirse yeni kayıt eklenir.
- **Gizlilik ve test verisi:** Arama yeri, an, saat dilimi, hesap ayarları ve doğum boylamları loglanmaz. Yeni girdi hataları değer yerine alan adı taşır; temas çıktısı doğum boylamı yerine graha, uç ve ayrılık verir. Arama olguları ve önizleme kalıcı değildir; açık kayıt isteği yerel depoyu kullanır. Testler yayımlanmış astronomi örnekleri, sahte motor, gerçek motorla test verisi, bellek içi depo ve tarayıcıda taklit IPC kullanır; gerçek danışan verisi kullanılmadı.

## Kararlar

- **D1 — Geriye uyum denetimi Task 3'te tür genişlemesiyle birlikte teslim edildi.** Gerekçe: §5 görev taslağıyla aynı sırada, tür değişikliği ve uyum kanıtı tek commit'te. Yol haritası farkı 1.
- **D2 — Küresel tutulma yöntemi `eclipse.swe_v1`; iki tür seçenek listesinin sonunda, varsayılan seçimin dışında.** Gerekçe: Eski adlar ve sıralama korunur; tutulma türleri graha seçimi istemez, ancak panel açık harita gerektirir.
- **D3 — Açıkça girilen günlerin aralığı `[ilk günün başlangıcı, son günü izleyen günün başlangıcı)` biçiminde.** Gerekçe: Yerel takvim günleri sabit 24 saat değildir; `day_start_jd`, 00:00 çözülemezse yerel öğleden 12 saat çıkarır.
- **D4 — Burç haritanın rasi çerçevesinde, nakshatra sidereal boylamda; ikisi küresel en büyük evrede okunur.** Gerekçe: Konum okuması harita kipiyle uyumludur; küresel an ve konumlar gözlem yerinden bağımsızdır.
- **D5 — Yerel görünüm, temas aralığı biliniyorsa sınırlı örneklemle hesaplanır.** Gerekçe: Tek tutulmanın bütçesi sınırlanır, bilinmeyen temas aralığı görünmezlik sayılmaz.
- **D6 — Doğum teması 3° dahil, en kısa sidereal yayla ölçülür.** Gerekçe: Güneş tutulmasında kavuşumu Güneş temsil eder; Ay tutulmasında karşıtlığın daha yakın Güneş/Ay ucu seçilir.
- **D7 — Olgular `SkyEvent`'e alan olarak eklenmez.** Gerekçe: Eski satır ve kayıt biçimi korunur, görünüm ayrıntıları aynı yanıttaki ayrı listeyle taşınır.
- **D8 — Mundane giriş kaynağı Sankranti listesidir; olay aramasındaki sıradan `SignIngress` satırları seçiciye girmez.** Gerekçe: Sidereal giriş, tropikal rasi kipindeki sıradan Güneş girişinden farklı olabilir.
- **D9 — Varsayılan bulunulan yer; alternatifler doğum yeri ve atlastan özel yer.** Gerekçe: Olay anı sabitken yerin lagna ve yerel saati nasıl değiştirdiği ayrı seçimle görülebilir.
- **D10 — Önizleme oturumluktur; açık kayıt anı, yeri ve ayarları birlikte yazar ve aynı kayıt kimliğini yeniden kullanır.** Gerekçe: Aynı olgular yeniden açılabilsin; tekrarlanan aynı kayıt ilk olay haritasını döndürsün; önizleme, açık harita veya veritabanı şeması değişmesin.
- **D11 — Task 7, ilk incelemede kesin saat ve kayıt durumu için üç ek düzeltme aldı.** Gerekçe: Dakika gösterimi, eşzamanlı kayıt veya yeniden kullanılan satır kimliği yanlış an ya da yanlış kayıt durumu üretmemeli. Yol haritası farkı 2.
- **D12 — Task 8'de var olan iki paketin yalnızca kilit sürümleri yükseltildi.** Gerekçe: Bağımlılık denetimi, bir güvenlik duyurusu ve geri çekilmiş bir sürüm yüzünden geçmiyordu. Yol haritası farkı 3.
- **D13 — Plan sonrası incelemede tutulma aramasının motor başlangıcı daha erkene alındı.** Gerekçe: Motorun atlama eşiğini aşmak, dışarıya verilen yarı açık aralığı değiştirmeden alt sınırdaki tutulmayı bulur. Yol haritası farkı 4.
- **D14 — Dalın son incelemesinde motor, zaman gösterimi, kaynak kimliği ve yenileme sözleşmeleri düzeltildi.** Gerekçe: Bilinmeyen görünüm, gerçek hesap hatası, kesin olay anı ve geçersiz kaynak isteği birbirine karışmamalı; motor adaptörü yenilemede korunmalı. Yol haritası farkı 5.

## Kapsam ve genel kurallar

- Güneş türleri tam, halka biçimli, halka-tam ve parçalı; Ay türleri tam, parçalı ve yarı gölge. Yerel Güneş görünümü örtülen çap kesrini 4 dk adımla ve küresel en büyük evrede okur; en iyi örneğin çevresi 15 sn adımla taranır. Ufuk altı sayılmaz; 4 dk'dan kısa değme kaçabilir. Ay için küresel en büyük evre ve yarı gölge boyunca 10 dk adımlar denenir; ufuk üstünde küresel en büyük evreye en yakın örnek seçilir, yalnız yarı gölge görülürse tam gölge büyüklüğü verilmez. Hava ve yerel engeller hesaba katılmaz. Yerel gece yarısının öğle eksi 12 saatle karşılandığı günlerde sınır ilk geçerli an olmayabilir; sınırdaki bir tutulmanın listeye girmesi veya listeden çıkması bundan etkilenebilir.
- Üç dil `tr/en/fr`; renk tek başına bilgi taşımaz. Satırın transit işlemi ile tablonun altındaki harita seçicisi ayrıdır. Mundane panel tabloda başlık ve satır/sütun kapsamı, kayıt durumunda `role="status"`, hatada `role="alert"` kullanır. Gerçek uygulama erişilebilirliği insan denetimine açıktır.
- Şema ve bağımlılık manifestleri değişmedi. Tek yeni görsel temel `mundane-light-visual-darwin.png`; önceki temeller güncellenmedi. REVIEW dizinleri yalnız denetim kaydıdır, yüklenen golden JSON içermez.
- `app/ui/bindings.ts` elle yazılmadı: `UPDATE_BINDINGS=1 cargo test -p jyotish-desk --test bindings` ile üretildi. `eclipses.json`, `UPDATE_FIXTURES=1 cargo test -p jyotish-desk --test eclipses` ile; `mundane.json` ve değişen ortak `delhi.json`, `UPDATE_FIXTURES=1 cargo test -p jyotish-desk --test ui_fixture` yoluyla üretildi. Üreteç testleri normal kipte sürümdeki dosyaları denetler.
- **Vendor yenilemesi:** `scripts/patches/swisseph-eclipse-search.patch` değiştirilen vendor ağacının dışında durur. `scripts/vendor-swisseph.sh`, `v2.10.03` etiketinin sabit commit'ini doğrular, yamayı uygular ve veri SHA-256 değerleri doğrulandıktan sonra dosyaları değiştirir. CI, yalnızca vendor girdileri değiştiğinde `scripts/check-vendor-swisseph.sh` betiğini çalıştırır; betik geçici dizinde yeniler, `swecl.c`'yi derler, `nm` ile `jyotish_next_eclipse` simgesinin tanımlandığını ve yenilenen vendor ağacının depodakiyle bayt düzeyinde aynı olduğunu denetler.
- Tarayıcı testleri taklit IPC ile özel `14330` portunda koştu. Tutulmalı isteklerde taklit, satırları istenen türlere göre, olguları dönen satırların türü ve kesin anına göre süzer; tutulma istenmeyen fikstür yolu değişmedi. Gerçek Tauri uygulaması, derlenmiş uygulama ve kullanıcı veritabanı açılmadı. Yerel port yapılandırması ve özel çalışma dosyaları izlenmedi.

## Teslim edilen arayüzler

| Katman | Arayüz ve sözleşme |
|---|---|
| Ephemeris | `Ephemeris::next_eclipse(after_jd_ut, kind) -> Result<Option<Eclipse>, EphError>` düşük düzeyli ileri aramadır. `SwissEph` ilk 0,0001 gün (8,64 sn) içindeki en büyük evreleri atlar; doğrudan çağıran bu eşiği hesaba katar. Tutulma aramasını uygulayan motorlarda `Ok(None)` doğrulanmış aralık bitişidir; desteklemeyen motorların varsayılan yöntemi ve hesap hataları `Err` olur. `Eclipse` içindeki `begin_jd_ut` ve `end_jd_ut` ayrı ayrı `Option<f64>` değerleridir; en büyük evre zorunludur. `Ephemeris::eclipse_sight(jd_ut, kind, geo_lat, geo_lon) -> Result<EclipseSight, EphError>` o andaki büyüklük ve yüksekliği verir. Katmanın türleri `EclipseKind`, `EclipseType`, `Eclipse`, `EclipseSight`. |
| Çekirdek | Kökten `eclipses_between`, motor aramasını 0,0002 gün öne alır ve yalnız `[from, to)` aralığındaki en büyük evreleri döndürür (Task 3, D13). `eclipse_local` dönüşü `Result<Option<EclipseLocal>, CoreError>`; eksik temas `None`, hesaplanmış görünmezlik `Some` içinde `visible: false` demektir. Diğer dışa aktarımlar: `natal_contacts`, `EclipseFacts`, `EclipseKind`, `EclipseType`, `LuminaryPlace`, `EclipseLocal`, `NatalContact`, `ECLIPSE_METHOD`, `ECLIPSE_NATAL_ORB_DEG`; `jyotish_core::eclipse::eclipse_events` düz olay satırlarını verir. |
| Olay araması | `SkyEventKind::SolarEclipse` / `LunarEclipse`. Rust IPC: `event_search(spec: EventSearchSpec, search_id: u32) -> Result<EventSearchView, CommandError>`. TypeScript: `eventSearch(spec: EventSearchSpec, searchId: number)` ve isteğe bağlı `options?: InvokeOptions`. `EclipseView[]`, `EventSearchView.eclipses` alanıdır; `SkyEvent` değişmedi. `EclipseView` her olgu için `global_wall_minute` taşır; `local` ve `local_max` yok olabilir. `EclipseLocalMaximum`, `wall_minute` ve küresel anın aynı yerdeki takvim gününe göre `different_date` taşır. `contacts`, doğum girdisi yoksa boş listedir. |
| Mundane | `mundane_chart(event, place, settings) -> MundaneView`, `save_mundane_chart(request) -> ChartRecord` (IPC sonuçları hata da taşıyabilir). `MundaneEvent` türü ve `jd_ut` anını; `MundaneView` olayı, `Chart`'ı ve `local_minute` gösterimini taşır. `SaveMundaneRequest`: kaynak `chart_id` ve `chart_uuid`, ayrıca `event`, `place`, `settings`, `label`. `MundaneKind`: `Sankranti`, `NewMoon`, `FullMoon`, `SolarEclipse`, `LunarEclipse`. |
| Arayüz | `api.mundaneChart`, `api.saveMundaneChart`, `OpenAsChart` / `MundaneOption`, `useMundaneEvent`, `useMundaneChart`. Yer ve çizim biçimi panel ayarıdır; oturumdaki olay seçimi `chartUuid` ile ilişkilidir. |

## Dosya yapısı

| Dizin | Asıl içerik |
|---|---|
| `crates/ephemeris/` | `src/ffi.rs`, `src/lib.rs`, `src/swiss.rs`, `src/types.rs`, `vendor/swisseph/swecl.c` (arama adaptörü); astronomi ve doğrudan çağrı denetimi `tests/eclipses.rs`. |
| `crates/jyotish-core/src/` | `eclipse/` (`mod.rs`, `facts.rs`, `events.rs`, `local.rs`, `natal.rs`), `fake.rs`, `search/events.rs`, `search/compat.rs`, kök dışa aktarımlar. |
| `app/src-tauri/` | `src/search_commands.rs`, `src/eclipse_view.rs`, `src/mundane_commands.rs`, `src/muhurta_commands.rs` (kesin an ve dilim yardımcıları), `src/lib.rs`; `tests/eclipses.rs`, `tests/mundane.rs`, `tests/bindings.rs`, `tests/ui_fixture.rs`. |
| `crates/atlas/src/`, `crates/store/src/` | Sırasıyla `moment.rs` (kesin duvar saati) ve `charts.rs` (mevcut şemada olay kaydı ve ayarları). |
| `app/ui/` | `panels/` (olay araması, tutulma ayrıntıları, Sankranti ve mundane paneli), `mundane/` (seçici, oturum deposu, stil), `modules/useMundane.ts`, `birth/BirthForm.tsx`, `layout/`, `i18n/`, `api.ts`, `bindings.ts`, `test/fixtures/`. |
| `app/e2e/` | `ipc.ts`, `eclipse.desk.spec.ts`, `mundane.desk.spec.ts`, `mundane.visual.spec.ts`; yeni görsel `mundane.visual.spec.ts-snapshots/mundane-light-visual-darwin.png`. |
| `tests/golden/modules/` | `eclipses/REVIEW.md`, `mundane/REVIEW.md` ve `README.md`. |
| `scripts/`, `.github/workflows/` | `vendor-swisseph.sh`, `patches/swisseph-eclipse-search.patch`, `check-vendor-swisseph.sh` ve bunu çağıran `.github/workflows/ci.yml`; kök `README.md` yenilemeyi açıklar. |

## Uygulama görevleri

### Task 1 — Ephemeris bağlaması ve sahte motor

**Gereksinim ve teslim:** İlk teslimde küresel aramaya iki Swiss çağrısı, tek an/yer gözlemine `swe_sol_eclipse_how` ve `swe_lun_eclipse_how` bağlandı. Son incelemede Rust araması `jyotish_next_eclipse` adaptörüne geçti; Swiss'in özgün giriş noktalarının davranışı değişmedi. İki Rust yöntemi de C'den önce girdiyi doğrular. Tutulma bilmeyen motorlar derlenir: varsayılan `next_eclipse` hata döndürür; `Ok(None)` yalnız tutulma aramasını uygulayan motorlarda tükenme sonucudur. `SwissEph` ve `FakeEph` iki tutulma yöntemini de uygular.\
**Dosyalar:** `crates/ephemeris/src/` bağlama ve tip dosyaları, `crates/ephemeris/tests/eclipses.rs`, `crates/jyotish-core/src/fake.rs`.\
**Arayüz:** `Ephemeris::next_eclipse`, `Ephemeris::eclipse_sight`; `Eclipse`, `EclipseSight` ve tür enum'ları.\
**Doğrulama:** İleri yürüyüş, gözlem sonucu ve varsayılan motor testlerine son incelemede `direct_eclipse_*`, `the_swiss_search_reports_exhaustion_at_the_upper_edge` ve `a_grazing_solar_eclipse_has_a_maximum_without_contacts` eklendi.\
**Commit:** `48499a9`.

### Task 2 — Yayımlanmış astronomi örnekleri

**Gereksinim ve teslim:** Yedi Güneş ve altı Ay tutulmasının türü ve küresel en büyük evre anı 30 sn toleransla; 2000 ve 2024 listeleri tarih ve türle; yerel görünüm bilinen yer örnekleriyle karşılaştırıldı.\
**Dosyalar:** `crates/ephemeris/tests/eclipses.rs`.\
**Arayüz:** Yeni API yok; Task 1'deki `next_eclipse` ve `eclipse_sight` gerçek motorla kullanılır.\
**Doğrulama:** `solar_eclipse_maxima_match_the_published_instants`, `lunar_eclipse_maxima_match_the_published_instants`, `the_eclipses_of_a_year_are_those_of_the_almanac` ve iki yerel görünüm testi.\
**Commit:** `1d2edc7`.

### Task 3 — Olay türleri ve geriye uyum

**Gereksinim ve teslim:** İki tutulma türü önceki dokuz türün sonuna eklendi. Önceki ad, sıra ve varsayılanlar değişmedi. Eski olay istekleri, eski `SkyEvent` satırı, düzenle saklanan panel seçimi ve `ChartQuery` tabanlı kayıtlı harita araması okunur; sonuncusu zaten olay türü taşımaz. Temel tutulma satırı küresel en büyük evreyi ve Ay konumunu taşır. Plan sonrası düzeltmede motor araması alt sınırdan `SEARCH_LEAD_DAYS = 0.0002` gün (17,28 sn) önce başlatıldı; bu süre motorun 0,0001 günlük ileri arama eşiğini aşar. Dışarıya verilen aralık filtresi `[from, to)` olarak kaldı.\
**Dosyalar:** `crates/jyotish-core/src/eclipse/`, `crates/jyotish-core/src/search/`, `app/ui/search/model.ts`, `app/ui/panels/EventSearchPanel.tsx`, `app/ui/panels/EventSearchCompat.test.ts`, üretilen bağlama ve ortak fikstür. Sınır düzeltmesi: `crates/jyotish-core/src/eclipse/facts.rs`, `crates/jyotish-core/src/fake.rs`.\
**Arayüz:** `SkyEventKind`, `EventSpec`, değişmeyen `SkyEvent`, `eclipses_between`, `eclipse_events`.\
**Doğrulama:** Uyum testleri eski ad, sıra, JSON ve panel seçimini; `the_lower_bound_is_included_despite_the_engine_search_skip` alt sınırın dahil, öncesinin hariç olduğunu denetler. Son incelemedeki `calculation_failures_propagate_even_within_the_final_400_days` gerçek hesap hatasının aralık sonuna yakınken de yayıldığını doğrular.\
**Commit:** `53628ec` (olay türleri ve uyum), `b2eeac5` (incelemede alt sınır düzeltmesi).

### Task 4 — Yerel görünüm ve doğum temasları

**Gereksinim ve teslim:** Temas aralığı biliniyorsa sınırlı örneklemle yerel görünüm, doğum verisi varsa 3° dahil doğum yakınlığı hesaplanır. Çıktıda arama koordinatları ve doğum boylamları değil, olgular ve ayrılık taşınır. Arama kesilirse son satır anından sonraki olgular elenir. Son incelemede eksik temaslar yerel durumu bilinmiyor bıraktı; yerel ve küresel dakika için her anın gerçek yerel saati ayrı çözülür.\
**Dosyalar:** `crates/jyotish-core/src/eclipse/local.rs`, `crates/jyotish-core/src/eclipse/natal.rs`, `app/src-tauri/src/eclipse_view.rs`, `app/src-tauri/src/search_commands.rs`, `app/src-tauri/tests/eclipses.rs`, `app/ui/test/fixtures/eclipses.json`.\
**Arayüz:** `eclipse_local` / `Option<EclipseLocal>`, `natal_contacts` / `NatalContact`, `ECLIPSE_NATAL_ORB_DEG`, `EventSearchView.eclipses` / `EclipseView`, `EclipseLocalMaximum`.\
**Doğrulama:** Çekirdek testleri ufuk, örneklem bütçesi ve doğum yakınlığını sınar. Gerçek motor testi, 2024'ün dört tutulma satırını ve İstanbul/Dallas görünümünü denetler ve arayüz fikstürünü üretir. Son inceleme denetimleri `missing_contacts_leave_local_visibility_unknown_without_sampling`, `a_grazing_solar_eclipse_does_not_drop_the_other_event_rows` ve `lunar_maxima_preserve_fractional_lmt_at_a_wall_minute_boundary`; saat dilimi geçişi ayrıca Tauri birim testindedir.\
**Commit:** `b689acb`.

### Task 5 — Tutulma satırları, üç dil ve tarayıcı akışı

**Gereksinim ve teslim:** Süzgeçler, tür, Güneş/Ay konumları, görünürlük, yerel en büyük evre, büyüklük, yakınlık ve düşük hassasiyet notu gösterilir. Son incelemede bilinmeyen görünüm, görünmezlikten ayrıldı. Satır, transit düğmesinin erişilebilir adı ve seçici `global_wall_minute` kullanır; yerel ayrıntı takvim günü farklıysa tarihi de gösterir. Düğme ve seçici olay anı olarak kesin JD'yi kullanır; temel satır eşleşen olgu yokken de çalışır.\
**Dosyalar:** `app/ui/panels/EventSearchPanel.tsx`, `app/ui/panels/EclipseFacts.tsx`, `app/ui/panels/eclipse.css`, `app/ui/panels/EventSearchEclipses.test.tsx`, `app/ui/i18n/`, `app/e2e/eclipse.desk.spec.ts`, `app/e2e/ipc.ts`.\
**Arayüz:** `eclipseOf`, `EclipseFactsList`, `EventSearchView.eclipses`, bağlamadaki `ECLIPSE_NATAL_ORB_DEG`.\
**Doğrulama:** Vitest görünüm, dil ve iki en büyük evrenin farklı dakika veya günlerde gösterimini; Playwright iki tutulma süzgecini, yalnız dört tutulma satırı döndüğünü, tür/görünüm eşleşmelerini, Enter ile küresel ana gitmeyi ve odağı denetler. Taklit IPC yalnız dönen satırla tür ve tam an bakımından eşleşen olguları taşır.\
**Commit:** `fc8395f`.

### Task 6 — Olayı mundane harita olarak açma

**Gereksinim ve teslim:** Beş olay türü seçicide açılır. Seçilen olayın anı yer değişince sabit kalır; olay seçilmemişse yeni yerin bugünkü yılına ait sidereal Mesha Sankrantisi yeniden hesaplanır. Bu varsayılan giriş desteklenen aralığın dışındaysa hata, motor kullanılmadan `moment` alanını gösterir. Yer yoksa istek gönderilmez; yeni hesap beklerken aynı kaynak UUID'nin önceki haritası görülebilir ve geç yanıt atılır. Kaynağın sayısal kimliği yeniden kullanılırsa önceki seçim, sonuç listesi, önizleme ve kayıt durumu yeni UUID'ye geçmez. Seçici, liste kimliği değiştiğinde ilk seçeneğe döner; aynı kimlikte seçimi korur. Panel bir kez eklenir, açılışta odak panele gider.\
**Dosyalar:** `app/src-tauri/src/mundane_commands.rs`, `app/src-tauri/tests/mundane.rs`, `app/ui/mundane/`, `app/ui/modules/useMundane.ts`, `app/ui/panels/` (Olay araması, Sankranti, `MundanePanel`), `app/ui/test/fixtures/mundane.json`.\
**Arayüz:** `mundane_chart`, `mundane_chart_blocking`, `MundaneKind`, `MundaneEvent`, `MundaneView`, `OpenAsChart`, `useMundaneEvent`, `useMundaneChart`.\
**Doğrulama:** `mundane_charts_open_at_the_event_moment` varsayılan girişi, seçili anları, yer değişince örnekte değişen lagnayı ve `moment` alanlı aralık hatasını; `invalid_range_stops_before_engine_call` hatanın motor kullanımından önce oluşmasını denetler. `OpenAsChartRows.test.tsx`, `OpenAsChart.test.tsx` ve `MundanePanel.test.tsx` kaynak satırlarını, tek paneli, yer seçimini ve eski yanıtı sınar; `a changed option list resets the selection before opening` ve `the selected index remains when the semantic option list is unchanged` liste kimliği davranışını kapsar.\
**Commit:** `4a4b2c2`.

### Task 7 — Olay haritasını kaydetme ve inceleme düzeltmeleri

**Gereksinim ve teslim:** Hazır an/yer/ayar aynı danışana `ChartKind::Event` olarak tek işlemde yazılır; yeniden hesap veya otomatik açma yoktur. Etiket yer adı içermez. Gösterilen kesirli saniyeler en fazla üç basamak olacak biçimde kırpılır ve sondaki sıfırlar kaldırılır; kayıt kesirli saniyenin tamamını ve yaz saati örtüşmesinin doğru tarafını korur. Düzenleyici, saat değiştirilmezse saklanan anı korur. Kaynak kimlik/UUID çifti eklemeyle aynı depo kilidi altında doğrulanır; başka haritaya verilen sayısal kimlik eski isteğin danışanını değiştiremez. Kırpılmış etiket, kanonik doğum/yeri/anı, `ChartKind::Event` ve güncel ayarlar eşleşirse ilk olay haritası değiştirilmeden döner. Etiket, ayar, yer veya JD değişikliği yeni kayıt oluşturur; silme sonrası kayıt yeni UUID ile oluşturulur ve natal harita eşleşme sayılmaz. Hesap sürerken eski önizleme kaydedilemez, hata yeniden denenebilir.\
**Dosyalar:** `app/src-tauri/src/mundane_commands.rs`, `app/src-tauri/tests/mundane.rs`, `crates/atlas/src/moment.rs`, `crates/store/src/charts.rs`, `app/ui/birth/BirthForm.tsx`, `app/ui/panels/MundanePanel.tsx`, `app/ui/i18n/`, `app/e2e/mundane.desk.spec.ts`, `app/e2e/mundane.visual.spec.ts`.\
**Arayüz:** `save_mundane_chart`, `save_mundane_chart_blocking`, `SaveMundaneRequest`, `api.saveMundaneChart`, `MundaneView.local_minute`, `atlas::moment::local_datetime_at`, `Store::add_chart_with_settings`, `ChartRecord.uuid`.\
**Doğrulama:** `saving_preserves_the_displayed_event_place_and_settings`, `BirthForm.test.tsx`, `BirthInfoPanel.test.tsx` içindeki kesirli saniye örnekleri ve `MundanePanel.test.tsx` kesin saati, gösterim hassasiyetini, hata/yeniden deneme akışını ve kayıt durumunu sınar. B5 kapsamı `repeated_event_save_reuses_the_record_and_distinguishes_changed_inputs`, `a_deleted_event_save_is_created_again`, `a_natal_chart_with_identical_birth_is_not_reused` ve `repeated_chicago_overlap_save_leaves_one_event_chart` testleriyle kayıt kimliğini, ayrışan girdileri, silme sonrasını, natal ayrımını ve örtüşme anını doğrular. `a_queued_save_cannot_write_to_a_replacement_charts_client`, tekrar verilen kaynak kimliğinin yanlış danışana yazmadığını bellek içi depoda doğrular. Taklit IPC akışı kimlik/UUID çiftini ve özel yeri denetleyip kaydı komut paletinde bulur; planın eklediği açık tema PNG'si son incelemede değişmedi.\
**Commit:** `b765a02` (kayıt, diller, durum ve tarayıcı testleri); `509d446` (kesin saat ve kayıt yalıtımı); `f52703c` (silineni yeniden kaydedebilme); `396c9ff` (UUID ile uzlaştırma).

### Task 8 — Kapılar ve denetim kayıtları

**Gereksinim ve teslim:** Otomatik kapılar koşuldu ve insan denetimi REVIEW kayıtlarına devredildi. İlk `cargo deny` başarısız oldu; `serde_json` 1.0.154 → 1.0.157 ve `pin-project-lite` 0.2.18 → 0.2.19 yalnız `Cargo.lock` içinde güncellendi. Dalın son incelemesinde eksik temaslar, yerel gösterim, doğrudan FFI doğrulaması ve bitişi, kaynak UUID doğrulaması ve e2e süzme düzeltildi; takip commit'i vendor yenilemesini ve küresel duvar dakikasını tamamladı. İki REVIEW bu davranış ve testlerle güncellendi.\
**Dosyalar:** `Cargo.lock`, `tests/golden/modules/README.md`, iki modülün `REVIEW.md` dosyası; son düzeltmeler için yukarıdaki motor, Tauri, UI ve e2e dosyaları ile `scripts/`, `.github/workflows/ci.yml` ve kök `README.md`.\
**Arayüz:** Son inceleme Task 1, 3–7 sözleşmelerini yukarıdaki biçime getirdi; vendor yenileme ve simge denetimi CI'ya eklendi.\
**Doğrulama:** Son koşu (`decdc89`): Rust **882 geçti, 1 önceden yok sayılan test**, Vitest **1.144 geçti**, tarayıcı **44 e2e ve 21 görsel** geçti. `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo deny check`, MSRV `cargo check --workspace` (Rust 1.93.1), `pnpm --dir app build` ve `bash scripts/check-vendor-swisseph.sh` geçti. Özel `14330` portunda koşudan sonra dinleyici yoktu. Önceki 870 ve 871 Rust sayaçları tarihî koşulara aittir.\
**Commit:** `19e8f53` (kilit düzeltmesi), `8ecce67` (denetim belgeleri), `384f988` (tarih ve görünürlük açıklaması), `96a2391` (dalın son inceleme düzeltmeleri), `decdc89` (vendor yenileme, küresel dakika ve son REVIEW kaydı).

## Sahibin denetimi

[Tutulmalar](../../../tests/golden/modules/eclipses/REVIEW.md) ve [mundane haritalar](../../../tests/golden/modules/mundane/REVIEW.md) REVIEW kayıtları: **22 otomatik madde** (12 tutulma, 10 mundane), **10 açık insan maddesi** (4 tutulma, 6 mundane) ve **4 açık sahip kayıt satırı** (2 tutulma, 2 mundane) içerir. NASA karşılaştırması aşağıdaki Fable kararıyla kapatıldı; şu maddeler açık kaldı:

- [ ] Tutulma teması: 3° dahil orb ve Güneş kavuşumu / Ay için en yakın uç seçimi.
- [ ] Mundane varsayılanı: bulunulan yer; doğum yeri ve özel yer seçenekleri.
- **Fable kararı:** NASA ile karşılaştırılan 2024'teki dört tutulmanın en büyük evreleri 5 saniye içinde kaldı ve türleri eşleşti; basılı almanak denetimi isteğe bağlıdır.
- [ ] İki yüzeyi gerçek uygulamada açık/koyu tema ve dar/geniş panelde okunurluk ve görünüm bakımından inceleme.
- [ ] İki yüzeyi gerçek uygulamada klavye ve VoiceOver ile denetleme: satır ve açıklamaların okunma sırası, odak, atlas seçimi, çizim/tablo bağlamı, kayıt durumu ve hatalar.
- [ ] Gerçek uygulamada deneme danışanına olay haritası kaydedip yeniden açma; yer, saat ve hesap ayarlarını denetleme.
- [ ] Gerçek uygulamada aynı olayı iki kez kaydedip tek olay haritası oluştuğunu denetleme.

## Başarı ölçütleri ve kapsam dışı

- **Tutulmalar:** Yayımlanmış an ve türlerle sınanmış, geriye uyumlu kronolojik liste. Eksik temaslar başka satırları düşürmez; bilinmeyen görünüm, görünmezlikten ayrıdır. Küresel ve yerel dakika kendi anlarında çözülür; doğum yakınlığı isteğe bağlıdır. Motor hatası doğrulanmış aralık bitişi gibi gösterilmez; kaynak yenilemesi adaptörü korur.
- **Mundane:** Beş olay türü, varsayılan Mesha Sankrantisi ve üç yer yolu. Kaynak UUID korunur; eski kimlik/UUID isteği başka danışana yazmaz. Geçerli kayıt doğru an/yer/ayarları korur ve açık haritayı değiştirmez. Aynı kayıt kimliği ilk olay haritasını değiştirmeden döndürür; farklı girdi veya silme sonrası kayıt yeni harita oluşturur. Rust, UI, taklit IPC ve görsel denetimler gerçek uygulama onayının yerine geçmez.
- **Kapsam dışı:** Temas aralığı yokken yerel görünüm tahmini, hava ve arazi engelleri, tutulmaya bağlı törensel süreler, ülke/başkent listesi, kuruluş haritaları, siyasi veri, mundane yorum kuralı, öngörü ve etki sıralaması. Klasik tablo ve yeni veri şeması yoktur.

## Yol haritasına geri bildirim

1. **Yol haritası farkı 1:** §8 geriye uyumu ilk görevde ister; teslim §5 sırasını izleyerek uyum denetimini tür değişikliğiyle birlikte Task 3'e koydu.
2. **Yol haritası farkı 2:** Task 7'nin kayıt ve durum testi kapsamı, incelemede kesin yerel/düzenleyici saati ve silme sonrası UUID ile uzlaştırmayı da içeren üç ayrı düzeltmeyle tamamlandı.
3. **Yol haritası farkı 3:** Task 8'in kapı ve denetim işine, kapıyı yeniden yeşile döndüren kilit dosyası düzeltmesi eklendi; şema, manifest ve denetim politikası değişmedi.
4. **Yol haritası farkı 4:** Plan sonrası incelemede, alt sınırdaki tutulmanın gerçek motorun ileri arama atlamasına düşmemesi için motor başlangıcı erkene alındı; dış aralık filtresi değişmeden regresyon testi ve tam kapı koşusu eklendi.
5. **Yol haritası farkı 5:** Son dal incelemesi eksik temasları ve doğrulanmış arama bitişini ayrı durum yaptı; kesin yerel saat gösterimini, kaynak UUID denetimini, e2e süzmesini ve yeniden üretilebilir vendor adaptörünü ekledi.

## Sonraki işlere verilen API

- Takvim/aralık için `eclipses_between` kullanılır; düşük düzeyli `SwissEph` aramasında `Ok(None)` aralık bitişidir, `Err` değildir. Yer gerekiyorsa `eclipse_local` çağrılır; `None` bilinmeyen görünüm, `visible: false` hesaplanmış görünmezliktir. Doğum girdisi varsa `natal_contacts` ve Rust orb sabiti kullanılır.
- Olay araması tüketicisi `EventSearchView.events` ile `EventSearchView.eclipses` öğelerini tür ve kesin anla birleştirebilir (`eclipseOf`). Gösterim için `global_wall_minute` ve varsa `local_max` kullanılır; ikisinden de yeni bir JD türetilmez. `OpenAsChart` kaynak UUID ve `MundaneOption` listesi alır; olay `MundaneKind` ve kesin `jd_ut` taşır.
- Başka bir yüzey hazır bir mundane haritayı kaydederse `SaveMundaneRequest`'e o önizlemenin kaynak `chart_id` ve `chart_uuid` çiftini, yerini, ayarlarını ve etiketini iletir. `MundaneView.local_minute` yalnız gösterim içindir; kayıtta `MundaneEvent.jd_ut`, kaydedilen hedefi listeyle uzlaştırmada `ChartRecord.uuid` kullanılır. Kırpılmış etiket, kanonik doğum/yeri/anı, olay haritası türü ve güncel ayarlar ilk eşleşen olay kaydını belirler; farklı etiket, ayar, yer veya JD yeni kayıt oluşturur.

## Öz denetim

Sekiz görev ve son dal incelemesi commit geçmişiyle; arayüzler, yenileme yolu ve testler kaynakla karşılaştırıldı. Son sayaçlar `decdc89` doğrulama kaydındandır; bu belge değişikliğinde uygulama testleri yeniden koşulmadı. REVIEW maddeleri ve açık sahip satırları sayıldı; NASA karşılaştırması Fable kararı olarak kapatıldı, orb/eksen kararı ile gerçek uygulama denetimleri açık bırakıldı.
