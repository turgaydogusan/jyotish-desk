# Plan 31 — Sarvatobhadra chakra: 81 hücrelik ızgara, 28'li nakshatra bölümü ve vedha

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Yol haritasının dokuzuncu planı (kalem 4.15); var olan hiçbir hesabın davranışı değişmez. (1) **28'li nakshatra bölümü:** Abhijit, Uttara Ashadha'nın son padası ile Shravana'nın ilk on beşte biridir; yirmi beş nakshatra 13°20′ genişliğini korur, üçü kısalır. Motorun 27'li bölümü (`nakshatra_pada`) olduğu gibi durur. (2) **81 hücrelik ızgara:** beş halka (32 + 24 + 16 + 8 + 1); dış çerçevede 28 nakshatra ve dört ara yön, ikinci halkada on iki burç, yedi vara ve beş tithi grubu, üçüncü halkada on altı ünlü, dördüncü halkada sekiz ses sınıfı, ortada boş hücre. (3) **Vedha çekirdeği:** her graha karşısındaki nakshatra hücresine, geri giden graha ayrıca sağ ve sol hücreye vedha verir; düğümler vedha vermez. (4) **Panel:** doğum ve geçiş grahaları nakshatra hücrelerine yerleşir, seçili geçiş grahasının vedha hücreleri işaretlenir ve o hücrelerdeki doğum grahaları sayılır. Izgara, Abhijit yayı ve vedha kuralı bellekten yazılmıştır: panel onaya dek "doğrulanmamış tablo" notu taşır (Y4). Yorum, hüküm, puan ve iyi-kötü sınıfı yoktur.

**Architecture:**
- **Tek yeni çekirdek modülü: `crates/jyotish-core/src/sarvatobhadra/`.** Dört dosya: `nakshatra28.rs` (28'li bölüm ve Abhijit yayı), `grid.rs` (81 hücrelik tablo, halka kuralı, harfler), `vedha.rs` (yönler, hedefler, hız ve retro kuralı), `collect.rs` (toplayıcı: doğum ve geçiş yerleşimi). **Var olan hiçbir Rust tipi değişmez:** `GrahaPosition`, `TransitGraha`, `Positions`, `Chart`, `Panchang` ve `CoreError` olduğu gibidir; 27'li `nakshatra_pada` ve `muhurta::ABHIJIT_MUHURTA` (gün dilimi, başka bir kavram) elden geçmez.
- **Izgara hesaplanan bir sabittir, elle yazılmış bir dizi değil.** 81 hücre halka kuralından (dış halkadan içe, saat yönünde) üretilir ve testte elle yazılmış 9 × 9 ikinci yazımla karşılaştırılır (D9). Böylece hem kural hem hücreler denetlenir; sahibi bir hücreyi değiştirirse ikinci yazım da değişmek zorundadır.
- **Komut yeni bir dosyadadır: `app/src-tauri/src/sarvatobhadra_commands.rs`** (`compute_sarvatobhadra`). Kalıp `natal_extras_commands` ile aynıdır: tek `ChartInput` ve isteğe bağlı geçiş anı, hesap motor iş parçacığında, komut gövdesi `blocking` havuzunda. Yeni hata kodu yoktur: geçiş anı hatası `invalid_transit_input { field: "transit_jd_ut" }` verir.
- **Sonuç saklanmaz ve `Chart`'a eklenmez (K1); veritabanı şeması değişmez (Y6).** Seçili graha oturumluktur; panelin tek saklanan ayarı yoktur.
- **Panel bir tablodur, çizim değil.** 9 × 9 ızgara `<table>`'dır: satır ve sütun başlıkları 1–9, her hücre içeriğini ve vedha durumunu sözle yazar. Çizim (SVG) bu ızgaraya bir şey katmaz ve erişilebilir karşılığını ayrıca yazmayı gerektirirdi (D20; yol haritası farkı 4).
- **Eşzamanlı planlarla çakışmayı küçük tutmak.** Plan 28 (Varshaphala II) ve Plan 30 (tutulmalar, mundane haritalar) yakın tabanlardan, ayrı çalışma ağaçlarında yürür. Bu plan yeni kodu yeni dosyalara koyar; fikstürü kendi dosyasındadır (`sarvatobhadra.json`: `delhi.json`, `ui_fixture.rs` ve `fixture.ts` değişmez); akışları kendi `*.desk.spec.ts` ve `*.visual.spec.ts` dosyalarındadır (`desk.spec.ts` ve `visual.spec.ts` değişmez). `crates/jyotish-core/src/varsha/`, `crates/jyotish-core/src/search/` ve `crates/ephemeris` bu planda hiç açılmaz.
- **Testler:** çekirdekte el örnekleri ve ikinci yazımlar (halka kuralı ↔ elle yazılmış 9 × 9 tablo; 28'li bölüm ↔ 27'li bölüm; vedha hedefleri ↔ elle yazılmış 14 karşı çifti; sağ ve sol bağıntısının karşılıklılığı); uygulamada gerçek motorla çapraz denetim (yerleşim ↔ `compute_transits` nakshatraları) ve bütçe; arayüzde Vitest ve iki uçtan uca akış ile üç görsel temel.

**Tech Stack:** Rust 1.93+ (MSRV; yerelde ve CI'da 1.100), Tauri 2.12, tauri-specta 2.0.0-rc.29, serde, React 19, TypeScript 7, Vitest 5, Playwright 1.65.1. **Yeni Rust ya da npm bağımlılığı yok.**

**Spec:** `docs/superpowers/specs/2026-11-27-eksikler-yol-haritasi.md` (aşağıda "yol haritası"): §1 (taşınan kurallar), §2 (Y1–Y8), §4.15, §5 "Plan 31" (görev taslağı ve sahibin denetimi), §8 (denetim birikimi), Ek A. İleri modüller spec'i (`2026-11-26-alt-proje-3-ileri-moduller-design.md`, "İM spec"): §2 (K1–K12), §13, §14, §15, §17. UI spec: `2026-11-24-ui-design.md` §3.3–§3.4, §5, §6, §8. Yol haritası bir tasarım belgesi değildir: bu planın tasarımı Architecture ve Kararlar bölümleridir.

**Ön koşul:** Taban `main` commit `7369972`'dir (Plan 23–27 ve 29 birleşmiş; `7369972` Plan 28'in plan belgesidir). Sayaçlar o ağaçta ölçülmüştür. `main` ilerlediyse Task 1 Step 1 tabanları yeniden ölçer ve sayaç zinciri o ölçümden, aynı farklarla yürür. Önceki planların **[insan]** maddeleri bu planı engellemez (Y3).

**Yürüten ajan için (bu plan kendi başına yeterlidir):** Her görevde adımlar sırayla uygulanır. Bu plan Plan 26'dan bir noktada ayrılır: dosyaların tam içeriği yerine **imzalar, tablolar ve test adları** verilir; uygulama kodu yazarken var olan kardeş modülün kalıbı izlenir (`natal_extras/` çekirdek için, `natal_extras_commands.rs` komut için, `NavataraPanel.tsx` panel için). İki tablo (81 hücre ve 28 × 3 vedha) burada ve `REVIEW.md`'de tam olarak yazılıdır; onlar **birebir** uygulanır. Üretilen dosyalar (`app/ui/bindings.ts`, `app/ui/test/fixtures/sarvatobhadra.json`) hiçbir zaman elle düzenlenmez. Gerçek uygulama hiçbir adımda çalıştırılmaz. E2e yalnızca özel portta koşar (14331).

## Kararlar

Sahibi ürün kararlarını devretti; her noktada muhafazakâr seçenek seçildi ve her karar bir satır gerekçeyle yazıldı. "Yol haritası farkı" diye işaretlenenler yol haritasının görev taslağından bilerek ayrılan yerlerdir ve belgenin sonunda aynı numarayla toplanmıştır. D2, D5–D8 ve D11–D16 bellekten yazılan tablolar ve okuma seçimleridir; hepsi `tests/golden/modules/sarvatobhadra/REVIEW.md`'de varyantlarıyla ve hücre hücre yazılıdır ve sahibin basılı kaynak onayını bekler (Y4).

- **D1 — Çekirdek modülü `crates/jyotish-core/src/sarvatobhadra/`'dır (`nakshatra28.rs`, `grid.rs`, `vedha.rs`, `collect.rs`); `lib.rs` kaydı dosyanın sonunda, Plan 26'nın bloğundan sonra ayrı bir bloktadır.** Gerekçe: `rustfmt` aynı gruptaki `mod` ve `use` satırlarını alfabetik sıraya zorlar; sondaki ayrı blok eşzamanlı planların alfabetik gruplardaki ve dosya başındaki ekleriyle aynı satırlara dokunmaz.
- **D2 — Abhijit yayı 276°40′ – 280°53′20″'dir: Uttara Ashadha'nın son padası (3°20′) ile Shravana'nın ilk on beşte biri (53′20″). Uttara Ashadha 10°'ye, Shravana 12°26′40″'ya kısalır; öteki yirmi beş nakshatra 13°20′'de durur.** Gerekçe: yaygın klasik tanım; iki komşunun toplamı 26°40′'da durduğu için 360° değişmez testi tutar ve 27'li bölümle sınırların çoğu aynı kalır.
- **D3 — 28'li bölüm yalnızca nakshatra numarası verir (1..=28); pada 27'li bölümden okunur ve Abhijit için yazılmaz.** Gerekçe: Abhijit'in 4°13′20″'lik yayını dörde bölmenin klasik karşılığı yoktur; var olmayan bir tablo uydurmak yerine pada boş bırakılır (K7, Y5).
- **D4 — Izgara 9 × 9'dur ve beş halkadan kurulur: dıştan içe 32, 24, 16, 8 ve 1 hücre. Yön düzeni: üst kenar doğu, sağ kenar güney, alt kenar batı, sol kenar kuzeydir.** Gerekçe: 32 + 24 + 16 + 8 + 1 = 81; doğu üstte düzeni klasik kare diyagramın okunuşudur ve vedha yönlerini tek anlamlı yapar.
- **D5 — Birinci halka: 28 nakshatra, her kenarın yedi köşesiz hücresinde, doğu kenarının ilk hücresindeki Krittika'dan başlayarak saat yönünde (doğu → güney → batı → kuzey). Dört köşe hücresi dört ara yöndür (Ishana, Agni, Nairrita, Vayu) ve vedha hedefi değildir.** Gerekçe: 28 = 4 × 7 kenarlara tam oturur; sayımın Krittika'dan başlaması klasik nakshatra sıralamasının eski başıdır; köşeler nakshatra almayınca her kenar bakışımlı olur.
- **D6 — İkinci halka: 24 hücre, ızgaranın kuzeydoğu köşesinden saat yönünde. Tek numaralı on iki hücrede on iki burç (Koç'tan başlayarak), çift numaralı on iki hücrede önce yedi vara (Pazar'dan Cumartesi'ye), sonra beş tithi grubu (Nanda, Bhadra, Jaya, Rikta, Purna).** Gerekçe: 12 + 7 + 5 = 24 hücreye tam oturur; dönüşümlü dizilim dört köşeye dört hareketli burcu (Koç, Yengeç, Terazi, Oğlak) getirir ve bu bir değişmez testi olur.
- **D7 — Üçüncü halka: on altı ünlü (a, ā, i, ī, u, ū, ṛ, ṝ, ḷ, ḹ, e, ai, o, au, aṃ, aḥ), kendi halkasının sol üst hücresinden (kuzeydoğu, Ishana yanı) saat yönünde, ikinci halka gibi. Dördüncü halka: sekiz ses sınıfı (a, ka, ca, ṭa, ta, pa, ya, śa), aynı köşeden ve aynı yönde; her hücre sınıfın harflerini de yazar. Orta hücre boştur.** Gerekçe: ünlü dizisi tam on altıdır ve halkaya birebir oturur; otuz üç ünsüzü tek tek yerleştirecek hücre yoktur, sınıf başlığı ad harfi eşlemesi için yeterlidir (ad harfinden çıkarım kapsam dışıdır). **Yol haritası farkı 2.**
- **D8 — Harflerin Latin yazımı üç dilde aynıdır (K11); yalnızca halka ve sınıf etiketleri çevrilir ("ünlü", "ses sınıfı").** Gerekçe: klasik terim dile göre değişmez; aynı kural nakshatra, tithi ve tara adlarında da uygulanıyor.
- **D9 — Izgara halka kuralından üretilir ve `SARVATOBHADRA_GRID: [[SbcContent; 9]; 9]` sabitine yazılır; test onu elle yazılmış 9 × 9 ikinci yazımla karşılaştırır.** Gerekçe: kural tek başına bir hücre yanlışını göstermez, elle yazılmış tablo tek başına kuralı denetlemez; ikisi birden her ikisini denetler (İM spec §17'nin ikinci yazım yolu).
- **D10 — Vedha yalnızca nakshatra hücreleri arasındadır. İçteki halka hücreleri (burç, vara, tithi grubu, harf) ilk sürümde vedha almaz ve vermez.** Gerekçe: yol haritası "ilk sürüm: ızgara, yerleşim ve seçili grahanın vedha çizgileri" der; iç halkanın vedhası ayrı bir okuma seçimidir ve onay yükünü ikiye katlardı.
- **D11 — Bir nakshatra hücresinin üç vedha hedefi vardır: karşı (sammukha, tam karşıdaki hücre), sağ ve sol (karşı hücrenin iki komşusu). Sağ ve sol grahanın bakışına göredir: doğu kenarındaki graha batıya bakar ve sağ eli kuzeyi gösterir; bakış yönü saat yönünde döndürülünce sağ el de döner (batıya bakanın sağı kuzey, kuzeye bakanın sağı doğu, doğuya bakanın sağı güney, güneye bakanın sağı batı).** Gerekçe: yol haritası §4.15 "sağ, sol ve karşı vedha" der; yan hedefin karşı hücrenin komşusu olduğu seçimi verildiğinde bakış kuralı üç hedefi ızgara geometrisinden türetir ve elle doğrulanabilir. Seçimin kendisi bellekten gelir: yan vedhanın ızgaranın köşegenleri boyunca okunduğu öteki yazım `REVIEW.md` §3.3'te açık kutudur ve sahibin basılı kaynak onayını bekler.
- **D12 — Yan hedefi köşe hücresine düşen nakshatrada o yan vedha yoktur. Her kenarın ilk ve son nakshatrası bir yan hedefini yitirir: sekiz nakshatrada (Bharani, Krittika, Ashlesha, Magha, Vishakha, Anuradha, Shravana, Dhanishta) üç yerine iki hedef vardır.** Gerekçe: köşeler nakshatra taşımaz (D5); boş hücreye vedha yazmak yerine hedef hiç üretilmez.
- **D13 — Hareket kuralı: her graha karşı vedhayı verir; **geri giden** graha ayrıca sağ ve sol vedhayı verir. Retro tanımı v1'inkidir (hız < 0); ayrı bir "durağan" sınıfı ve ortalama hız tablosu yoktur.** Gerekçe: karşı vedha bütün okumaların paylaştığı çekirdektir, geniş okuma yalnızca vakri grahaya verilir: iki okuma arasından dar olanı (muhafazakâr). Hız vedhaya yalnızca işaretiyle girer; büyüklük ölçütü yeni bir tablo ve yeni bir onay maddesi getirirdi. **Yol haritası farkı 3.**
- **D14 — Güneş ve Ay için ayrı kural yoktur: ikisi de hiç geri gitmediği için her zaman yalnızca karşı vedha verirler.** Gerekçe: muhafazakâr seçenek, özel durum eklememektir; sonuç kuralın kendisinden çıkar ve `REVIEW.md`'de varyant olarak yazılıdır.
- **D15 — Rahu ve Ketu vedha vermez; ızgarada yerleri gösterilir ve vedha hedefi olurlar.** Gerekçe: düğümlerin hızı ortalama düğümde her zaman eksidir ve gerçek düğümde birkaç günde bir işaret değiştirir; D13 uygulansaydı düğümler sürekli en geniş vedhayı verirdi. En dar okuma: düğüm vedha vermez.
- **D16 — Vedhayı geçiş grahaları verir; doğum grahaları yalnızca yerleşir ve hedef olur.** Gerekçe: Sarvatobhadra bir geçiş okumasıdır; doğum grahasının kendi haritasına vedhası klasik tanımda yoktur. Geçiş anı verilmezse vedha boştur.
- **D17 — Tek yöntem kimliği: `SARVATOBHADRA_METHOD = "sarvatobhadra.grid_v1"`.** Gerekçe: ızgara, Abhijit yayı ve vedha kuralı tek bir okuma kümesidir; bir hücre ya da kural değişirse kimlik `_v2` olur (K7, Y5).
- **D18 — Komut `compute_sarvatobhadra(input, transit_jd_ut)`'dir ve yeni bir dosyadadır (`app/src-tauri/src/sarvatobhadra_commands.rs`). Yeni hata kodu yoktur: bozuk geçiş anı `invalid_transit_input { field: "transit_jd_ut" }`, öteki hatalar `compute_chart`'ın kodlarıdır.** Gerekçe: `compute_navatara`'nın kalıbı; `error.rs`, `commands.rs` ve `i18n.test.ts`'in hata listesi değişmez.
- **D19 — Geçiş anı isteğe bağlıdır (`Option<f64>`): verilmezse rapor doğum yerleşimini ve ızgarayı verir, geçiş yerleşimi ve vedha boştur.** Gerekçe: panel transit deposunun anını gönderir, ama rapor an olmadan da anlamlıdır (doğum nakshatralarının ızgaradaki yeri).
- **D20 — Panel `sarvatobhadra` türüdür (9 × 22; paletten). Izgara bir `<table>`'dır: satır ve sütun başlıkları 1–9, `caption`, her hücrede içerik, grahalar ve vedha işareti. SVG çizimi yoktur.** Gerekçe: ızgara zaten bir tablodur; tablo klavye ve ekran okuyucu için doğrudan erişilebilirdir ve ayrı bir "tablo karşılığı" yazmayı gerektirmez (Sudarshana'da çizim şarttı, burada değil). **Yol haritası farkı 4.**
- **D21 — Seçili graha oturumluktur ve varsayılanı Ay'dır; seçim yalnızca geçiş grahaları arasındadır ve "vedha yok" seçeneği vardır.** Gerekçe: klasik Sarvatobhadra okuması geçiş Ay'ından başlar; varsayılanın boş olması paneli ilk açılışta sessiz bırakırdı. Seçim düzenle birlikte saklanmaz (transit anı da saklanmaz).
- **D22 — "Doğrulanmamış tablo" notu (`sarvatobhadra.unverified`) panelde her zaman durur ve sahibi `REVIEW.md`'deki onay tablosunu doldurduktan sonra ayrı bir commit'le çıkarılır.** Gerekçe: Y4; bu planın dört tablosu da (81 hücre, Abhijit yayı, vedha hedefleri, hareket kuralı) bellekten yazılmıştır.
- **D23 — Erişilebilirlik: ızgara `caption`, `scope="col"` ve `scope="row"` taşır; hücreler grahaları tam adıyla okutur (`PinButton`); vedha hücresi simge **ve** sözle işaretlenir; geniş tablo `BalaScroll` kabındadır ve klavye odağı alır.** Gerekçe: WCAG AA ve C9; işaretin tek taşıyıcısı renk olamaz.
- **D24 — Vedha işareti üç türlüdür ve hücrede `data-vedha="front|right|left"` ile de durur; panelin altında işaretlerin anlamı yazılıdır.** Gerekçe: testlerin ve görsel temellerin tutunacağı kararlı bir çapa; metin üç dilde değişir, öznitelik değişmez.
- **D25 — Üç yeni görsel temel: `sarvatobhadra.visual.spec.ts` (açık, koyu ve vedha seçiliyken açık tema). Var olan yirmi temel değişmez.** Gerekçe: ızgara yeni bir görsel yapıdır (dokuz sütun, beş halka) ve yalnızca ekran görüntüsü hizalanmayı gösterir; ayrı dosya paralel planların `visual.spec.ts`'iyle çakışmaz.
- **D26 — Fikstür `app/ui/test/fixtures/sarvatobhadra.json`'dır ve `app/src-tauri/tests/sarvatobhadra.rs` üretir (`UPDATE_FIXTURES=1`). `delhi.json`, `ui_fixture.rs` ve `fixture.ts` değişmez.** Gerekçe: Plan 26'nın yolu; üç eşzamanlı planın ortak dosyalarına dokunulmaz.
- **D27 — Bütçe: `compute_sarvatobhadra` (temel harita ve geçiş hesabı dahil) hata ayıklama derlemesinde ≤ 15 ms; testte `assert!` ile doğrulanır.** Gerekçe: İM spec §15'in modül sınıfı (10 ms) artı geçiş hesabı; ızgara ve vedha saf aritmetiktir, ölçüm motorun işini ölçer.
- **D28 — REVIEW kaydı `tests/golden/modules/sarvatobhadra/REVIEW.md`'dir: 81 hücre hücre hücre, 28 × 3 vedha hedefi satır satır, Abhijit yayı, hareket kuralı ve sahibin açık kutuları. Bu dizinde JSON örneği yoktur; el örnekleri birim testleridir.** Gerekçe: Plan 23–26'nın kalıbı ve Y4.
- **D29 — Yeni kalıcı veri, yeni şema, yeni kısayol ve yeni pencere yoktur; sonuç saklanmaz (K1, Y6, C3, C7, C8).** Gerekçe: yol haritasının değişmez kuralları.
- **D30 — Adlandırma: bu planın getirdiği adların hiçbiri yasak harf dizisini içermez. Türkçe metinlerde "artan", "öteki", "durur", "sürer" yazılır; "-ka" ile biten klasik terim çoğul yazılmaz ("… tablosu", "… dizisi"); "halka" sözcüğü çoğul yazılmaz ("beş halka", "halkanın").** Gerekçe: v1 spec §10, İM spec Ek A, yol haritası Y8.

## Global Constraints

- Lisans: AGPL-3.0-or-later. Yeni bağımlılık yok: `Cargo.toml`, `Cargo.lock`, `deny.toml`, `app/package.json`, `app/pnpm-lock.yaml`, `app/vite.config.ts` ve `app/playwright.config.ts` değişmez.
- **Yasaklı ad kuralı (v1 spec §10; İM spec Ek A; Y8):** o maddedeki adlar ve türevleri hiçbir isimde, yorumda, metinde, dosya adında ya da commit mesajında kullanılmaz; kural harf dizisi düzeyindedir. Her commit'ten önce eklenen satırlar taranır ve çıktı boş olmalıdır: `git diff --cached | grep '^+' | grep -inE 'k(a|ā|aa)la|\bcala\b'`. Commit mesajı da aynı taramadan geçer.
- **Clean-room ve yorum metni yok:** kurallar klasik tanımdan özgün olarak uygulanır; başka ürünün adı, düzeni, metni ya da çıktısı kullanılmaz. Izgara olgudur: hüküm, puan, sıralama ve "iyi gün / kötü gün" metni eklenmez. **Yürüten ajan sonuçları başka bir yazılımla ya da çevrimiçi kaynakla karşılaştırmaz** (K9).
- **Çerçeveler (K4, K5):** nakshatra ve 28'li bölüm her zodyak kipinde sidereal boylamdandır; ızgaradaki on iki burç hücresi bir çerçeve taşımaz (etikettir), grahaların burcu rapora girmez.
- **Gizlilik (İM spec §14):** doğum verisi, yer ve ayar hiçbir yerde loglanmaz; hatalar yalnızca alan adını taşır; hiçbir modül ağ isteği yapmaz; testler ve fikstürler yalnızca deneme verisi kullanır.
- **Yeniden okuma:** geçiş anı değişirken ızgara DOM'dan çıkarılıp yeniden kurulmaz (`useLastData`) ve odak gövdeye düşmez. Rapor panel açılmadan istenmez.
- **El örnekleri (K9):** beklenen değer kuraldan elle türetilir ve test yorumunda yazılıdır. Bir el örneği motorla uyuşmazsa önce kural yeniden okunur; **beklenen değer motor çıktısına bakarak düzeltilmez.**
- Kapılar: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `cargo deny check`, MSRV `cargo check --workspace`, `pnpm --dir app test`, `pnpm --dir app build` her görev sonunda yeşil; e2e Task 5, 6, 7 ve 8'de. `cargo test --workspace` çıktısı uzun olduğu için başarısızlık şu sayaçla denetlenir ve `0` yazmalıdır: `cargo test --workspace 2>&1 | grep -E "^test result" | grep -vc "ok\."`.
- **Toolchain:** `export PATH="$HOME/.rustup/toolchains/stable-aarch64-apple-darwin/bin:$HOME/.cargo/bin:/opt/homebrew/bin:$PATH"` (oturum başına bir kez). MSRV denetimi: `PATH="$HOME/.rustup/toolchains/1.93-aarch64-apple-darwin/bin:$PATH" cargo check --workspace`. Node 24+, pnpm 11.8.0.
- **Gerçek uygulama çalıştırılmaz:** `pnpm tauri dev` ve `tauri build` hiçbir adımda koşulmaz; üretilen `.app` çalıştırılmaz; `~/Library/Application Support/io.github.turgaydogusan.jyotishdesk` dizinine dokunulmaz. `pkill -f` kullanılmaz.
- **E2e özel portta koşar: 14331.** `app/playwright.port.config.ts` bu çalışma ağacında hazırdır, izlenmez (yerel dışlama listesinde) ve **hiçbir zaman commit edilmez**. Bütün e2e ve görsel koşular `--config playwright.port.config.ts` ile yapılır; 1420 ve 1421 portlarında hiçbir şey başlatılmaz. Her koşudan sonra `lsof -i :14331` çıktısız olmalıdır.
- **Taşınan kurallar (Plan 09 C1–C14, Plan 10 C2′, C15–C17):**
  - **C1** Gizlilik maddesi; `no-console.test.ts` durur. Yeni `CommandError` kodu yoktur (D18).
  - **C2′** Hiçbir IPC komutu arayüzden dosya yolu ya da adres almaz; bu planın tek komutu dizgi bağımsız değişken almaz.
  - **C3** Şema sürümleri değişmez; `crates/store` hiç değişmez (Y6).
  - **C4** Arayüz astrolojik hesap yapmaz: 28'li bölüm, ızgara, yerleşim ve vedha hedefleri Rust'tan gelir. Hücreyi çizmek, kimliği adına çevirmek ve seçili grahanın hedeflerini işaretlemek gösterimdir.
  - **C5/C17** Otomatik kayıtlar değişmez. **C6** Düzen ayrıştırıcıları değişmez; bir panel türü kataloğa eklenir.
  - **C7/C16** Yeni kısayol yoktur. **C8** Yeni pencere yoktur.
  - **C9** Renk yalnızca belirteçten gelir ve tek başına anlam taşımaz (D23, D24).
  - **C10** Üretilen dosyalar elle düzenlenmez; birleştirme çakışmasında da yeniden üretilir.
  - **C11** Görsel PNG temelleri yereldir; bu plan üç yeni temel ekler (D25), var olan yirmisi değişmez.
  - **C12** Her yeni i18n anahtarı üç dilde vardır; Fransızca metinler tipografik kesme işareti (’) kullanır.
  - **C13** Yasaklı ad taraması her commit'te; ilerleme notları, port dosyası ve `.superpowers/` hiçbir zaman `git add` edilmez.
  - **C14** `compute_panchang` ve gün doğumu toleransı değişmez. **C15** `alert`, `confirm`, `prompt`, `window.print()` ve `window.open()` çağrılmaz.
- **Baskı düzeni eklenmez (K10):** ızgara baskıya girmez; `print/` hiç açılmaz.
- Commit mesajları İngilizcedir ve tam olarak `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>` satırıyla biter. Her görev tek commit'tir. `git push`, `git tag`, yıkıcı git komutu ve `.superpowers/` commit'i yoktur.
- Yeni bir Rust dosyasının testleri ve uygulaması ayrı adımlarda verilir: önce dosya yalnızca `#[cfg(test)] mod tests` bloğuyla oluşturulur ve testler **başarısız koşturulur**, sonra uygulama o bloğun üstüne eklenir.

## Paylaşılan dosyalar

Plan 28 ve Plan 30 yakın tabanlardan, ayrı çalışma ağaçlarında yürür. Aşağıdaki dosyalara (ve üretilen `bindings.ts`'e) onlar da dokunabilir. Bu plandaki her değişiklik **yalnızca ektir**: tabana göre hiçbir satır silinmez ya da yeniden sarılmaz (tek istisna `model.test.ts`'in tek satırlık listesi). Çapalar, öteki planların ekleyeceği yerlerden bilerek uzak seçilmiştir.

| Dosya | Bu planın eki | Çapa | Görev |
|---|---|---|---|
| `crates/jyotish-core/src/lib.rs` | ayrı blok: yorum, `pub mod sarvatobhadra;`, tek `pub use sarvatobhadra::{…}` | dosyanın sonu (Plan 26'nın `pub use transit_tools::{…};` bloğundan sonra, boş satırla) | 1, 2, 3, 4 |
| `app/src-tauri/src/lib.rs` | `pub mod sarvatobhadra_commands;`; komut listesinde bir satır | `mod`: `pub mod prashna_commands;`'ten sonra (alfabetik `s` grubunun başı); komut: `natal_extras_commands::compute_vimshopaka,` satırından sonra | 5 |
| `app/ui/bindings.ts` | **üretilir** (C10): bir komut ve yedi tip | elle birleştirilmez | 5 |
| `app/ui/api.ts`, `api.test.ts` | bir tip içe aktarımı, bir sarmalayıcı, taklit listesinde ve çağrı tablosunda birer satır | `computeVimshopaka` satırlarından sonra | 5 |
| `app/ui/layout/model.ts` (+`model.test.ts`) | `PANEL_KINDS`'e `"sarvatobhadra"`; `MODULE_PANELS`'e bir satır ve bir yorum | `vimshopaka` satırlarından sonra (listenin sonu) | 5 |
| `app/ui/panels/registry.ts`, `panels.test.tsx` | bir içe aktarım, bir kayıt, bir beklenti | `vimshopaka` satırlarından sonra | 5 |
| `app/ui/i18n/tr.ts`, `en.ts`, `fr.ts` | `panel.sarvatobhadra`; yeni üst bölüm `sarvatobhadra` | `panel.*`: `vimshopaka` satırından sonra; üst bölüm: üst düzey `sudarshana` bölümünden hemen sonra | 5, 6, 7 |
| `app/e2e/ipc.ts` | `FIXTURE.sarvatobhadra` (bir satır); bir komutun taklidi | fikstür: `FIXTURE.transit_tools.ephemeris = …` satırından sonra; taklit: `compute_vimshopaka` satırından sonra | 6 |
| `tests/golden/modules/README.md` | bir paragraf | "Sonraki alt projeler…" satırından hemen önce | 8 |

Bilerek **dokunulmayanlar:** `crates/jyotish-core/src/zodiac.rs`, `graha.rs`, `chart.rs`, `transit.rs`, `timeline.rs`, `panchang.rs`, `muhurta/`, `natal_extras/`, `error.rs`, **`search/`**, **`varsha/`**; `crates/ephemeris`, `crates/store`, `crates/atlas`; `app/src-tauri/src/commands.rs`, `transit_commands.rs`, `natal_extras_commands.rs`, `varsha_commands.rs`, `search_commands.rs`; `app/src-tauri/tests/ui_fixture.rs`, `modules.rs`; `app/ui/test/fixtures/delhi.json`, `app/ui/test/fixture.ts`; `app/ui/transit/store.tsx`, `TransitDate.tsx`; `app/ui/chart/`; `app/ui/print/`; `app/e2e/desk.spec.ts`, `visual.spec.ts`; `app/playwright.config.ts`.

**Birleştirme kuralı.** (1) Çakışan her ek listesinde iki taraf da tutulur; sıra plan numarasıdır (28, 30, 31). (2) `bindings.ts` elle birleştirilmez: taraflardan biri alınır ve `UPDATE_BINDINGS=1 cargo test -p jyotish-desk --test bindings` ile yeniden üretilir. (3) Bu planın fikstürü yalnızca bu planındır; birleştirmeden sonra `UPDATE_FIXTURES=1 cargo test -p jyotish-desk --test sarvatobhadra` ile yeniden üretilip farkın boş olduğu görülür. (4) `model.test.ts`'in listesi `model.ts`'teki sırayla yeniden yazılır. (5) Birleştirmeden sonra bütün kapılar yeniden koşulur.

## Sonraki işlere verilen API

| API | Tüketen | Not |
|---|---|---|
| `nakshatra28(sidereal_lon) -> u8`\*, `NAKSHATRA28_BOUNDS`\*, `ABHIJIT_NUMBER`\* | Muhurta eklerinin 28'li okuması, AI paneli | 1..=28; pada vermez (D3) |
| `SARVATOBHADRA_GRID`\*, `SbcContent`\*, `sbc_cell_of_nakshatra(n)`\* | Izgara taşıyan her görünüm | 9 × 9 sabit; hücre 1-tabanlı (satır, sütun) |
| `vedha_targets(nakshatra28) -> VedhaTargets`\* | Vedha okuyan her modül | karşı, sağ, sol; köşeye düşen hedef `None` |
| `vedha_of(nakshatra28, speed) -> Vec<VedhaHit>`\* | — | D13 kuralı; düğüm süzgeci çağıranındır |
| `compute_sarvatobhadra(eph, input, transit_jd_ut)`\*, `Sarvatobhadra`\*, `SbcPlacement`\*, `SARVATOBHADRA_METHOD`\* | Panel, AI paneli | Doğum ve geçiş yerleşimi, vedha; saklanmaz |

Yıldızlı adlar `jyotish_core` kökünden dışa aktarılır.

## Dosya Yapısı (bu plan)

```
crates/jyotish-core/
  src/sarvatobhadra/mod.rs           modül kaydı ve dışa aktarımlar (yeni)
  src/sarvatobhadra/nakshatra28.rs   28'li bölüm, Abhijit yayı (yeni)
  src/sarvatobhadra/grid.rs          81 hücre, halka kuralı, harfler (yeni)
  src/sarvatobhadra/vedha.rs         yönler, hedefler, hareket kuralı (yeni)
  src/sarvatobhadra/collect.rs       toplayıcı: doğum ve geçiş yerleşimi (yeni)
  src/lib.rs                         sondaki ayrı blok (ek)
app/src-tauri/
  src/sarvatobhadra_commands.rs      compute_sarvatobhadra (yeni)
  src/lib.rs                         modül ve bir komut (ek)
  tests/sarvatobhadra.rs             gerçek motor, bütçe, fikstür (yeni)
app/ui/
  bindings.ts                        üretilir
  test/fixtures/sarvatobhadra.json   üretilir (yeni)
  test/sarvatobhadraFixture.ts       fikstür yükleyicisi (yeni)
  api.ts, api.test.ts                bir sarmalayıcı (ek)
  modules/useSarvatobhadra.ts        kanca (yeni)
  panels/SarvatobhadraPanel.tsx (+test)   panel ve ızgara (yeni)
  panels/SbcGrid.tsx (+test)         9 × 9 tablo bileşeni (yeni)
  panels/sarvatobhadra.css           ızgara düzeni (yeni)
  panels/registry.ts, panels.test.tsx     bir tür (ek)
  layout/model.ts (+test)            bir tür (ek)
  i18n/{tr,en,fr}.ts                 metinler (ek)
app/e2e/
  ipc.ts                             fikstür ve bir komutun taklidi (ek)
  sarvatobhadra.desk.spec.ts         iki akış (yeni)
  sarvatobhadra.visual.spec.ts (+snapshots)   üç temel (yeni)
tests/golden/modules/sarvatobhadra/REVIEW.md   okuma kuralları, tablolar, onay kaydı (yeni)
tests/golden/modules/README.md                 bir paragraf (ek)
```

### Kapsam

| Yol haritası maddesi | Yer |
|---|---|
| §4.15 (b) Abhijit: 28'li bölüm, yayı ve komşularının kısalması | Task 1 (D2, D3) |
| §4.15 (a) Izgaranın 81 hücrelik yerleşimi; harflerin ve ünlülerin yeri, köşeler | Task 2 (D4–D7, D9) |
| §4.15 (c) Vedha yönleri; hıza ve retroya göre sağ, sol ve karşı | Task 3 (D11–D13) |
| §4.15 (c) Güneş, Ay ve düğümlerin kuralı | Task 3 (D14, D15) |
| El örnekleri (İM spec §13, §17) | Task 4 |
| §5 (5) Komut ve ızgara bileşeni | Task 5 |
| §5 (6) Doğum ve geçiş yerleşimi, seçili grahanın vedha çizgisi | Task 4 (çekirdek), Task 6 (panel) |
| §4.15 (d) Harflerin üç dilde transliterasyonu; ad harfinden çıkarım kapsam dışı | Task 2 (D7, D8), Task 7 |
| §5 (7) i18n, erişilebilirlik, görsel temel | Task 7 (D23–D25) |
| Y4 "doğrulanmamış tablo" notu ve REVIEW kaydı | Task 2 (REVIEW), Task 7 (not), Task 8 (kayıt) |
| §5 (8) Kapılar ve elle denetim; "Sahibin denetimi" | Task 8 |

### Tablo 1 — 28'li bölüm (D2)

| # | Nakshatra | Başı | Sonu | Genişlik |
|---|---|---|---|---|
| 1–20 | Ashwini … Purva Ashadha | 0°00′00″ … 253°20′00″ | 13°20′00″ … 266°40′00″ | 13°20′00″ |
| 21 | Uttara Ashadha | 266°40′00″ | 276°40′00″ | 10°00′00″ |
| 22 | Abhijit | 276°40′00″ | 280°53′20″ | 4°13′20″ |
| 23 | Shravana | 280°53′20″ | 293°20′00″ | 12°26′40″ |
| 24–28 | Dhanishta … Revati | 293°20′00″ … 346°40′00″ | 306°40′00″ … 360°00′00″ | 13°20′00″ |

27'li numarayla bağ: 1–20 aynı; 27'li 21 (Uttara Ashadha) 28'li 21 ve 22'ye bölünür; 27'li 22 (Shravana) 28'li 23'tür; 27'li 23–27 28'li 24–28'dir.

### Tablo 2 — 81 hücre (D4–D7)

Satır 1 üstte (doğu), sütun 1 solda (kuzey). `K` köşe (ara yön), `R` burç, `V` vara, `T` tithi grubu, `U` ünlü, `S` ses sınıfı, `·` orta.

| | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 |
|---|---|---|---|---|---|---|---|---|---|
| **1** | K Ishana | Krittika | Rohini | Mrigashira | Ardra | Punarvasu | Pushya | Ashlesha | K Agni |
| **2** | Bharani | R Koç | V Pazar | R Boğa | V Pazartesi | R İkizler | V Salı | R Yengeç | Magha |
| **3** | Ashwini | T Purna | U a | U ā | U i | U ī | U u | V Çarşamba | P. Phalguni |
| **4** | Revati | R Balık | U aḥ | S a | S ka | S ca | U ū | R Aslan | U. Phalguni |
| **5** | U. Bhadrapada | T Rikta | U aṃ | S śa | · | S ṭa | U ṛ | V Perşembe | Hasta |
| **6** | P. Bhadrapada | R Kova | U au | S ya | S pa | S ta | U ṝ | R Başak | Chitra |
| **7** | Shatabhisha | T Jaya | U o | U ai | U e | U ḹ | U ḷ | V Cuma | Swati |
| **8** | Dhanishta | R Oğlak | T Bhadra | R Yay | T Nanda | R Akrep | V Cumartesi | R Terazi | Vishakha |
| **9** | K Vayu | Shravana | Abhijit | U. Ashadha | P. Ashadha | Mula | Jyeshtha | Anuradha | K Nairrita |

Değişmez: dört hareketli burç (Koç, Yengeç, Terazi, Oğlak) ikinci halkanın dört köşesindedir; her kenarda bir sabit ve bir değişken burç durur.

Ses sınıfının harfleri: **a** = on altı ünlü; **ka** = ka kha ga gha ṅa; **ca** = ca cha ja jha ña; **ṭa** = ṭa ṭha ḍa ḍha ṇa; **ta** = ta tha da dha na; **pa** = pa pha ba bha ma; **ya** = ya ra la va; **śa** = śa ṣa sa ha.

### Tablo 3 — Vedha hedefleri (D11, D12)

| # | Nakshatra | Kenar | Karşı | Sağ | Sol |
|---|---|---|---|---|---|
| 1 | Ashwini | kuzey | Purva Phalguni | Uttara Phalguni | Magha |
| 2 | Bharani | kuzey | Magha | Purva Phalguni | — |
| 3 | Krittika | doğu | Shravana | — | Abhijit |
| 4 | Rohini | doğu | Abhijit | Shravana | Uttara Ashadha |
| 5 | Mrigashira | doğu | Uttara Ashadha | Abhijit | Purva Ashadha |
| 6 | Ardra | doğu | Purva Ashadha | Uttara Ashadha | Mula |
| 7 | Punarvasu | doğu | Mula | Purva Ashadha | Jyeshtha |
| 8 | Pushya | doğu | Jyeshtha | Mula | Anuradha |
| 9 | Ashlesha | doğu | Anuradha | Jyeshtha | — |
| 10 | Magha | güney | Bharani | — | Ashwini |
| 11 | Purva Phalguni | güney | Ashwini | Bharani | Revati |
| 12 | Uttara Phalguni | güney | Revati | Ashwini | Uttara Bhadrapada |
| 13 | Hasta | güney | Uttara Bhadrapada | Revati | Purva Bhadrapada |
| 14 | Chitra | güney | Purva Bhadrapada | Uttara Bhadrapada | Shatabhisha |
| 15 | Swati | güney | Shatabhisha | Purva Bhadrapada | Dhanishta |
| 16 | Vishakha | güney | Dhanishta | Shatabhisha | — |
| 17 | Anuradha | batı | Ashlesha | — | Pushya |
| 18 | Jyeshtha | batı | Pushya | Ashlesha | Punarvasu |
| 19 | Mula | batı | Punarvasu | Pushya | Ardra |
| 20 | Purva Ashadha | batı | Ardra | Punarvasu | Mrigashira |
| 21 | Uttara Ashadha | batı | Mrigashira | Ardra | Rohini |
| 22 | Abhijit | batı | Rohini | Mrigashira | Krittika |
| 23 | Shravana | batı | Krittika | Rohini | — |
| 24 | Dhanishta | kuzey | Vishakha | — | Swati |
| 25 | Shatabhisha | kuzey | Swati | Vishakha | Chitra |
| 26 | Purva Bhadrapada | kuzey | Chitra | Swati | Hasta |
| 27 | Uttara Bhadrapada | kuzey | Hasta | Chitra | Uttara Phalguni |
| 28 | Revati | kuzey | Uttara Phalguni | Hasta | Purva Phalguni |

Değişmezler: karşı bağıntısı bakışımlıdır (on dört çift); sağ bağıntısı da, sol bağıntısı da karşılıklıdır (A'nın sağı B ise B'nin sağı A'dır); yan hedefi eksik olan sekiz nakshatra kenarların uçlarıdır.

---

### Task 1: Tabanlar; 28'li nakshatra bölümü ve Abhijit

Yol haritası §4.15 (b) ve §5 "Plan 31" görev taslağının (1). maddesi; D1–D3. `zodiac.rs` ve 27'li `nakshatra_pada` dokunulmaz.

**Files:**
- Create: `crates/jyotish-core/src/sarvatobhadra/mod.rs`, `crates/jyotish-core/src/sarvatobhadra/nakshatra28.rs`
- Modify: `crates/jyotish-core/src/lib.rs`
- Test: `nakshatra28.rs` `mod tests` (4)

**Interfaces:**
- Consumes: `zodiac::{normalize, nakshatra_pada, NAKSHATRA_SPAN_DEG}`.
- Produces:
  - `pub const ABHIJIT_NUMBER: u8 = 22;`
  - `pub const NAKSHATRA28_BOUNDS: [(f64, f64); 28]` — her nakshatranın (başı, sonu), derece.
  - `pub fn nakshatra28(sidereal_lon: f64) -> u8` — 1..=28.
  - `pub fn nakshatra28_from27(n27: u8, sidereal_lon: f64) -> u8` — ikinci yazım yolu (test içindir, dışa açılmaz).

- [ ] **Step 1: Tabanları ölç**

```bash
export PATH="$HOME/.rustup/toolchains/stable-aarch64-apple-darwin/bin:$HOME/.cargo/bin:/opt/homebrew/bin:$PATH"
git log -1 --format=%h && git status --short && rustc --version
cargo test --workspace 2>&1 | grep -E "^test result|Running"
pnpm --dir app test 2>&1 | grep -E "Test Files|Tests "
lsof -i :14331
```
Beklenen (taban `7369972`): `jyotish-core` lib 517, `avastha_golden` 5, golden 8, `modules_golden` 17, `varsha_golden` 3; `atlas` `build` 6, `moment_fixed_lmt` 11, `moment_iana` 13, `search` 8, `shipped` 3; `ephemeris` lib 1, `engine` 7, `env_override` 1, `ffi_smoke` 1, golden 1, `houses` 7, `rise_set` 5, `sanity` 15; `store` lib 122 (+1 `#[ignore]`); `jyotish-desk` lib 68, `avastha` 1, `bhava` 1, `bindings` 1, `calendar` 1, `compute_chart` 1, `ephemeris_table` 1, `modules` 1, `natal_extras` 1, `open_client` 1, `sankranti` 1, `ui_fixture` 2, `varsha` 1; Vitest `110 passed (110)` / `1092 passed (1092)`; e2e 42, görsel 20; `lsof` çıktısız.

- [ ] **Step 2: Testleri yaz ve kırmızı koştur**

`nakshatra28.rs` önce yalnızca `#[cfg(test)] mod tests` bloğuyla kurulur; `mod.rs` modülü kaydeder ve `lib.rs` sondaki bloğu alır.

Testler:
1. `the_twenty_eight_spans_cover_the_circle_without_a_gap` — sınırlar artan, ilk 0°, son 360°, komşular bitişik; yirmi beş nakshatra 13°20′, Uttara Ashadha 10°, Abhijit 4°13′20″, Shravana 12°26′40″ (hepsi 1e-12 toleransla); toplam 360°.
2. `abhijit_is_the_last_pada_of_uttara_ashadha_and_the_first_fifteenth_of_shravana` — Abhijit'in başı 27'li Uttara Ashadha'nın 4. padasının başıdır (`266°40′ + 3 × 3°20′`); sonu 27'li Shravana'nın başına `13°20′ / 15` eklenmiş noktadır.
3. `the_twenty_eight_fold_division_agrees_with_the_twenty_seven_fold_one` — 0°'den 360°'ye 0,25° adımla: 28'li numara ≤ 20 ise 27'liyle aynı; 21 ise 27'li 21; 22 ise 27'li 21 ya da 22; 23 ise 27'li 22; ≥ 24 ise 27'li + 1.
4. `the_boundaries_and_the_wrap_are_exact` — 276°40′ → 22, 276°39′59″ → 21, 280°53′20″ → 23, 280°53′19″ → 22, 360° → 1, −1° → 28, `nakshatra28(0.0) == 1`.

```bash
cargo test -p jyotish-core sarvatobhadra 2>&1 | tail -20   # derlenmez / başarısız: çıktı rapora
```

- [ ] **Step 3: Uygulamayı yaz, yeşile al, kapıları koştur, commit**

```bash
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings
cargo test -p jyotish-core sarvatobhadra 2>&1 | grep "^test result"   # 4 passed
cargo test --workspace 2>&1 | grep -E "^test result" | grep -vc "ok\."  # 0
cargo deny check && PATH="$HOME/.rustup/toolchains/1.93-aarch64-apple-darwin/bin:$PATH" cargo check --workspace
git diff --cached | grep '^+' | grep -inE 'k(a|ā|aa)la|\bcala\b'   # boş
git commit -m "feat(core): twenty-eight-fold nakshatra division with Abhijit" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
```

---

### Task 2: 81 hücrelik ızgara tablosu, ikinci yazım ve REVIEW kaydı

Yol haritası §4.15 (a) ve (d), görev taslağının (2). maddesi; D4–D9, D28. Izgara halka kuralından üretilir; elle yazılmış 9 × 9 tablo (Tablo 2) ikinci yazımdır.

**Files:**
- Create: `crates/jyotish-core/src/sarvatobhadra/grid.rs`, `tests/golden/modules/sarvatobhadra/REVIEW.md`
- Modify: `crates/jyotish-core/src/sarvatobhadra/mod.rs`, `crates/jyotish-core/src/lib.rs`
- Test: `grid.rs` `mod tests` (5)

**Interfaces:**
- Consumes: `graha::Graha` (yok), `muhurta::TithiGroup`, `panchang::Vara`, `zodiac::Sign`, `nakshatra28::ABHIJIT_NUMBER`.
- Produces:
  ```rust
  pub enum SbcContent {
      Nakshatra(u8),          // 1..=28
      Rasi(Sign),
      Vara(Vara),
      Tithi(TithiGroup),
      Vowel(u8),              // SBC_VOWELS indeksi, 0..=15
      SoundClass(SbcSoundClass),
      Direction(SbcCorner),   // Ishana, Agni, Nairrita, Vayu
      Center,
  }
  pub enum SbcSoundClass { AVarga, KaVarga, CaVarga, TtaVarga, TaVarga, PaVarga, YaVarga, ShaVarga }
  impl SbcSoundClass { pub const ALL: [SbcSoundClass; 8]; pub fn head(self) -> &'static str; pub fn letters(self) -> &'static [&'static str]; }
  pub struct SbcCellRef { pub row: u8, pub col: u8 }       // 1..=9
  pub const SARVATOBHADRA_GRID: [[SbcContent; 9]; 9];
  pub const SBC_VOWELS: [&str; 16];
  pub fn sbc_cell_of_nakshatra(n: u8) -> Option<SbcCellRef>;
  pub fn sbc_content(cell: SbcCellRef) -> Option<&'static SbcContent>;
  ```
  **Gerçekleşen fark (Task 2).** Plan `SbcSoundClass`'ı `{ head, letters }` alanlı bir yapı, `SbcContent::Vowel`'i de `&'static str` olarak yazıyordu; `&'static str` ve `&'static [&'static str]` `Deserialize` uygulamaz, çekirdekteki 159 serde tipinin hepsi ise `Serialize, Deserialize` çiftini taşır. Ses sınıfı sekiz değerli bir `enum`a (harfler `letters()` metodunda), ünlü de `SBC_VOWELS` indeksine dönüştü; harf dizgileri serde tiplerinin dışında, bağlama sabiti olarak arayüze çıkar (`NAKSHATRA_LORDS` yolu). Depodaki enum alışkanlığına da bu daha yakındır.

- [ ] **Step 1: Testleri yaz ve kırmızı koştur**

1. `the_grid_has_eighty_one_cells_filled_exactly_once` — 81 hücre; 28 nakshatra birer kez ve 1..=28'in hepsi; 12 burç birer kez; 7 vara birer kez; 5 tithi grubu birer kez; 16 ünlü birer kez; 8 ses sınıfı birer kez; 4 ara yön; bir orta hücre. Sayılar: 28 + 12 + 7 + 5 + 16 + 8 + 4 + 1 = 81.
2. `the_grid_matches_its_second_writing` — Tablo 2 testin içinde 9 × 9 dizgi dizisi olarak elle yazılır (`"Krittika"`, `"R:Aries"`, `"V:Sunday"`, `"T:Purna"`, `"U:a"`, `"S:ka"`, `"K:Ishana"`, `"."`) ve üretilen ızgarayla karşılaştırılır.
3. `the_outer_ring_runs_clockwise_from_krittika_and_leaves_the_corners_to_the_directions` — dış halkanın 28 köşesiz hücresi saat yönünde Krittika'dan Bharani'ye sırayla; dört köşe sırayla Ishana, Agni, Nairrita, Vayu.
4. `the_inner_rings_hold_the_signs_the_vowels_and_the_sound_classes_in_order` — ikinci halkada burç ile öteki içerik dönüşümlüdür; on iki burç, yedi vara ve beş tithi grubu kendi sıralarındadır; (2,2), (2,8), (8,8), (8,2) hücreleri hareketli burçlardır (Koç, Yengeç, Terazi, Oğlak); üçüncü halka on altı ünlüyü, dördüncü halka sekiz ses sınıfını saat yönünde taşır, orta boştur. (Plan bu testi yalnızca hareketli burçlar için yazıyordu; iç halkanın sırası da aynı teste girdi.)
5. `every_nakshatra_has_a_cell_and_every_cell_knows_its_content` — `sbc_cell_of_nakshatra` 1..=28'in hepsinde dolu, 0 ve 29'da boş; `sbc_content` her (1..=9, 1..=9) için dolu, aralık dışında boş; iki fonksiyon birbirinin tersidir.

- [ ] **Step 2: Uygulama ve REVIEW kaydı**

`grid.rs` halka kuralını uygular (`ring_cells(k)` içeride, `const fn` gerekmez: `LazyLock` kullanılmaz, dizi elle kurulmuş bir `build_grid()` ile `std::sync::OnceLock` yerine basit bir `const` tabloya yazılır — ızgara sabit olduğu için üretim derleme zamanında değil, testle denetlenen elle yazılmış sabitle yapılır).

> **Uygulama notu.** İki yol vardır: (a) `SARVATOBHADRA_GRID`'i elle yazmak ve halka kuralını testte uygulamak, (b) kuralı `fn build_grid()` ile uygulamak ve elle yazılmış tabloyu testte tutmak. **(a) seçilir:** `const` tablo `specta` ve `serde` için en basitidir, halka kuralı testte yaşar ve ikinci yazım kuralın kendisidir.

`tests/golden/modules/sarvatobhadra/REVIEW.md` yazılır: okuma kuralları (1. 28'li bölüm, 2. ızgara, 3. vedha — vedha bölümü Task 3'te doldurulur), Tablo 1 ve Tablo 2 hücre hücre, sahibin açık kutuları, elle denetim kaydının iskeleti.

- [x] **Step 3: Kapılar ve commit**

```bash
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings
cargo test -p jyotish-core sarvatobhadra 2>&1 | grep "^test result"   # 9 passed
cargo test --workspace 2>&1 | grep -E "^test result" | grep -vc "ok\."  # 0
git diff --cached | grep '^+' | grep -inE 'k(a|ā|aa)la|\bcala\b'   # boş
git commit -m "feat(core): the eighty-one cell Sarvatobhadra grid with its second writing" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
```

---

### Task 3: Vedha çekirdeği: yönler, hedefler, hız ve retro kuralı

Yol haritası §4.15 (c), görev taslağının (3). maddesi; D10–D15, D17.

**Files:**
- Create: `crates/jyotish-core/src/sarvatobhadra/vedha.rs`
- Modify: `crates/jyotish-core/src/sarvatobhadra/mod.rs`, `crates/jyotish-core/src/lib.rs`, `tests/golden/modules/sarvatobhadra/REVIEW.md`
- Test: `vedha.rs` `mod tests` (5)

**Interfaces:**
```rust
pub enum SbcSide { East, South, West, North }
pub enum VedhaDirection { Front, Right, Left }
pub struct VedhaTargets { pub front: u8, pub right: Option<u8>, pub left: Option<u8> }
pub struct VedhaHit { pub direction: VedhaDirection, pub nakshatra: u8 }
pub fn sbc_side(nakshatra28: u8) -> Option<SbcSide>;
pub fn vedha_targets(nakshatra28: u8) -> Option<VedhaTargets>;
/// `speed` grahanın boylam hızıdır (derece/gün); `retrograde` hız < 0 demektir (v1 kuralı).
pub fn vedha_of(nakshatra28: u8, retrograde: bool) -> Vec<VedhaHit>;
pub const SARVATOBHADRA_METHOD: &str = "sarvatobhadra.grid_v1";
```

- [ ] **Step 1: Testleri yaz ve kırmızı koştur**

1. `the_targets_match_the_hand_written_table` — Tablo 3 testin içinde 28 satırlık elle yazılmış dizi olarak durur ve `vedha_targets` ile karşılaştırılır (ikinci yazım).
2. `the_front_relation_is_symmetric_and_pairs_fourteen_cells` — her nakshatranın karşısının karşısı kendisidir; on dört ayrı çift; hiçbir nakshatra kendisiyle eşleşmez.
3. `the_side_relations_are_mutual_and_miss_only_at_the_ends_of_a_side` — A'nın sağı B ise B'nin sağı A'dır; sol için de; yan hedefi eksik olan tam sekiz nakshatra ve eksiğin hangi yan olduğu (Tablo 3).
4. `a_direct_graha_vedhas_only_the_front_cell_a_retrograde_one_all_three` — Rohini (4): düz → yalnızca Abhijit; retro → Abhijit (karşı), Shravana (sağ), Uttara Ashadha (sol). Krittika (3): retro → Shravana (karşı) ve Abhijit (sol), sağ yok. Hedefler her zaman `VedhaDirection` sırasındadır (karşı, sağ, sol).
5. `out_of_range_nakshatras_have_no_side_and_no_targets` — 0, 29, 255 → `None` ve boş liste; panik yok.

- [ ] **Step 2: Uygulama, REVIEW'ün vedha bölümü, kapılar ve commit**

```bash
cargo test -p jyotish-core sarvatobhadra 2>&1 | grep "^test result"   # 14 passed
git commit -m "feat(core): Sarvatobhadra vedha targets and the motion rule" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
```

---

### Task 4: Toplayıcı ve el örnekleri: doğum ve geçiş yerleşimi, vedha vuruşları

Yol haritası görev taslağının (4). maddesi ve (6). maddesinin çekirdeği; D16, D19, D27. El örnekleri `python3` ile depo dışında (`/private/tmp/claude-501/p31/`) bağımsız olarak yeniden türetilir ve test yorumlarında adım adım yazılır.

**Files:**
- Create: `crates/jyotish-core/src/sarvatobhadra/collect.rs`
- Modify: `crates/jyotish-core/src/sarvatobhadra/mod.rs`, `crates/jyotish-core/src/lib.rs`
- Test: `collect.rs` `mod tests` (4)

**Interfaces:**
```rust
pub struct SbcPlacement {
    pub graha: Graha,
    pub nakshatra: u8,          // 1..=28
    pub cell: SbcCellRef,
    /// 27'li bölümün padası; Abhijit'te `None` (D3).
    pub pada: Option<u8>,
    pub retrograde: bool,
}
pub struct SbcVedha {
    pub graha: Graha,
    pub from: u8,
    pub hits: Vec<VedhaHit>,
    /// Vurulan hücrelerdeki doğum grahaları, `Graha::ALL` sırasında.
    pub natal_hit: Vec<Graha>,
}
pub struct Sarvatobhadra {
    pub natal: Vec<SbcPlacement>,          // dokuz graha
    pub transit: Option<Vec<SbcPlacement>>,
    pub transit_jd_ut: Option<f64>,
    pub vedha: Vec<SbcVedha>,              // geçiş grahaları; düğümler yok (D15)
    pub approximate: bool,
    pub method: String,
}
pub fn sarvatobhadra(natal: &[(Graha, f64, f64)], transit: Option<(f64, &[(Graha, f64, f64)])>, approximate: bool) -> Sarvatobhadra;
pub fn compute_sarvatobhadra<E: Ephemeris + ?Sized>(eph: &mut E, input: &ChartInput, transit_jd_ut: Option<f64>) -> Result<Sarvatobhadra, CoreError>;
```
Geçiş üçlüsü (graha, sidereal boylam, hız) `compute_transits`'ten gelir.

**Gerçekleşen fark (Task 4).** Plan doğum grahalarını ikili (graha, boylam) olarak veriyordu; `SbcPlacement.retrograde` doğum yerleşiminde de yazıldığı için doğum da üçlü oldu (hız `GrahaPoint.speed`'tendir). Böylece iki liste aynı biçimdedir.

- [ ] **Step 1: El örneklerini python3 ile bağımsız türet**

`/private/tmp/claude-501/p31/` altında; depoya hiçbir betik girmez. Türetilen değerler: FakeEph gökyüzünün dokuz nakshatra28 numarası ve hücreleri; geçiş anının numaraları; seçili grahaların vedha hedefleri ve hangi doğum grahasını vurduğu.

- [ ] **Step 2: Testleri yaz ve kırmızı koştur**

1. `natal_grahas_land_in_the_cells_of_their_nakshatras` — sentetik konumlarla: her grahanın nakshatra28'i ve hücresi elle yazılır; padalar 27'li bölümden; Abhijit'teki grahada pada boş.
2. `only_transit_grahas_give_vedha_and_the_nodes_give_none` — geçişte Rahu ve Ketu varken `vedha` listesinde yokturlar; yedi graha vardır; doğum grahası vedha vermez.
3. `a_retrograde_transit_graha_hits_three_cells_and_names_the_natal_grahas_in_them` — bir el örneği: geçiş Jüpiter'i Rohini'de ve geri gidiyor → Abhijit, Shravana, Uttara Ashadha; doğum Satürn'ü Shravana'daysa `natal_hit` onu yazar.
4. `the_collector_follows_the_chart_and_checks_the_moment_first` — FakeEph ile `compute_sarvatobhadra`: geçiş anı verilmezse `transit` ve `vedha` boş, `transit_jd_ut` `None`; bozuk an `InvalidTransitInput("transit_jd_ut")` (haritadan önce); bozuk yer `InvalidLocation`; eski şema `UnsupportedSchemaVersion`; `time_known` yanlışsa `approximate` doğru ve yerleşim değişmez (lagna gerekmez); tropikal-rasi kipinde yerleşim aynıdır (nakshatra sidereal boylamdandır).

- [ ] **Step 3: Uygulama, kapılar, commit**

```bash
cargo test -p jyotish-core sarvatobhadra 2>&1 | grep "^test result"   # 18 passed
git commit -m "feat(core): Sarvatobhadra placement of natal and transit grahas with vedha hits" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
```

---

### Task 5: Komut, bağlama, panel kaydı ve ızgara bileşeni

Yol haritası görev taslağının (5). maddesi; D18, D20, D23, D24, D26, D27.

**Files:**
- Create: `app/src-tauri/src/sarvatobhadra_commands.rs`, `app/src-tauri/tests/sarvatobhadra.rs`, `app/ui/test/fixtures/sarvatobhadra.json` (üretilir), `app/ui/test/sarvatobhadraFixture.ts`, `app/ui/modules/useSarvatobhadra.ts`, `app/ui/panels/SbcGrid.tsx`, `app/ui/panels/SbcGrid.test.tsx`, `app/ui/panels/sarvatobhadra.css`
- Modify: `app/src-tauri/src/lib.rs`, `app/ui/bindings.ts` (üretilir), `app/ui/api.ts`, `app/ui/api.test.ts`, `app/ui/layout/model.ts`, `app/ui/layout/model.test.ts`, `app/ui/panels/registry.ts`, `app/ui/panels/panels.test.tsx`, `app/ui/i18n/{tr,en,fr}.ts`
- Test: `app/src-tauri/tests/sarvatobhadra.rs` (1); `SbcGrid.test.tsx` (7); `api.test.ts`, `model.test.ts`, `panels.test.tsx` (birer satır)

**Interfaces:**
- Rust: `compute_sarvatobhadra_blocking(engine, input, transit_jd_ut)` ve `#[tauri::command] compute_sarvatobhadra`.
- Arayüz: `api.computeSarvatobhadra(input, transitJdUt)`; `useSarvatobhadra(opened, transitJdUt)`; `<SbcGrid chakra selected />`.
- Panel türü `sarvatobhadra` (9 × 22); `panel.sarvatobhadra` metni üç dilde.

**Gerçekleşen farklar (Task 5).**
- **Panel türünün kaydı Task 6'ya taşındı.** `PANEL_REGISTRY` `Record<KnownPanelKind, …>` olduğu için `model.ts`'e eklenen tür, aynı commit'te bir bileşen ister; bileşen Task 6'nındır. Task 5 komutu, bağlamayı, fikstürü, `api`yi, kancayı ve `SbcGrid`i bırakır; `model.ts`, `registry.ts`, `panels.test.tsx` ve `panel.sarvatobhadra` metni Task 6'dadır. e2e koşusu da Task 6'ya gider (Task 5 arayüz kabuğunu değiştirmez).
- **Izgara tablosu bağlama sabitidir.** `SARVATOBHADRA_GRID`, `SBC_VOWELS` ve `SBC_SOUND_CLASS_LETTERS` `specta_builder`'a sabit olarak eklendi (`NAKSHATRA_LORDS` yolu, C4). Rapor yalnızca yerleşimi ve vedhaları taşır; 81 hücre her istekte ağdan geçmez.
- **`SbcGrid`in `onSelect`i yok:** seçim denetimi panelindir (Task 6), ızgara yalnızca `selected`i çizer.
- **Yeni arayüz dosyası `panels/sbcLabels.ts`:** 28'li adlar ve hücre sözleri `labels.ts`'e dokunmadan burada durur (paylaşılan dosya değişmez).

- [ ] **Step 1: Komut testini yaz ve kırmızı koştur** — `tests/sarvatobhadra.rs`: golden anların hepsinde rapor döner; her grahanın nakshatra28'i `compute_transits`/`compute_chart`'ın 27'li nakshatrasıyla Tablo 1'in eşlemesine göre tutarlıdır; yerleşim hücreleri ızgaranın hücreleridir; düğümler vedha vermez; ev sistemi ve zodyak kipi raporu değiştirmez (nakshatra sidereal); hata kodları `compute_chart`'ınkilerdir; bütçe ≤ 15 ms; fikstür üretimi (`UPDATE_FIXTURES=1`).
- [ ] **Step 2: Komut ve bağlama** — `UPDATE_BINDINGS=1 cargo test -p jyotish-desk --test bindings`; `UPDATE_FIXTURES=1 cargo test -p jyotish-desk --test sarvatobhadra`.
- [ ] **Step 3: `SbcGrid` testlerini yaz ve kırmızı koştur** — (1) dokuz satır, dokuz sütun, `caption`, satır ve sütun başlıkları; (2) her hücre içeriğini sözle yazar (nakshatra adı, burç, vara, tithi grubu, ünlü, ses sınıfı ve harfleri, ara yön, orta); (3) grahalar hücrelerinde ve tam adlarıyla okunur; (4) seçili grahanın üç vedha hücresi `data-vedha` ve sözle işaretlenir; (5) yan hedefi olmayan nakshatrada iki işaret çıkar; (6) seçim değişince işaretler değişir, ızgara yeniden kurulmaz; (7) dil değişince etiketler değişir, harfler değişmez.
- [ ] **Step 4: `SbcGrid`, CSS, kayıtlar; kapılar; commit**

```bash
cargo test -p jyotish-desk --test sarvatobhadra 2>&1 | grep "^test result"
pnpm --dir app test 2>&1 | grep -E "Test Files|Tests "
cd app && pnpm exec playwright test --config playwright.port.config.ts --project=e2e 2>&1 | tail -2 && cd ..
lsof -i :14331
git commit -m "feat(app): compute_sarvatobhadra command and the nine by nine grid component" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
```

---

### Task 6: Panel: doğum ve geçiş yerleşimi, seçili grahanın vedha çizgisi

Yol haritası görev taslağının (6). maddesi; D16, D19, D21, D24.

**Files:**
- Create: `app/ui/panels/SarvatobhadraPanel.tsx`, `app/ui/panels/SarvatobhadraPanel.test.tsx`, `app/e2e/sarvatobhadra.desk.spec.ts`
- Modify: `app/e2e/ipc.ts`, `app/ui/i18n/{tr,en,fr}.ts`
- Test: `SarvatobhadraPanel.test.tsx` (8); e2e (2)

Panel: üstte `TransitDate` (var olan bileşen), geçiş grahası seçici (dokuz graha + "vedha yok"; düğümler seçilebilir ama vedha vermediğini söyler), ızgara, altında işaretlerin anlamı, vurulan doğum grahalarının listesi ve yöntem kimliği. Doğum saati bilinmiyorsa yerleşim yine gelir ve Ay'ın hücresi "≈" taşır (lagna gerekmez, K2).

- [x] **Step 1: Panel testlerini yaz ve kırmızı koştur** — (1) açık harita yoksa söyler; (2) dokuz doğum grahası hücrelerinde; (3) geçiş anı değişince rapor yeniden istenir ve ızgara yerinde durur; (4) varsayılan seçim Ay'dır ve Ay'ın vedha hücreleri işaretlidir; (5) başka graha seçilince işaretler değişir; (6) düğüm seçilince "vedha vermez" satırı çıkar ve hiçbir hücre işaretlenmez; (7) vurulan doğum grahaları sözle listelenir; (8) hata `role="alert"` ve yeniden denenir.
- [x] **Step 2: Panel, e2e akışı, kapılar, commit**

**Gerçekleşen farklar:**
- Panel kaydı (`layout/model.ts`'deki `PANEL_KINDS` ve `MODULE_PANELS` 9 × 22, `panels/registry.ts`, `panel.sarvatobhadra` başlığı üç dilde) Task 5'ten buraya taşındı: `PANEL_REGISTRY` tüketilmiş bir `Record<KnownPanelKind, …>` olduğundan tür ancak panel bileşeni varken tutuyor. Palet komutu `MODULE_PANELS`'ten kendiliğinden geliyor, ayrı kayıt gerekmedi.
- Doğum saati bilinmeyen harita için Ay hücresinde "≈" yerine panelin başında bir not var: işaret hücrenin içinde vedha imiyle karışıyordu, not hem üç dilde çevrilebilir hem de ekran okuyucuya tek seferde okunuyor (C9).
- Vedha cümlesi "{{graha}} ({{from}}) vedha veriyor: …" biçiminde: Türkçede nakshatra adına ek getirmek (–dan/–den) üç dilde ortak bir şablonla yapılamıyordu.
- Testlerde geçiş yerleşimi beklenirken yazılan satır `sarvatobhadra.transitBusy`; gerçek uygulamada transit anı panel açılmadan okunduğu için ilk istek de anı taşıyor (e2e bunu böyle doğruluyor).

```bash
git commit -m "feat(ui): Sarvatobhadra panel with natal and transit placement and vedha marks" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
```

---

### Task 7: i18n (harf transliterasyonu), erişilebilirlik ve görsel temel

Yol haritası görev taslağının (7). maddesi; D8, D22–D25.

**Files:**
- Create: `app/e2e/sarvatobhadra.visual.spec.ts` ve üç PNG temeli
- Modify: `app/ui/i18n/{tr,en,fr}.ts`, `app/ui/panels/SarvatobhadraPanel.tsx` (+test), `app/ui/panels/SbcGrid.tsx` (+test), `app/ui/panels/sarvatobhadra.css`

- [x] **Step 1: Dil ve erişilebilirlik testlerini yaz ve kırmızı koştur** — (1) üç dilde `sarvatobhadra.unverified` başlığı "Doğrulanmamış tablo" / "Unverified table" / "Table non vérifiée" ile başlar; (2) harfler üç dilde aynıdır (ünlü dizisi ve sınıf başlığı değişmez), yalnızca etiketler çevrilir; (3) ızgara kabı klavye odağı alır ve `aria-labelledby` taşır; (4) vedha işareti sözle de okunur; (5) kullanılamayan seçenek `aria-disabled` taşır ve odakta durur.
- [x] **Step 2: Görsel temeller**

```bash
cd app && pnpm exec playwright test --config playwright.port.config.ts --project=visual \
  sarvatobhadra.visual.spec.ts --update-snapshots 2>&1 | tail -3
# üç PNG gözle incelenir, sonra commit edilir
pnpm exec playwright test --config playwright.port.config.ts --project=visual 2>&1 | tail -2  # 23 passed
cd .. && lsof -i :14331
```
- [ ] **Step 3: Kapılar ve commit**

```bash
git commit -m "feat(ui): three languages, accessibility and visual baselines for the Sarvatobhadra grid" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
```

**Gerçekleşen farklar:**
- Üç temel görüntü: açık tema, koyu tema ve geri giden grahanın üç işareti. İlk üretimde ızgara ezilmişti: `table-layout: fixed` tablosunda başlık satırının boş köşe hücresi genişliğin çoğunu alıyordu. Köşe hücresine `sbc-head` sınıfı verildi ve tabloya `min-width: 620px` eklendi (dar panoda kutu yatay kaydırılır); temeller ondan sonra üretilip gözle incelendi.
- "Kullanılamayan seçenek" geçiş anı olmayan durumdur: graha seçicisi `aria-disabled` taşır ama `disabled` değildir, odak sırasında durur ve seçim değişse de işaret çıkmaz.
- Izgara kabının adı tablonun başlığıdır: `SbcGrid` artık isteğe bağlı `captionId` alıyor, böylece ad iki kez yazılmıyor.
- "Doğrulanmamış tablo" notu öteki panellerdeki gibi bu sözle başlıyor; `sarvatobhadra.unverified` üç dilde buna göre yazıldı.

---

### Task 8: Kapılar, REVIEW kaydının kapanışı ve elle denetim

Yol haritası görev taslağının (8). maddesi; D28.

- [x] **Step 1: Bütün kapılar**

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace 2>&1 | grep -E "^test result" | grep -vc "ok\."     # 0
cargo deny check
PATH="$HOME/.rustup/toolchains/1.93-aarch64-apple-darwin/bin:$PATH" cargo check --workspace
pnpm --dir app test && pnpm --dir app build
cd app && pnpm exec playwright test --config playwright.port.config.ts 2>&1 | tail -2 && cd ..
lsof -i :14331          # boş
git status --short      # yalnızca izlenmeyen PLAN31-REPORT.md ve port dosyası
```

- [x] **Step 2: REVIEW kaydı ve `tests/golden/modules/README.md`'ye bir paragraf**
- [x] **Step 3: Paylaşılan dosyalarda yalnızca ek olduğunun sayaçla denetimi ve commit**

```bash
git diff 7369972..HEAD --numstat -- app/ui/layout/model.ts app/ui/panels/registry.ts app/ui/api.ts
git commit -m "docs(review): Sarvatobhadra reading rules, tables and the owner's review record" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
```

**Gerçekleşen farklar:**
- Paylaşılan altı dosyanın hepsi yalnızca ek aldı (`git diff --numstat`: 5/10/3/39/3/3 satır ek, 0 silme): `app/e2e/ipc.ts`, `app/src-tauri/src/lib.rs`, `app/ui/api.ts`, `app/ui/i18n/{tr,en,fr}.ts`, `app/ui/layout/model.ts`, `app/ui/panels/registry.ts`.
- `cargo deny check` tabandan gelen iki `serde_json` uyarısı (RUSTSEC-2026-0649, RUSTSEC-2026-0650) ve yanked `pin-project-lite` yüzünden "advisories FAILED" diyor; bu plan bağımlılık eklemedi ve `Cargo.lock` değişmedi, öteki üç bölüm (bans, licenses, sources) temiz.

---

## Yol haritası farkları

1. **Vedhayı yalnızca geçiş grahaları verir** (D16). Yol haritası "seçili grahanın vedha çizgileri" der ve doğum ile geçiş grahasını ayırmaz; Sarvatobhadra bir geçiş okumasıdır ve doğum grahasının kendi haritasına vedhası klasik tanımda yoktur.
2. **Harfler tek tek değil, on altı ünlü ve sekiz ses sınıfı olarak yerleşir** (D7). Otuz üç ünsüzü ayrı hücrelere koymak 81 hücreye sığmaz; sınıf başlığı ad harfi eşlemesi için yeterlidir ve ad harfinden çıkarım zaten kapsam dışıdır.
3. **Hız vedhaya yalnızca işaretiyle girer** (D13). Yol haritası "hıza ve retroya göre" der; ortalama hız tablosu yeni bir onay maddesi olurdu ve dar okuma seçildi.
4. **Izgara bir tablodur, çizim değil** (D20). Yol haritası "yeni ızgara bileşeni" der; tablo hem bileşendir hem erişilebilir karşılığıdır.

## Bitiş ölçütü

- 28'li bölüm, 81 hücre ve 28 × 3 vedha hedefi testlerle ve ikinci yazımlarıyla doğrulanmıştır; dört tablo da `REVIEW.md`'de hücre hücre yazılıdır.
- `compute_sarvatobhadra` gerçek motorla golden anların hepsinde çalışır, bütçenin altındadır ve hataları var olan kodlara eşler.
- Panel paletten açılır, doğum ve geçiş yerleşimini gösterir, seçili geçiş grahasının vedha hücrelerini sözle ve işaretle belirtir, "doğrulanmamış tablo" notunu taşır ve üç dilde okunur.
- Bütün kapılar yeşildir; `tests/golden/modules/sarvatobhadra/REVIEW.md`'de sahibin **[insan]** maddeleri açık kutular olarak durur.

---

## v2 kararları (plan 31b)

Sahibin yetki verdiği ayrı bir model oturumu, bu planın açık bıraktığı okuma seçimlerini
çevrimiçi kaynaklardan (ders notu, kitapçık taraması, dergi yazısı, ansiklopedi maddesi)
karara bağladı. On üç seçim korundu, on tanesi değişti. Basılı kaynak onayı sahibindedir ve
panel "doğrulanmamış tablo" notunu taşımayı sürdürür; benimsenen iki tablo
`tests/golden/modules/sarvatobhadra/REVIEW.md` §2.2 ile §3.2'dedir.

**Izgara (D7 ile ikinci halka değişti).** İç yerleşim klasik okumaya geçti: her kuşağın dört
köşesinde bir ünlü (a ā i ī / u ū ṛ ṝ / ḷ ḹ e ai / o au aṃ aḥ) ve köşenin ara yönü; ikinci
kuşağın kenarlarında yirmi ad harfi (doğudan saat yönünde a va ka ha ḍa …); üçüncü kuşakta on
iki burç, her kenarda üç, sabit burç başta; dördüncü kuşakta dört tithi grubu günleriyle
(Nanda Pazar-Salı, Bhadra Pazartesi-Çarşamba, Jaya Perşembe, Rikta Cuma); orta hücre Purna
(Cumartesi). Sayım 28 + 16 + 20 + 12 + 5 = 81. 28 nakshatra hücresi yerinde durdu; dört köşe
ile iç 49 hücre değişti. Vara halkası ile ses sınıfı halkası kalktı.

**Vedha (D10 daraltıldı, D13, D15, D17 değişti).** Yan vedha karşı hücrenin komşusu değil,
grahanın kendi hücresinden başlayan 45° köşegen yürüyüşüdür: bakış (dc, dr) ise sağın adımı
(dc − dr, dr + dc), solunki (dc + dr, dr − dc); yürüyüş dış kuşakta durur. Sağ ile sol yönü
korudu, karşı sütunu 28 satırda aynı durdu, 56 yan hedefin hepsi değişti. Yan vedha geçtiği her
iç hücreyi ve uçtaki nakshatrayı vurur; karşı vedha yalnızca karşıdaki nakshatrayı vurur; yol
hücreleri raporda görünür. Kenarın ucunda yan vedhanın
düşmesi kuralı kalktı: her nakshatranın iki yanı vardır, sekizinin bir köşegeni tek adımdır.
Her graha — düğümler dahil — karşı, sağ, sol vedhayı birden verir; `retrograde` işareti raporda
durur ama hangi vedhanın verildiğini değiştirmez. Yöntem kimliği `sarvatobhadra.grid_v2` oldu.

**Güveni düşük tek madde.** "Her graha üçünü birden verir" seçimi, hareket dizesinin tek yönlü
okumasının (retroda sağ, hızlıda sol, orta hızda karşı) üst kümesidir; o okuma graha başına hız
eşiği ister ve eşikler kaynaktan kaynağa değişir. Sahibin baskısı tek yönü ve eşikleri veriyorsa
bu madde `grid_v3` olarak yeniden açılmalıdır (REVIEW §3.3).
