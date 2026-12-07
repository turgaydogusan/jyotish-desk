# Plan 30 — Tutulmalar ve mundane haritalar

- **Durum:** `trial-30` dalında teslim edilen uygulamanın kaydı.
- **Taban:** `698203a`; son uygulama commit'i `b2eeac5`, REVIEW belgelerinin son düzeltmesi `384f988`.
- **Spec:** [Eksikler yol haritası](../specs/2026-11-27-eksikler-yol-haritasi.md), §4.12, §4.13, §5 Plan 30 ve §8.
- **Teknoloji:** Rust, depodaki Swiss Ephemeris, Tauri/Specta, React/TypeScript, Vitest ve Playwright.

## Goal

Olay araması paneli (`EventSearchPanel`) açık harita gerektirir. Panel, seçilen tarih aralığında Güneş ve Ay tutulmalarını isteğe bağlı olarak listeler: türü, küresel en büyük evre anını, Güneş ve Ay'ın burç ve nakshatrasını, arama yerinden görünürlüğü ve varsa yerel en büyük evre ile büyüklüğü gösterir. Tutulma seçiliyse panel açık haritanın doğum verisini gönderir ve tutulma eksenine yakın doğum grahalarını gösterir. Tutulma satırının tarih düğmesi transiti küresel en büyük evreye götürür.

Sankranti listesinden Güneş girişleri; Olay aramasından yeni ay, dolunay ve Güneş/Ay tutulmaları, kendi anlarında mundane harita olarak açılır. Varsayılan bulunulan yerdir; açık haritanın doğum yeri ve atlastan özel yer seçilebilir. Olay seçilmezse varsayılan yerle açılışta o yerin bugünkü yılına ait Mesha Sankrantisi gösterilir; yer değiştirilirse olay seçilmediği sürece yıl seçilen yere göre okunur. Panel olay adını, yeri, yerel tarih ve saati, D1 çizimini ve konum tablosunu gösterir. Açıkça kaydetme, gösterilen anı, yeri ve hesap ayarlarını aynı danışana bir `ChartKind::Event` olarak ekler; kaydı açmaz ve açık haritayı değiştirmez.

## Architecture

- **C → Rust:** Dört C bağlamasını `SwissEph` sabit boyutlu tamponlarla ve mevcut ephemeris kilidi altında çağırır. Gerçek motor ve çekirdeğin sahte motoru `Ephemeris` üzerinden aynı arayüzü sağlar; sahte motor tutulmaları ve görünüm gözlemlerini belirlenebilir kılar.
- **Çekirdek → Tauri → olay satırı:** `eclipses_between` küresel anı, türü ve Güneş/Ay konumlarını üretir; `eclipse_events` bunu `SkyEvent` satırlarına dönüştürür. Tauri `event_search`, her dilimde olayları ve `EventSearchView.eclipses` olgularını aynı motor işinde hesaplar, dilimler arasında motoru bırakır. Açık harita koşulu panelindir. Alt katmanda çekirdek ve IPC çağrıları, seçilen türler doğum verisi istemiyorsa `natal` olmadan çalışabilir; bu durumda tutulmanın temas listesi boştur. Arayüz tür ve tam `jd_ut` eşitliğiyle eşleştirir, etiket ve anları biçimler; olgu yoksa temel satır gösterilir.
- **Olay satırı → mundane harita → kayıt:** `OpenAsChart` açık haritaya ait oturum seçimini günceller ve `mundane` panelini açar. `useMundaneChart`, seçimi ve yeri hesap komutuna iletir. Rust, seçili olayı yeniden aramaz; seçim yoksa `sankranti_moments` ile sidereal Koç girişini bulur. Mevcut `compute_chart` motor iş parçacığında çalışır; Atlas dönüşümü yerel saati üretir. Ayrı kayıt komutu, hazır haritanın an/yer/ayar kopyasını `Store::add_chart_with_settings` ile tek işlemde yazar.
- **Gizlilik ve test verisi:** Arama yeri, an, saat dilimi, hesap ayarları ve doğum boylamları loglanmaz. Yeni girdi hataları değer yerine alan adı taşır; temas çıktısı doğum boylamı yerine graha, uç ve ayrılık verir. Arama olguları ve önizleme kalıcı değildir; açık kayıt isteği yerel depoyu kullanır. Testler yayımlanmış astronomi örnekleri, sahte motor, gerçek motorla test verisi, bellek içi depo ve tarayıcıda taklit IPC kullanır; gerçek danışan verisi kullanılmadı.

## Kararlar

- **D1 — Geriye uyum denetimi Task 3'te tür genişlemesiyle birlikte teslim edildi.** Gerekçe: §5 görev taslağıyla aynı sırada, tür değişikliği ve uyum kanıtı tek commit'te. Yol haritası farkı 1.
- **D2 — Küresel tutulma yöntemi `eclipse.swe_v1`; iki tür seçenek listesinin sonunda, varsayılan seçimin dışında.** Gerekçe: Eski adlar ve sıralama korunur; tutulma türleri graha seçimi istemez, ancak panel açık harita gerektirir.
- **D3 — Açıkça girilen günlerin aralığı `[ilk günün başlangıcı, son günü izleyen günün başlangıcı)` biçiminde.** Gerekçe: Yerel takvim günleri sabit 24 saat değildir; `day_start_jd`, 00:00 çözülemezse yerel öğleden 12 saat çıkarır.
- **D4 — Burç haritanın rasi çerçevesinde, nakshatra sidereal boylamda; ikisi küresel en büyük evrede okunur.** Gerekçe: Konum okuması harita kipiyle uyumludur, gözlem yeri yalnızca yerel görünümü etkiler.
- **D5 — Yerel görünüm sınırlı örneklemle hesaplanır.** Gerekçe: Bir yerden görülen sonraki tutulmayı yıllar boyu aramak yerine tek tutulmanın zaman aralığında bütçe sınırlanır.
- **D6 — Doğum teması 3° dahil, en kısa sidereal yayla ölçülür.** Gerekçe: Güneş tutulmasında kavuşumu Güneş temsil eder; Ay tutulmasında karşıtlığın daha yakın Güneş/Ay ucu seçilir.
- **D7 — Olgular `SkyEvent`'e alan olarak eklenmez.** Gerekçe: Eski satır ve kayıt biçimi korunur, görünüm ayrıntıları aynı yanıttaki ayrı listeyle taşınır.
- **D8 — Mundane giriş kaynağı Sankranti listesidir; olay aramasındaki sıradan `SignIngress` satırları seçiciye girmez.** Gerekçe: Sidereal giriş, tropikal rasi kipindeki sıradan Güneş girişinden farklı olabilir.
- **D9 — Varsayılan bulunulan yer; alternatifler doğum yeri ve atlastan özel yer.** Gerekçe: Olay anı sabitken yerin lagna ve yerel saati nasıl değiştirdiği ayrı seçimle görülebilir.
- **D10 — Önizleme oturumluktur; açık kayıt anı, yeri ve ayarları birlikte yazar.** Gerekçe: Aynı olgular yeniden açılabilsin; önizleme, açık harita veya veritabanı şeması değişmesin.
- **D11 — Task 7, kesin saat ve kayıt durumu için üç ek inceleme düzeltmesi aldı.** Gerekçe: Dakika gösterimi, eşzamanlı kayıt veya yeniden kullanılan satır kimliği yanlış an ya da yanlış kayıt durumu üretmemeli. Yol haritası farkı 2.
- **D12 — Task 8'de var olan iki paketin yalnızca kilit sürümleri yükseltildi.** Gerekçe: Bağımlılık denetimi, bir güvenlik duyurusu ve geri çekilmiş bir sürüm yüzünden geçmiyordu. Yol haritası farkı 3.
- **D13 — Plan sonrası incelemede tutulma aramasının motor başlangıcı daha erkene alındı.** Gerekçe: Motorun atlama eşiğini aşmak, dışarıya verilen yarı açık aralığı değiştirmeden alt sınırdaki tutulmayı bulur. Yol haritası farkı 4.

## Kapsam ve genel kurallar

- Güneş türleri tam, halka biçimli, halka-tam ve parçalı; Ay türleri tam, parçalı ve yarı gölge. Yerel Güneş görünümü örtülen çap kesrini 4 dk adımla ve küresel en büyük evrede okur; en iyi örneğin çevresi 15 sn adımla taranır. Ufuk altı sayılmaz; 4 dk'dan kısa değme kaçabilir. Ay için küresel en büyük evre ve yarı gölge boyunca 10 dk adımlar denenir; ufuk üstünde küresel en büyük evreye en yakın örnek seçilir, yalnız yarı gölge görülürse tam gölge büyüklüğü verilmez. Hava ve yerel engeller hesaba katılmaz. Yerel gece yarısının öğle eksi 12 saatle karşılandığı günlerde sınır ilk geçerli an olmayabilir; sınırdaki bir tutulmanın listeye girmesi veya listeden çıkması bundan etkilenebilir.
- Üç dil `tr/en/fr`; renk tek başına bilgi taşımaz. Satırın transit işlemi ile tablonun altındaki harita seçicisi ayrıdır. Mundane panel tabloda başlık ve satır/sütun kapsamı, kayıt durumunda `role="status"`, hatada `role="alert"` kullanır. Gerçek uygulama erişilebilirliği insan denetimine açıktır.
- Şema ve bağımlılık manifestleri değişmedi. Tek yeni görsel temel `mundane-light-visual-darwin.png`; önceki temeller güncellenmedi. REVIEW dizinleri yalnız denetim kaydıdır, yüklenen golden JSON içermez.
- `app/ui/bindings.ts` elle yazılmadı: `UPDATE_BINDINGS=1 cargo test -p jyotish-desk --test bindings` ile üretildi. `eclipses.json`, `UPDATE_FIXTURES=1 cargo test -p jyotish-desk --test eclipses` ile; `mundane.json` ve değişen ortak `delhi.json`, `UPDATE_FIXTURES=1 cargo test -p jyotish-desk --test ui_fixture` yoluyla üretildi. Üreteç testleri normal kipte sürümdeki dosyaları denetler.
- Task 8 tarayıcı testleri taklit IPC ile özel `14330` portunda koştu. Gerçek Tauri uygulaması, derlenmiş uygulama ve kullanıcı veritabanı açılmadı. Yerel port yapılandırması ve özel çalışma dosyaları izlenmedi.

## Teslim edilen arayüzler

| Katman | Arayüz ve sözleşme |
|---|---|
| Ephemeris | `Ephemeris::next_eclipse(after_jd_ut, kind) -> Result<Option<Eclipse>, EphError>` düşük düzeyli ileri aramadır. `SwissEph`, motorun `after_jd_ut` sonrasındaki ilk 0,0001 gün (8,64 sn) içindeki en büyük evreleri atlama kuralını taşır; doğrudan çağıran bu eşiği hesaba katmalıdır. `Ephemeris::eclipse_sight(jd_ut, kind, geo_lat, geo_lon) -> Result<EclipseSight, EphError>` o andaki büyüklük ve yüksekliği verir. Ephemeris katmanının türleri `EclipseKind`, `EclipseType`, `Eclipse`, `EclipseSight`. |
| Çekirdek | Kökten `eclipses_between`, motor aramasını 0,0002 gün öne alır ve yalnız `[from, to)` aralığındaki en büyük evreleri döndürür (Task 3, D13). Diğer dışa aktarımlar: `eclipse_local`, `natal_contacts`, `EclipseFacts`, `EclipseKind`, `EclipseType`, `LuminaryPlace`, `EclipseLocal`, `NatalContact`, `ECLIPSE_METHOD`, `ECLIPSE_NATAL_ORB_DEG`; `jyotish_core::eclipse::eclipse_events` düz olay satırlarını verir. |
| Olay araması | `SkyEventKind::SolarEclipse` / `LunarEclipse`. Rust IPC: `event_search(spec: EventSearchSpec, search_id: u32) -> Result<EventSearchView, CommandError>`. TypeScript çağrısı: `eventSearch(spec: EventSearchSpec, searchId: number)`; üretilen bağlama isteğe bağlı `options?: InvokeOptions` da alır. `EclipseView[]` ayrı dönüş değeri değil, `EventSearchView.eclipses` alanıdır. `SkyEvent` biçimi değişmedi. |
| Mundane | `mundane_chart(event, place, settings) -> MundaneView`, `save_mundane_chart(request) -> ChartRecord` (IPC sonuçları hata da taşıyabilir). `MundaneEvent` türü ve `jd_ut` anını; `MundaneView` olayı, `Chart`'ı ve `local_minute` gösterimini taşır. `SaveMundaneRequest`: `chart_id`, `event`, `place`, `settings`, `label`. `MundaneKind`: `Sankranti`, `NewMoon`, `FullMoon`, `SolarEclipse`, `LunarEclipse`. |
| Arayüz | `api.mundaneChart`, `api.saveMundaneChart`, `OpenAsChart` / `MundaneOption`, `useMundaneEvent`, `useMundaneChart`. Yer seçimi ve çizim biçimi panel ayarıdır; seçilen olay oturumluktur. |

## Dosya yapısı

| Dizin | Asıl içerik |
|---|---|
| `crates/ephemeris/` | `src/ffi.rs`, `src/lib.rs`, `src/swiss.rs`, `src/types.rs`; astronomi denetimi `tests/eclipses.rs`. |
| `crates/jyotish-core/src/` | `eclipse/` (`mod.rs`, `facts.rs`, `events.rs`, `local.rs`, `natal.rs`), `fake.rs`, `search/events.rs`, `search/compat.rs`, kök dışa aktarımlar. |
| `app/src-tauri/` | `src/search_commands.rs`, `src/eclipse_view.rs`, `src/mundane_commands.rs`, `src/lib.rs`; `tests/eclipses.rs`, `tests/mundane.rs`, `tests/bindings.rs`, `tests/ui_fixture.rs`. |
| `crates/atlas/src/`, `crates/store/src/` | Sırasıyla `moment.rs` (kesin duvar saati) ve `charts.rs` (mevcut şemada olay kaydı ve ayarları). |
| `app/ui/` | `panels/` (olay araması, tutulma ayrıntıları, Sankranti ve mundane paneli), `mundane/` (seçici, oturum deposu, stil), `modules/useMundane.ts`, `birth/BirthForm.tsx`, `layout/`, `i18n/`, `api.ts`, `bindings.ts`, `test/fixtures/`. |
| `app/e2e/` | `ipc.ts`, `eclipse.desk.spec.ts`, `mundane.desk.spec.ts`, `mundane.visual.spec.ts`; yeni görsel `mundane.visual.spec.ts-snapshots/mundane-light-visual-darwin.png`. |
| `tests/golden/modules/` | `eclipses/REVIEW.md`, `mundane/REVIEW.md` ve `README.md`. |

## Uygulama görevleri

### Task 1 — Ephemeris bağlaması ve sahte motor

**Gereksinim ve teslim:** Küresel arama için `swe_sol_eclipse_when_glob` ve `swe_lun_eclipse_when`; tek an/yer gözlemi için `swe_sol_eclipse_how` ve `swe_lun_eclipse_how` bağlandı. Tutulma bilmeyen motorlar önceki gibi derlenir: varsayılan arama `Ok(None)`, gözlem hata döndürür; `SwissEph` ve `FakeEph` ikisini uygular.\
**Dosyalar:** `crates/ephemeris/src/` bağlama ve tip dosyaları, `crates/ephemeris/tests/eclipses.rs`, `crates/jyotish-core/src/fake.rs`.\
**Arayüz:** `Ephemeris::next_eclipse`, `Ephemeris::eclipse_sight`; `Eclipse`, `EclipseSight` ve tür enum'ları.\
**Doğrulama:** `the_search_walks_forward_one_eclipse_at_a_time`, `the_search_is_the_same_from_any_start_before_the_eclipse`, `the_sight_gives_a_magnitude_and_an_altitude`, `an_engine_without_eclipses_knows_none`.\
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
**Doğrulama:** `search/compat.rs` ad, sıra ve eski JSON'un aynı biçimde yazılmasını; `EventSearchCompat.test.ts` önceki seçimi ve bilinmeyen adın elenmesini; çekirdek tutulma testleri sıralama, en büyük evre ve yedek efemeris uyarısını denetler. `the_lower_bound_is_included_despite_the_engine_search_skip`, motor eşiğini taklit ederek alt sınırdaki en büyük evrenin dahil, sınırdan öncekinin hariç olduğunu doğrular.\
**Commit:** `53628ec` (olay türleri ve uyum), `b2eeac5` (incelemede alt sınır düzeltmesi).

### Task 4 — Yerel görünüm ve doğum temasları

**Gereksinim ve teslim:** Sınırlı örneklemle yerel görünüm ve 3° dahil doğum temasları hesaplanır. Olgular, Tauri yanıtında satırlardan ayrı taşınır; arama yeri ve doğum boylamları olgu çıktısına girmez. Arama kesilirse son satır anından sonraki olgular elenir.\
**Dosyalar:** `crates/jyotish-core/src/eclipse/local.rs`, `crates/jyotish-core/src/eclipse/natal.rs`, `app/src-tauri/src/eclipse_view.rs`, `app/src-tauri/src/search_commands.rs`, `app/src-tauri/tests/eclipses.rs`, `app/ui/test/fixtures/eclipses.json`.\
**Arayüz:** `eclipse_local` / `EclipseLocal`, `natal_contacts` / `NatalContact`, `ECLIPSE_NATAL_ORB_DEG`, `EventSearchView.eclipses` / `EclipseView`.\
**Doğrulama:** Çekirdek testleri ufuk, örneklem bütçesi, iki eksen okuması, 3° sınırı ve 0°/360° geçişini; `eclipse_rows_run_on_the_engine_thread_with_their_facts` gerçek motorla 2024'ün dört satırını, İstanbul/Dallas görünümünü, doğum verisi yokken boş listeyi ve Dallas temas örneğini denetler. Aynı test ayrı arayüz fikstürünü üretir.\
**Commit:** `b689acb`.

### Task 5 — Tutulma satırları, üç dil ve tarayıcı akışı

**Gereksinim ve teslim:** Süzgeçler, tür etiketi, Güneş/Ay konumları, görünürlük, yerel en büyük evre, büyüklük, yakınlık ve düşük hassasiyet notu gösterilir. Orb metni Rust bağlama sabitini kullanır; temel satır olgu yokken de çalışır. Transit düğmesi ve klavye odağı korunur.\
**Dosyalar:** `app/ui/panels/EventSearchPanel.tsx`, `app/ui/panels/EclipseFacts.tsx`, `app/ui/panels/eclipse.css`, `app/ui/panels/EventSearchEclipses.test.tsx`, `app/ui/i18n/`, `app/e2e/eclipse.desk.spec.ts`, `app/e2e/ipc.ts`.\
**Arayüz:** `eclipseOf`, `EclipseFactsList`, `EventSearchView.eclipses`, bağlamadaki `ECLIPSE_NATAL_ORB_DEG`.\
**Doğrulama:** Vitest satır/olgu birleşimini, konum, görünüm, temas ve dil anahtarlarını; Playwright iki süzgeci, Enter ile küresel ana gitmeyi ve odağı denetler.\
**Commit:** `fc8395f`.

### Task 6 — Olayı mundane harita olarak açma

**Gereksinim ve teslim:** Beş olay türü seçicide açılır; seçim yoksa yerin yılına ait sidereal Mesha Sankrantisi kullanılır. Seçili olayın anı yer değişince sabit kalır. Yer yoksa istek gönderilmez; yeni hesap beklerken aynı panelin önceki haritası görülebilir ve geç yanıt atılır. Panel bir kez eklenir, açılışta odak panele gider.\
**Dosyalar:** `app/src-tauri/src/mundane_commands.rs`, `app/src-tauri/tests/mundane.rs`, `app/ui/mundane/`, `app/ui/modules/useMundane.ts`, `app/ui/panels/` (Olay araması, Sankranti, `MundanePanel`), `app/ui/test/fixtures/mundane.json`.\
**Arayüz:** `mundane_chart`, `mundane_chart_blocking`, `MundaneKind`, `MundaneEvent`, `MundaneView`, `OpenAsChart`, `useMundaneEvent`, `useMundaneChart`.\
**Doğrulama:** `mundane_charts_open_at_the_event_moment` varsayılan girişi, seçili anları, yer değişince örnekte değişen lagnayı ve alan adlı hatayı; `OpenAsChartRows.test.tsx`, `OpenAsChart.test.tsx` ve `MundanePanel.test.tsx` kaynak satırlarını, tek paneli, yer seçimini ve eski yanıtı denetler.\
**Commit:** `4a4b2c2`.

### Task 7 — Olay haritasını kaydetme ve inceleme düzeltmeleri

**Gereksinim ve teslim:** Hazır haritanın anı, yeri ve ayarları aynı danışana `ChartKind::Event` olarak yazılır; etiket yer adı yerine olay adı ve yerel dakikayı kullanır. Kayıt ve ayarları tek işlemdedir, yeniden hesap veya otomatik açma yoktur. Önizleme ve kayıt aynı kesin yerel saat dönüşümünü kullanır; gösterim dakikaya kırpılır, kayıtta kesirli saniye ve yaz saati örtüşmesinin doğru tarafı korunur. Düzenleyici, saat değiştirilmezse saklanan anı korur. Kayıt durumu kaynak harita/olay/yer/ayarlara göre ayrıdır; eski önizleme hesap sürerken kaydedilemez, hata yeniden denenebilir. Yineleyen kayda karşı koruma yalnız panel ekranda kaldığı sürece, o panel örneğinin `SaveAsEvent` durumunda geçerlidir. Kararlı UUID güncel ve başarılı danışan listesinde artık yoksa aynı önizleme yeniden kaydedilebilir; sayısal kimliğin yeniden kullanılması buna engel olmaz. Kayıt komutu ve depo işlemi idempotent değildir; panel kapatılıp açıldıktan sonra veya IPC isteği yinelendiğinde yeni bir olay kaydı oluşabilir.\
**Dosyalar:** `app/src-tauri/src/mundane_commands.rs`, `app/src-tauri/tests/mundane.rs`, `crates/atlas/src/moment.rs`, `crates/store/src/charts.rs`, `app/ui/birth/BirthForm.tsx`, `app/ui/panels/MundanePanel.tsx`, `app/ui/i18n/`, `app/e2e/mundane.desk.spec.ts`, `app/e2e/mundane.visual.spec.ts`.\
**Arayüz:** `save_mundane_chart`, `save_mundane_chart_blocking`, `SaveMundaneRequest`, `api.saveMundaneChart`, `MundaneView.local_minute`, `atlas::moment::local_datetime_at`, `Store::add_chart_with_settings`, `ChartRecord.uuid`.\
**Doğrulama:** Kayıt öncesi kırmızı denetimlerde komut ve kayıt eylemi eksikti; sonraki kırmızı denetimler kesirli saat, yanlış yerel dakika, bir kaydın diğerini engellemesi, silme ve kimlik yeniden kullanımı hatalarını gösterdi. `saving_preserves_the_displayed_event_place_and_settings`, `BirthForm.test.tsx` ve `MundanePanel.test.tsx` düzeltmeleri doğruladı. Taklit IPC akışı özel yer seçip kaydı komut paletinde buldu; açık tema testi tek yeni PNG ile karşılaştırıldı.\
**Commit:** `b765a02` (kayıt, diller, durum ve tarayıcı testleri); `509d446` (kesin saat ve kayıt yalıtımı); `f52703c` (silineni yeniden kaydedebilme); `396c9ff` (UUID ile uzlaştırma).

### Task 8 — Kapılar ve denetim kayıtları

**Gereksinim ve teslim:** Otomatik kapılar koşuldu ve insan denetimi REVIEW kayıtlarına devredildi. İlk `cargo deny` başarısız oldu; `serde_json` 1.0.154 → 1.0.157 ve `pin-project-lite` 0.2.18 → 0.2.19 yalnız `Cargo.lock` içinde güncellendi. Son belge düzeltmesi ufuk testinin kapsamını ve yerel tarih sınırı ayrıntısını netleştirdi.\
**Dosyalar:** `Cargo.lock`, `tests/golden/modules/README.md` ve iki `REVIEW.md`.\
**Arayüz:** Yeni arayüz yok; kilit sürümleri ve denetim kayıtları değişti.\
**Doğrulama:** Task 8 kaydında 870 Rust testi geçti. Alt sınır düzeltmesi (`b2eeac5`) sonrasındaki tam koşuda Rust **871 geçti, 1 önceden yok sayılan test**, Vitest **1.134 geçti**, tarayıcı **44 e2e ve 21 görsel** geçti. `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo deny check`, MSRV `cargo check --workspace` (Rust 1.93.1) ve `pnpm --dir app build` de geçti.\
**Commit:** `19e8f53` (kilit düzeltmesi), `8ecce67` (denetim belgeleri), `384f988` (belge düzeltmesi).

## Sahibin denetimi

[Tutulmalar](../../../tests/golden/modules/eclipses/REVIEW.md) ve [mundane haritalar](../../../tests/golden/modules/mundane/REVIEW.md) REVIEW kayıtları: **15 otomatik madde işaretli; 10 insan maddesi ve 5 sahip kayıt satırı açık.** Aşağıdakiler onaylanmadı:

- [ ] Tutulma teması: 3° dahil orb ve Güneş kavuşumu / Ay için en yakın uç seçimi.
- [ ] Mundane varsayılanı: bulunulan yer; doğum yeri ve özel yer seçenekleri.
- [ ] İsteğe bağlı: bir yıllık tutulma listesini, gökbilim verisi içeren yayımlanmış bir almanak kullanarak aynı zaman ölçeğinde tarih, tür ve küresel en büyük evre bakımından karşılaştırma.
- [ ] İki yüzeyi gerçek uygulamada açık/koyu tema ve dar/geniş panelde okunurluk ve görünüm bakımından inceleme.
- [ ] İki yüzeyi gerçek uygulamada klavye ve VoiceOver ile denetleme: satır ve açıklamaların okunma sırası, odak, atlas seçimi, çizim/tablo bağlamı, kayıt durumu ve hatalar.
- [ ] Gerçek uygulamada deneme danışanına olay haritası kaydedip yeniden açma; yer, saat ve hesap ayarlarını denetleme.

## Başarı ölçütleri ve kapsam dışı

- **Tutulmalar:** Yayımlanmış an ve türlerle sınanmış kronolojik liste; eski seçim ve kayıt biçimleriyle geriye uyum; küresel an, yerel görünüm ve isteğe bağlı doğum temasının ayrılması.
- **Mundane:** Beş olay türü ve varsayılan Mesha Sankrantisi; üç yer yolu; doğru an/yer/ayarlarla açık haritayı değiştirmeyen kayıt. Aynı önizlemeyi yineleme koruması yalnız panel ekranda kaldığı sürece o panel örneğine aittir; kayıt komutunun garantisi değildir. Denetim kanıtı Rust, UI, taklit IPC ve görsel testlerden gelir; gerçek uygulama onayı ayrı kalır.
- **Kapsam dışı:** Tutulmaya bağlı törensel süreler, ülke/başkent listesi, kuruluş haritaları, siyasi veri, mundane yorum kuralı, öngörü ve etki sıralaması. Klasik tablo veya yeni veri şeması yoktur.

## Yol haritasına geri bildirim

1. **Yol haritası farkı 1:** §8 geriye uyumu ilk görevde ister; teslim §5 sırasını izleyerek uyum denetimini tür değişikliğiyle birlikte Task 3'e koydu.
2. **Yol haritası farkı 2:** Task 7'nin kayıt ve durum testi kapsamı, incelemede kesin yerel/düzenleyici saati ve silme sonrası UUID ile uzlaştırmayı da içeren üç ayrı düzeltmeyle tamamlandı.
3. **Yol haritası farkı 3:** Task 8'in kapı ve denetim işine, kapıyı yeniden yeşile döndüren kilit dosyası düzeltmesi eklendi; şema, manifest ve denetim politikası değişmedi.
4. **Yol haritası farkı 4:** Plan sonrası incelemede, alt sınırdaki tutulmanın gerçek motorun ileri arama atlamasına düşmemesi için motor başlangıcı erkene alındı; dış aralık filtresi değişmeden regresyon testi ve tam kapı koşusu eklendi.

## Sonraki işlere verilen API

- Aralık/takvim tüketicileri için `eclipses_between` küresel olguları, `jyotish_core::eclipse::eclipse_events` mevcut satır biçimini verir. Yer gerekiyorsa `eclipse_local` ayrıca çağrılır; doğum teması için `natal_contacts` ve Rust orb sabiti kullanılır. Yerel tepe anı küresel olay anının yerine geçmez.
- Olay araması tüketicisi `EventSearchView.events` ile `EventSearchView.eclipses` öğelerini tür ve tam anla birleştirebilir (`eclipseOf`). Yeni bir olay kaynağı, hesap yapmadan `MundaneOption` listesiyle `OpenAsChart` akışına bağlanabilir; bağlama `MundaneKind` ve kesin `jd_ut` ister.
- Başka bir yüzey hazır bir mundane haritayı kaydederse `SaveMundaneRequest`'e o önizlemenin yerini ve ayarlarını iletir. `MundaneView.local_minute` yalnız gösterim içindir; kayıtta `MundaneEvent.jd_ut`, liste uzlaştırmada `ChartRecord.uuid` kullanılır. Mevcut koruma yalnız panel ekranda kaldığı sürece o panel örneğindedir; paneli yeniden açma veya IPC çağrısını yineleme yeni kayıt oluşturabilir. Başka tüketiciler komutun yinelemeleri tek kayda indireceğini varsaymamalıdır.

## Öz denetim

Sekiz görev ve inceleme düzeltmeleri commit geçmişiyle; dosya, arayüz ve test adları kaynakla karşılaştırıldı. Son sayaçlar alt sınır düzeltmesinden sonraki kapı koşusundandır; bu belge için uygulama testleri yeniden koşulmadı. Örnekleme ve yerel gün sınırı sınırlamaları belirtilmiş, sahibin kararları ve gerçek uygulama denetimi açık bırakılmıştır.
