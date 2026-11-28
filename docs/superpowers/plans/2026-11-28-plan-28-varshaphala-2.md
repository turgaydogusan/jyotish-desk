# Plan 28 — Varshaphala II (Tajika bakışları, panchavargiya bala, yıl lordu ve sahamlar; Varshaphala raporunun `tajika` bölümü ve panelin yıl lordu dökümü ile saham tablosu)

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Tajika yıllık haritasının ikinci yarısını eklemek (yol haritası §4.14, "Plan 28"); Plan 27'nin hiçbir hesabı değişmez. (1) **Tajika bakışları:** bakışın türü burçtan burca sayımla (açık dost, gizli dost, gizli düşman, açık düşman), kesinliği deeptamsha ortalamasıyla; aynı sayımdan Tajika dostluğu. (2) **Panchavargiya bala:** yıllık haritanın yedi grahası için beş kalem (kshetra, uccha, hadda, drekkana, navamsha), toplam ve yirmi üzerinden bala; hadda tablosu ve Tajika drekkana lordları. (3) **Yıl lordu:** beş görev (muntha lordu, doğum lagnasının lordu, yıl lagnasının lordu, üçlülük lordu, gün-gece lordu), adayların dökümü, yıl lagnasına bakan en güçlü adayın seçimi ve eşitlik kuralları; seçimi hangi kuralın verdiği raporda yazılıdır. (4) **Sahamlar:** on iki sahamlık ilk küme; gece biçimi ve 30° kuralı. Üç katman: `jyotish-core`'un `varsha` modülünde beş yeni dosya; uygulamada **yeni komut yok** (`compute_varsha` raporu tek bir `tajika` alanı kazanır); arayüzde Varshaphala panelinin altında iki yeni tablo. Sahibi tabloları sağlamadı: hepsi bellekten aktarıldı, `REVIEW.md`'de hücre hücre yazılıdır ve onaya dek bölüm "doğrulanmamış tablo" notunu taşır (Y4). Yorum, hüküm ve puana bağlı renk yoktur; Tajika yogaları ve tri-pataki kapsam dışıdır.

**Architecture:**
- **Saf çekirdek, beş yeni dosya (K3).** `crates/jyotish-core/src/varsha/` altında: `tajika.rs` (bakış türü, tam açı, deeptamsha, orb, Tajika dostluğu, gündüz-gece okuması), `panchavargiya.rs` (hadda tablosu, Tajika drekkana, beş kalem), `year_lord.rs` (beş görev, üçlülük tablosu, seçim), `saham.rs` (formül tablosu, gece biçimi, 30° kuralı), `tajika_report.rs` (yıllık haritadan bölümün toplanması). Hiçbiri ephemeris görmez: girdi yıllık haritanın rasi çerçevesindeki boylamlarıdır. Var olan dosyalardan yalnızca `varsha/mod.rs` (kayıt) ve `varsha/collect.rs` (rapora tek alan) değişir; `solar_return.rs`, `mudda.rs`, `muntha.rs`, `dignity.rs`, `varga.rs` ve `chart.rs` yalnızca okunur.
- **Yeni komut, yeni hata ve yeni panel türü yok.** `VarshaReport.tajika: Option<TajikaReport>` aynı `compute_varsha` yanıtıyla gelir; `varsha_commands.rs`, `lib.rs` (çekirdek ve uygulama), `api.ts`, `layout/model.ts`, `panels/registry.ts`, `e2e/ipc.ts`, `ui_fixture.rs` ve `test/fixture.ts` **değişmez**. Bağlama dosyası ve fikstür komutla yeniden üretilir.
- **Tek okuma, `method` kimliğiyle (Y5).** Bölümün kimliği `TAJIKA_METHOD = "varsha.tajika_v1"`'dir; `VARSHA_METHOD` değişmez (dönüş, muntha ve mudda dasa okumaları aynıdır). Her varyant noktasında tek okuma seçildi (Kararlar D3–D17) ve `tests/golden/modules/varsha/REVIEW.md`'nin Plan 28 bölümüne 13–40. noktalar olarak yazıldı.
- **Lagna yoksa bölüm yoktur (K2).** Doğum saati bilinmiyorsa `tajika` Rust'ta `None` döner; arayüzün gizlemesine güvenilmez.
- **Arayüz hesap yapmaz (C4).** Gündüz-gece okuması, adaylar, puanlar, lagnaya bakış, seçim ve seçimi veren kural, sahamın boylamı, burcu, lordu, evi, kullanılan biçim ve 30° eklenip eklenmediği Rust alanıdır. Arayüz sayıyı iki ondalıkla yazar ve kimliği adına çevirir.
- **Paralel planla çatışmayı küçük tutmak.** Plan 30 (tutulmalar ve mundane haritalar) aynı tabandan, başka bir çalışma ağacında yazılıp uygulanıyor; olay aramasına, `SkyEventKind`'a ve `ephemeris` crate'ine dokunur. Bu plan o üçüne hiç dokunmaz ve yeni kodu yeni dosyalara koyar; paylaşılan dosyalar "Paylaşılan dosyalar" bölümünde listelidir (üretilen iki dosya, üç dil dosyası ve golden `README.md`).
- **Testler:** çekirdekte tabloların ikinci yazımları (hadda ↔ dilim genişlikleri; drekkana ↔ yedili sıra; üçlülük ↔ element kuralı; 30° kuralı ↔ iki yayın toplamı; bakış ↔ ters yönden sayım), elle türetilmiş örnekler ve seçim kurallarının birim testleri; on yedi el örneği dosyası (sekiz bala, beş yıl lordu, dört saham); gerçek motorla üç çapraz denetim (gündüz-gece ↔ gün doğumu ve batımı; seçim ↔ döküm; saham ↔ haritanın boylamları); arayüzde Vitest ve bir uçtan uca akış.

**Tech Stack:** Rust 1.93+ (stable; yerelde ve CI'da 1.100), Tauri 2.12, tauri-specta 2.0.0-rc.29, serde, React 19, TypeScript 7, Vitest 5, Playwright 1.65.1. **Yeni Rust ya da npm bağımlılığı yok.**

**Spec:** `docs/superpowers/specs/2026-11-27-eksikler-yol-haritasi.md` (aşağıda "yol haritası"): §1 (taşınan kurallar), §2 (Y1–Y8), §4.14, §5 "Plan 28" (görev taslağı ve sahibin denetimi), §8 (denetim birikimi; el örneğini yazanın yanılması), Ek A. İleri modüller spec'i (`2026-11-26-alt-proje-3-ileri-moduller-design.md`, "İM spec"): §2 (K1–K12), §13, §14, §15, Ek A. Üstüne yazılan plan: `docs/superpowers/plans/2026-11-28-plan-27-varshaphala-1.md` (D1–D24 ve "Sonraki işlere verilen API"). Yol haritası bir tasarım belgesi değildir: bu planın tasarımı Architecture ve Kararlar bölümleridir.

**Ön koşul:** Taban `main` commit `698203a`'dır (Plan 23–27 ve Plan 29 birleşmiş). Kod blokları ve sayaçlar o ağaca göre yazılmış ve deponun bir kopyasında, her görev ayrı commit olarak uygulanıp ölçülmüştür. `main` ilerlediyse Task 1 Step 1 tabanları yeniden ölçer ve sayaç zinciri o ölçümden, aynı farklarla yürütülür; bir `diff` bloğunun bağlamı tutmazsa önce "Paylaşılan dosyalar" bölümündeki çapa okunur. Plan 30 bu planın ön koşulu değildir ve bu planı beklemez. Önceki planların **[insan]** maddeleri bu planı engellemez (Y3).

**Yürüten ajan için (bu plan kendi başına yeterlidir):** Her görevde adımlar sırayla uygulanır. "**Yeni dosya:**" bloğu dosyanın tam içeriğidir. `diff` bloğu depo kökünde bir dosyaya kaydedilip `git apply <dosya>` ile ya da elle uygulanır. Üretilen dosyalar (`app/ui/bindings.ts`, `app/ui/test/fixtures/delhi.json`) hiçbir zaman elle düzenlenmez; Task 5 Step 5'teki iki komutla üretilir. Gerçek uygulama hiçbir adımda çalıştırılmaz. E2e yalnızca özel portta koşar (14328; Task 1 Step 1). **Tablolar bellekten aktarılmıştır: yürüten ajan hiçbir hücreyi başka bir yazılımla ya da çevrimiçi bir kaynakla karşılaştırmaz ve "düzeltmez";** şüphe duyduğu hücreyi ilerleme notlarına yazar. Onay sahibinindir (Task 8).

## Kararlar

Sahibi kararları devretti; muhafazakâr seçenek seçildi ve her karar bir satır gerekçeyle yazıldı. "Yol haritası farkı" diye işaretlenenler belgenin sonundaki "Yol haritasına geri bildirim" bölümünde aynı numarayla toplanmıştır. Ölçümler ve sayaç zinciri bu plan yazılırken deponun bir kopyasında alınmıştır (macOS 27.2, Rust 1.100, hata ayıklama derlemesi).

- **D1 — Yeni kod `crates/jyotish-core/src/varsha/` altında beş yeni dosyadır; adlar `jyotish_core::varsha::…` yolundadır ve kökten yeniden dışa aktarılmaz. Bölümün yöntem kimliği `TAJIKA_METHOD = "varsha.tajika_v1"`'dir; `VARSHA_METHOD` değişmez.** Gerekçe: Plan 27 D1'in yerleşimi; kökteki `pub use` bloğu paralel planların çatıştığı yerdir. Ayrı kimlik, tabloların onayı gelince yalnızca bu bölümün sürümünün değişmesini sağlar.
- **D2 — Rapor tek bir alan kazanır: `VarshaReport.tajika: Option<TajikaReport>` = `{ day, year_lord, sahams, method }`. Yeni komut yoktur.** Gerekçe: yıl lordu ve sahamlar aynı yıllık haritadan saf olarak türer; ayrı komut aynı haritayı ikinci kez hesaplatırdı. Tek alan `collect.rs`'teki farkı on satırda tutar ve arayüzün isteğini, kancasını ve e2e taklidini değiştirmez. Ölçüm: `compute_varsha` ortancası bölümle birlikte 4,0 ms (bütçe 20 ms; Plan 27 D13).
- **D3 — Gündüz-gece okuması yıllık haritanın kendisinden yapılır: Güneş, lagnadan ileri sayınca 180° ile 360° arasındaysa (lagnadan sayılan 7–12. eşit evler) yıl gündüz yılıdır. Gün doğumu ve batımı aranmaz.** Gerekçe: Güneş ekliptiğin üstünde yürür ve ekliptiğin lagnadan geriye doğru yarısı ufkun üstündedir; okuma saf kalır (K3), doğum saati dışında girdi istemez ve kutup gününde de tanımlıdır. Gerçek motor testi bu okumayı yıllık haritanın gün doğumu ve batımıyla karşılaştırır: 205 dönüşün ufka on dakikadan uzak 196'sında ikisi aynıdır. **Yol haritası farkı 1.**
- **D4 — Tajika bakışı burçtan burca sayılır (bakanın burcu 1): 5 ve 9 açık dost, 3 ve 11 gizli dost, 4 ve 10 gizli düşman, 1 ve 7 açık düşman; 2, 6, 8 ve 12. burca bakış yoktur. Yalnızca yedi graha bakar. Bakışa güç puanı verilmez.** Gerekçe: yol haritası tabloyu "açı, orb, dost-düşman türü" diye tanımlar; güç puanı ayrı bir tablodur, bu planın hiçbir hesabı onu kullanmaz ve onaylanacak tablo sayısını artırırdı (yol haritası §8 "denetim birikimi").
- **D5 — Deeptamsha: Güneş 15, Ay 12, Mars 8, Merkür 7, Jüpiter 9, Venüs 7, Satürn 9. İki graha arasındaki bakışın orbu iki deeptamshanın ortalamasıdır; sınır dahildir. İki graha arası bakış fonksiyonları (`tajika_aspect`, `tajika_aspects`) çekirdekte durur; rapora ve panele girmez.** Gerekçe: yol haritasının (1). görevi tabloyu ister, (7). görevi panele yalnızca yıl lordu dökümünü ve saham tablosunu koyar. Fonksiyonlar Tajika yogalarının (kapsam dışı) girdisidir; gösterilmeyen veri fikstüre konmaz.
- **D6 — Panchavargiya balada "dost, nötr, düşman" Tajika dostluğudur ve yıllık haritadaki burç sayımından okunur: grahadan sayınca 3, 5, 9, 11. burçtaki lord dost; 1, 4, 7, 10. burçtaki düşman; 2, 6, 8, 12. burçtaki nötr.** Gerekçe: D4'ün tablosunu yeniden kullanır; ayrı bir dostluk tablosu getirmez (onaylanacak bir tablo eksilir). Doğal dostluk tablosu REVIEW'de 18. noktadır.
- **D7 — Beş kalemin en büyük puanı kshetra 30, uccha 20, hadda 15, drekkana 10, navamsha 5'tir. Lorda bağlı dört kalemde: kendi dilimi tam, dostun dilimi dörtte üç, nötrün yarım, düşmanın çeyrek. Uccha, derin düşüş noktasından açısal uzaklığın dokuzda biridir. Toplam 80 üzerindendir; bala toplamın dörtte biridir (20 üzerinden). Rapor her kalemin lordunu ve durumunu da taşır.** Gerekçe: en yaygın okuma; lord ve durum, sahibin hücreyi basılı kaynakla karşılaştırması için gereken ara değerdir (C4: arayüz bunu türetemez).
- **D8 — Hadda tablosu on iki burç × beş dilimdir ve T5 olarak REVIEW'de hücre hücre yazılıdır. İki satırda bilinen ikinci bir okuma vardır ve seçilmemiştir: İkizler'in 2. ve 3. dilimi, Yay'ın 4. ve 5. dilimi. Dilimin bitiş derecesi sonraki dilime aittir. Güneş'in ve Ay'ın haddası yoktur.** Gerekçe: Tajika kaynaklarında basılan biçim seçildi; öteki okuma (lord toplamları 57, 79, 66, 82, 76 olan biçim) REVIEW'de 22. noktadır. Bu, sahibin en çok dikkat etmesi gereken hücrelerdir.
- **D9 — Drekkana kalemi Tajika drekkana lordlarını kullanır: otuz altı dilim Koç'un ilk diliminden başlayarak Mars, Güneş, Venüs, Merkür, Ay, Satürn, Jüpiter sırasını yineler. Uygulamanın D3 bölümü kullanılmaz.** Gerekçe: Tajika kaynakları kendi tablosunu verir; tablo tek bir sıradan üretilir ve testte ikinci yazımı vardır. D3 okuması REVIEW'de 25. noktadır.
- **D10 — Navamsha kalemi uygulamanın ortak D9 bölümünü kullanır (`varga_position`).** Gerekçe: Tajika'ya özgü bir navamsha tablosu yoktur.
- **D11 — Beş görev ve sırası: muntha lordu, doğum lagnasının lordu, yıl lagnasının lordu, üçlülük lordu, gün-gece lordu. Üçlülük lordu yıl lagnasının burcundan ve gündüz-gece okumasından T7 tablosuyla bulunur. Gün-gece lordu gündüz Güneş'in, gece Ay'ın yıllık haritadaki burcunun lordudur. İlk üç görev Plan 27'nin `YearFacts` alanlarından okunur.** Gerekçe: yol haritasının beş adayı. T7 her elementin üç lordundan üretilir (elementin ilk burcu gündüz ve gece lordunu, ikinci burcu ters sırayla, üçüncü burcu ortak lordu alır); testte ikinci yazım budur. Gün ya da saat lordu okuması REVIEW'de 27. noktadır; `hora_lord` kullanılmaz (yol haritası farkı 1).
- **D12 — Adayın yıl lagnasına bakışı burçtan burca sayılır: lagnadan 1, 3, 4, 5, 7, 9, 10 ve 11. burçtaki aday bakar; 2, 6, 8 ve 12. burçtaki bakmaz. Orb aranmaz.** Gerekçe: lagnanın deeptamshası yoktur; orb'lu okuma ek bir kural isterdi. **Yol haritası farkı 3.**
- **D13 — Seçim: yıl lagnasına bakan adayların balası en yüksek olanı. Bala eşitse (fark 10⁻⁹'dan küçükse) daha çok görev tutan; o da eşitse görev sırasında önce gelen. Hiçbir aday bakmıyorsa muntha lordu. Ay için özel kural ve bala alt sınırı yoktur. Düğümler aday olamaz (burç lordu değildirler).** Gerekçe: en yalın ve belirlenimli okuma; her dal REVIEW'de ayrı noktadır (29–34). Ay'ın yıl lordu olamayacağı okuması Tajika yogalarına (kapsam dışı) dayanır.
- **D14 — Rapor seçimi veren kuralı yazar: `YearLordRule` = `Strongest` | `MoreOffices` | `OfficeOrder` | `MunthaLord`. Panel kuralı cümleyle söyler.** Gerekçe: sahibin denetimi "eşitlik bozma sırası"nı ister; kural görünmezse seçim denetlenemez.
- **D15 — İlk sürüm on iki sahamdır: Punya, Vidya, Yashas, Mahatmya, Bhratri, Pitri, Matri, Putra, Vivaha, Karma, Roga, Shatru.** Gerekçe: sahibin isteği dar ve bilinen bir kümedir; seçilenlerin terimleri yalnızca graha, lagna ve Punya'dır (ev başlangıcı ya da ev lordu isteyen sahamlar ek bir okuma kararı getirirdi). Her ek saham onaylanacak bir satırdır. **Yol haritası farkı 2.**
- **D16 — Saham `eksilen − çıkan + lagna`'dır. Gece yılında Bhratri, Putra, Vivaha ve Roga dışındaki sahamlarda eksilen ile çıkan yer değiştirir. Lagna, çıkandan eksilene ileri doğru giden yayın üstünde değilse sonuca 30° eklenir; yayın uçları yayın üstündedir. Terimi Punya olan sahamlar (Yashas, Mahatmya) 30° kuralı uygulanmış Punya'yı kullanır. Rapor her saham için kullanılan eksileni ve çıkanı, gece biçiminin kullanılıp kullanılmadığını ve 30° eklenip eklenmediğini yazar.** Gerekçe: yol haritası üç noktayı (formül, gece değişimi, 30° kuralı) saham başına denetime bırakır; kullanılan biçim görünmezse denetlenemez. Formüller T8'dedir.
- **D17 — Burçlar, dilimler ve saham boylamları rasi çerçevesindedir (K5); adayın ve sahamın evi yıl lagnasından sayılan burç evidir (K4).** Gerekçe: Plan 27 D8 (muntha) ile aynı çerçeve. Gündüz-gece okuması ve 30° kuralı çerçeveden bağımsızdır (testte sabit).
- **D18 — Doğum saati bilinmiyorsa `tajika` `None`'dır. Sayı prashnasında bölüm, dönüş anının kendi lagnasıyla hesaplanan yıllık haritadan okunur.** Gerekçe: K2; Plan 27 D10.
- **D19 — Yeni hata türü ve yeni hata kodu yoktur; saf fonksiyonlar hata dönmez.** Gerekçe: girdi `compute_chart`'ın denetlediği bir haritadır; `error.rs` ve `commands.rs` ortak dosyalardır.
- **D20 — El örnekleri üç yeni alt klasördedir (`tests/golden/modules/varsha/panchavargiya/` 8, `year_lord/` 5, `saham/` 4 dosya) ve yeni bir test dosyasıyla yüklenir: `crates/jyotish-core/tests/tajika_golden.rs`. `varsha_golden.rs` ve `modules_golden.rs` değişmez. Eşitlik kuralları el örneği olamaz (uccha puanı sürekli olduğu için gerçek konumlarda iki adayın balası eşitlenemez): `year_lord.rs`'in birim testlerindedir.** Gerekçe: yol haritasının (4) ve (6). görevleri; İM spec §13, K9. Beklenen değerler bu plan yazılırken motorun kaynağından ayrı yazılmış bir türetmeyle (kesirli aritmetik; hadda genişliklerle, drekkana yedili sırayla, navamsha element kuralıyla, 30° kuralı iki yayın toplamıyla) kural metninden üretildi; on yedi dosyanın hepsi motorla ilk koşuda uyuştu.
- **D21 — Gerçek motor testi yeni bir dosyadır: `app/src-tauri/tests/tajika.rs` (beş doğum anı × 41 yaş = 205 rapor). `tests/varsha.rs` ve `tests/modules.rs` değişmez.** Gerekçe: her entegrasyon testi dosyası ayrı süreçtir ("süreçte tek motor" kuralı bozulmaz); paylaşılan test dosyalarına dokunulmaz.
- **D22 — Panel ekleri Varshaphala panelinin içindedir: "Olay haritası olarak kaydet" düğmesinden sonra sırayla "doğrulanmamış tablo" notu, gündüz-gece satırı, yıl lordu satırı (lord ve kural), aday tablosu (aday, görevler, beş kalem, toplam, bala, yıl lagnasına bakış), saham tablosu (saham, burç, derece, lord, ev, formül, 30° kuralı), okuma satırı ve yöntem kimliği. Yeni bileşen `app/ui/varsha/TajikaSections.tsx`'tir; `VarshaPanel.tsx`'e yedi satır eklenir. Yeni panel türü, yeni ayar ve yeni kanca yoktur. Seçilen aday sözcükle işaretlenir ("(yıl lordu)").** Gerekçe: yol haritasının (7). görevi "panel ekleri" der; bölüm aynı raporun alanıdır ve aynı yıl seçimini izler. Renk tek başına anlam taşımaz (C9); puan bir derecelendirme değildir.
- **D23 — "Doğrulanmamış tablo" notu (`tajika.unverified`) bölüm göründükçe durur ve sahibi REVIEW'deki onay tablolarını doldurduktan sonra ayrı bir commit'le çıkarılır. Doğum saati bilinmiyorsa bölüm yerine tek satırlık bir not çıkar (`tajika.timeUnknown`).** Gerekçe: Y4. Plan 27'nin "saat bilinmiyor" metni değişmez (var olan test satırları korunur).
- **D24 — Klasik adlar transliterasyondur ve üç dilde aynıdır (K11): kalem adları (Kshetra, Uccha, Hadda, Drekkana, Navamsha) ve saham adları arayüzde çevrilmez; saham adı kimliğin kendisidir. Bu planın getirdiği adların hiçbiri yasak diziyi içermez; İM spec Ek A'ya satır eklenmez. Bakışın güç puanının klasik birim adı hiçbir yerde yazılmaz.** Gerekçe: Y8 ve Ek A; kural harf dizisi düzeyindedir. Seçilen on iki sahamın adı temizdir; ileride eklenecek sahamlarda ad önce taranır.
- **D25 — Fikstür yeni anahtar kazanmaz: `varsha.current`, `varsha.next` ve `varsha.time_unknown` raporları `tajika` alanıyla yeniden üretilir (dosya 948 405 bayttan 957 059 bayta çıkar). `ui_fixture.rs`, `test/fixture.ts` ve `e2e/ipc.ts` değişmez.** Gerekçe: arayüz hesap yapmaz; testler gerçek motorun ürettiği veriyi çizer. Fikstürün süren yılı gündüz yılıdır (beş ayrı aday; yıl lordu Satürn), sonraki yılında iki aday ikişer görev tutar.
- **D26 — Uçtan uca akış yeni bir dosyadadır: `app/e2e/tajika.desk.spec.ts`. Görsel temeller değişmez (Varshaphala'nın iki temeli yalnızca çizimi görüntüler).** Gerekçe: `desk.spec.ts` ve `varsha.desk.spec.ts` değişmez; yeni görsel temel sahibinin yerelde üretmesini gerektirirdi.
- **D27 — Görev sırası yol haritasının taslağını izler; üç ek: rapora bağlama, bağlamalar ve fikstür (5). görevdedir (alan eklenince üretilen dosyalar aynı commit'te yenilenmelidir); gerçek motor testi (6). görevdedir; REVIEW'in tabloları (6). görevde, elle denetim kaydı (8). görevde yazılır.** Gerekçe: her görev yeşil kapılarla tek commit'tir.
- **D28 — Yeni baskı düzeni yoktur (K10). `pnpm build` Vite'ın 500 kB parça uyarısını basmayı sürdürür ve kapılar `✓ built` satırını arar.**

## Global Constraints

- Lisans: AGPL-3.0-or-later. Yeni bağımlılık yok: `Cargo.toml`, `Cargo.lock`, `deny.toml`, `app/package.json`, `app/pnpm-lock.yaml`, `app/vite.config.ts` ve `app/playwright.config.ts` değişmez.
- **Yasaklı ad kuralı (v1 spec §10; İM spec Ek A; Y8):** o maddedeki dört ad ve türevleri hiçbir isimde, yorumda, metinde, dosya adında ya da commit mesajında kullanılmaz; kural harf dizisi düzeyindedir ve Türkçe sözcüklerin içinde de geçemez (D24). Her commit'ten önce eklenen satırlar şu komutla taranır ve çıktı boş olmalıdır: `git diff --cached -U0 -- . ':!app/ui/test/fixtures/delhi.json' | grep '^+' | grep -v '^+++' | grep -inE 'k(a|ā|aa)la|\bcala\b'`.
- **Clean-room ve yorum metni yok:** kurallar klasik tanımdan özgün olarak uygulanır; başka ürünün adı, düzeni, metni ya da çıktısı kullanılmaz; kaynak gösterimi geneldir ve alıntı yapılmaz. Modül olgu döner: **"iyi/kötü/güçlü/zayıf" hükmü, balaya göre sınıf adı, renkli derecelendirme ve yıl lordunun ya da bir sahamın ne anlama geldiğini anlatan metin eklenmez.**
- **Doğrulanmamış tablolar (Y4):** hadda, Tajika drekkana, deeptamsha, bakış türleri, kalem puanları, üçlülük lordları, seçim kuralları ve saham formülleri bellekten aktarılmıştır. Yürüten ajan bunları başka bir yazılımın çıktısıyla ya da çevrimiçi bir kaynakla **karşılaştırmaz** ve bu planın okumasını değiştirmez. Onay sahibinindir.
- **Çerçeveler (K4, K5; D17):** bütün burçlar ve dilimler rasi çerçevesindedir; evler lagnadan sayılan burç evleridir.
- **Doğum saati bilinmiyorsa (K2, D18):** `tajika` Rust'ta boş döner.
- **Gizlilik (İM spec §14):** girdi, yer ve rapor hiçbir yerde loglanmaz; yeni hata kodu yoktur; rapor saklanmaz ve dışa aktarıma girmez; hiçbir modül ağ isteği yapmaz; testler ve fikstürler yalnızca deneme verisi ve sentetik konumlar kullanır.
- **El örnekleri (İM spec §13, K9):** beklenen değer kuraldan türetilir ve `derivation` alanında adım adım yazılıdır. Bir el örneği motorla uyuşmazsa önce kural yeniden okunur; **beklenen değer motor çıktısına bakarak düzeltilmez.** (Bu plan yazılırken çekirdeğin 27 yeni testi, on yedi el örneği dosyası ve arayüzün yedi testi ilk koşuda geçti; elle yazılan beklentilerde düzeltme gerekmedi.)
- **Bütçe testleri yük altında düşebilir.** Paralel çalışma ağaçları aynı makinede derleme yaparken var olan `app/src-tauri/tests/modules.rs`'in süre iddiaları düşer (bu plan yazılırken yük ortalaması 57 iken bir kez oldu; test tek başına yeniden koşulunca geçti). Bir bütçe iddiası düşerse önce `uptime` ile yüke bakılır ve o test makine sakinken tek başına yeniden koşulur (`cargo test -p jyotish-desk --test <dosya>`); kod değiştirilmez, bütçe gevşetilmez.
- Kapılar: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `pnpm --dir app test`, `pnpm --dir app build` her görev sonunda yeşil; e2e Task 1, 7 ve 8'de; `cargo deny check` Task 8'de. `cargo test --workspace` çıktısı uzun olduğu için başarısızlık şu sayaçla denetlenir ve `0` yazmalıdır: `cargo test --workspace 2>&1 | grep -E "^test result" | grep -vc "ok\."`.
- **Toolchain:** `export PATH="$HOME/.rustup/toolchains/stable-aarch64-apple-darwin/bin:$HOME/.cargo/bin:/opt/homebrew/bin:$PATH"` (oturum başına bir kez; her yeni kabukta yeniden). Node 24+, pnpm 11.8.0. Depo kısa bir yolda durmalıdır (Swiss Ephemeris 242 bayttan uzun ephemeris yolunu reddeder). Yeni bir çalışma ağacında önce `pnpm --dir app install --frozen-lockfile` koşulur (kilit dosyası değişmez). Bütün komutlar çalışma ağacının kökünden verilir.
- **Gerçek uygulama çalıştırılmaz:** `pnpm tauri dev` hiçbir adımda koşulmaz; üretilen `.app` çalıştırılmaz; `~/Library/Application Support/io.github.turgaydogusan.jyotishdesk` dizinine dokunulmaz. `pkill -f` kullanılmaz.
- **E2e özel portta koşar: 14328.** 1420 gerçek uygulamanın, 1421 öteki çalışma ağaçlarınındır ve `playwright.config.ts` var olan sunucuyu yeniden kullanır: 1421'de koşan bir test başka ağacın arayüzünü sınayabilir. Task 1 Step 1 `app/playwright.port.config.ts` dosyasını kurar (izlenmez; deponun yerel dışlama listesindedir; Task 8 siler) ve bütün e2e komutları `--config playwright.port.config.ts` ile koşar. Her koşudan önce ve sonra `lsof -i :14328` çıktısız olmalıdır. `pnpm --dir app e2e` ve `e2e:visual` betikleri (1421) bu planda kullanılmaz.
- **Tabanlar (`698203a`):** `jyotish-core` lib 517, `avastha_golden` 5, golden 8, `modules_golden` 17, `varsha_golden` 3; `atlas` `build` 6, `moment_fixed_lmt` 11, `moment_iana` 13, `search` 8, `shipped` 3; `ephemeris` lib 1, `engine` 7, `env_override` 1, `ffi_smoke` 1, `golden` 1, `houses` 7, `rise_set` 5, `sanity` 15; `store` lib 122 (+1 `#[ignore]`); `jyotish-desk` lib 68, `avastha` 1, `bhava` 1, `bindings` 1, `calendar` 1, `compute_chart` 1, `ephemeris_table` 1, `modules` 1, `natal_extras` 1, `open_client` 1, `sankranti` 1, `ui_fixture` 2, `varsha` 1; Vitest `Test Files  110 passed (110)`, `Tests  1092 passed (1092)`; e2e 42; görsel 20 (yerel, darwin); yayın betiği testleri 14.
- **Sayaç zinciri** (her satır görev bitince; boş hücre "önceki satırla aynı").

  | Görev | `jyotish-core` lib | `tajika_golden` | `jyotish-desk` `tajika` | Vitest dosya / test | e2e | görsel |
  |---|---|---|---|---|---|---|
  | Taban | 517 | yok | yok | 110 / 1092 | 42 | 20 |
  | Task 1 | 523 | | | | | |
  | Task 2 | 530 | | | | | |
  | Task 3 | 535 | | | | | |
  | Task 4 | | 3 | | | | |
  | Task 5 | 544 | | | | | |
  | Task 6 | | 5 | 1 | | | |
  | Task 7 | | | | 111 / 1099 | 43 | |
  | Task 8 | | | | | | |

  Değişmeyenler: `avastha_golden` 5, golden 8, `modules_golden` 17, `varsha_golden` 3; `atlas`, `ephemeris` ve `store` sayaçları; `jyotish-desk` lib 68 ve öteki on üç entegrasyon testi; görsel 20; yayın betiği testleri 14. `jyotish-core` lib 27 test kazanır: `tajika.rs` 6, `panchavargiya.rs` 7, `year_lord.rs` 5, `saham.rs` 6, `tajika_report.rs` 3. Vitest bir dosya ve 7 test kazanır (`varsha/TajikaSections.test.tsx`); e2e bir akış kazanır (`tajika.desk.spec.ts`). Paralel bir plan önce birleştiyse tabanlar onun eklediği kadar büyüktür; farklar aynıdır.
- **Taşınan kurallar (Plan 09 C1–C14, Plan 10 C2′, C15–C17):**
  - **C1** Gizlilik maddesi; `no-console.test.ts` durur. Yeni `CommandError` kodu yoktur (D19).
  - **C2′** Yeni IPC komutu yoktur; `api.test.ts` değişmez.
  - **C3** Şema sürümleri değişmez; `crates/store` hiç değişmez (Y6).
  - **C4** Arayüz astrolojik hesap yapmaz (Architecture). Sayıyı iki ondalıkla yazmak, dereceyi biçimlemek, kimliği adına çevirmek ve formülün terimlerini adlarıyla dizmek gösterimdir.
  - **C5/C17** Otomatik kayıtlar ve panel ayarları değişmez. **C6** Düzen ayrıştırıcıları ve panel kataloğu değişmez.
  - **C7/C16** Yeni kısayol yoktur. **C8** Yeni pencere yoktur.
  - **C9** Renk yalnızca token'lardan gelir ve tek başına anlam taşımaz: seçilen aday sözcükle, 30° kuralı sözcükle yazılır. Yeni CSS yoktur.
  - **C10** Üretilen dosyalar elle düzenlenmez; birleştirme çatışmasında da yeniden üretilir.
  - **C11** Görsel PNG temelleri yereldir; bu planda değişmezler (D26).
  - **C12** Her yeni i18n anahtarı üç dilde vardır (`i18n.test.ts` anahtar kümelerini ve yer tutucuları karşılaştırır); Fransızca metinler tipografik kesme işareti (’) kullanır.
  - **C13** Yasaklı ad taraması her commit'te; ilerleme notları, port dosyası ve `.superpowers/` hiçbir zaman `git add` edilmez.
  - **C14** `compute_panchang` ve gün doğumu toleransı değişmez. **C15** `alert`, `confirm`, `prompt`, `window.print()` ve `window.open()` çağrılmaz.
- **Erişilebilirlik:** WCAG AA. İki yeni tablo `caption`, `scope="col"` ve `scope="row"` taşır; kaydırma kabı klavye odağı alır ve tablosunun adını taşır (`BalaScroll`); not `role="note"`'tur; seçilen aday ve 30° kuralı sözcükle okunur.
- Commit mesajları İngilizcedir ve tam olarak `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>` satırıyla biter (komutlarda ikinci `-m` olarak verilir; yürüten araç kendi imza satırını eklemez). Her görev tek commit'tir (gerekirse inceleme düzeltmesi ayrı commit). `git push`, `git tag`, yıkıcı git komutu ve `.superpowers/` commit'i yoktur.
- Yeni bir Rust dosyasının testleri ve uygulaması ayrı adımlarda verilir: önce dosya yalnızca `#[cfg(test)] mod tests` bloğuyla oluşturulur ("**Yeni dosya (şimdilik yalnızca test modülü):**"), sonra uygulama **o bloğun üstüne**, arada bir boş satırla eklenir ("**Dosyanın başına eklenir:**"); `cargo fmt --all --check` birleştirmeyi doğrular. Kod blokları dört ters tırnakla çevrilidir; çevreleyen satırlar dosyaya yazılmaz; her dosya tek bir satır sonuyla biter.

## Paylaşılan dosyalar

Plan 30 başka bir çalışma ağacında aynı tabandan yürür. Aşağıdaki liste bu planın dokunduğu ve Plan 30'un da dokunması beklenen **bütün** dosyalardır. Bu listenin dışındaki her dosya ya yenidir ya da yalnızca Varshaphala'ya aittir (`varsha/mod.rs`, `varsha/collect.rs`, `VarshaPanel.tsx`, `VarshaPanel.test.tsx`, `varsha/REVIEW.md`).

| Dosya | Görev | Değişiklik | Çatışmada |
|---|---|---|---|
| `app/ui/bindings.ts` | 5 | Üretilir (116 satır ekleme; silinen satır yok). | Elle çözülmez: bir taraf alınır, sonra `UPDATE_BINDINGS=1 cargo test -p jyotish-desk --test bindings`. |
| `app/ui/test/fixtures/delhi.json` | 5 | Üretilir (tek satırlık dosya; yaklaşık 9 kB büyür). | Elle çözülmez: bir taraf alınır, sonra `UPDATE_FIXTURES=1 cargo test -p jyotish-desk --test ui_fixture`. |
| `app/ui/i18n/tr.ts`, `en.ts`, `fr.ts` | 7 | Tek ekleme: `shortcuts` bloğundan hemen önce (var olan `varsha` bloğundan sonra) yeni `tajika` bloğu (29 satır). Var olan hiçbir satır değişmez. | İki tarafın blokları korunur; `i18n.test.ts` üç dilin eşitliğini denetler. |
| `tests/golden/modules/README.md` | 6 | Tabloda `varsha` satırından sonra bir satır; Varshaphala paragrafından sonra bir paragraf. | İki tarafın satır ve paragrafları korunur. |

Bağlamalardaki yeni tip adları şunlardır; başka bir planın aynı adı üretmesi specta'da ad çatışmasıdır: `PanchaPart`, `PanchaStanding`, `PanchavargiyaBala`, `Saham`, `SahamId`, `SahamPoint`, `TajikaAspectKind`, `TajikaReport`, `YearLord`, `YearLordCandidate`, `YearLordRule`, `YearOffice`. Yeni komut adı yoktur.

Bilerek dokunulmayan dosyalar: `crates/ephemeris/**`, `crates/jyotish-core/src/search/**`, `crates/jyotish-core/src/lib.rs`, `error.rs`, `chart.rs`, `dignity.rs`, `varga.rs`, `varsha/solar_return.rs`, `varsha/mudda.rs`, `varsha/muntha.rs`, `crates/jyotish-core/tests/varsha_golden.rs`, `modules_golden.rs`; `app/src-tauri/src/**` (hepsi), `app/src-tauri/tests/varsha.rs`, `modules.rs`, `ui_fixture.rs`; `app/ui/api.ts`, `api.test.ts`, `layout/model.ts`, `layout/model.test.ts`, `panels/registry.ts`, `panels/panels.css`, `panels/varsha.css`, `modules/useVarsha.ts`, `test/fixture.ts`, `test/render.tsx`, `i18n/i18n.test.ts`; `app/e2e/ipc.ts`, `desk.spec.ts`, `varsha.desk.spec.ts`, `visual.spec.ts`, `varsha.visual.spec.ts`; `app/playwright.config.ts`. Task 8 Step 1 bunların farkının boş olduğunu denetler.

## Dosya Yapısı (bu plan)

```
crates/jyotish-core/
  src/varsha/tajika.rs            bakış türü, deeptamsha, orb, dostluk, gündüz-gece (yeni)
  src/varsha/panchavargiya.rs     hadda, Tajika drekkana, beş kalem, bala (yeni)
  src/varsha/year_lord.rs         beş görev, üçlülük tablosu, seçim (yeni)
  src/varsha/saham.rs             formül tablosu, gece biçimi, 30° kuralı (yeni)
  src/varsha/tajika_report.rs     TajikaReport, TAJIKA_METHOD (yeni)
  src/varsha/mod.rs               beş modülün kaydı ve dışa aktarımı
  src/varsha/collect.rs           VarshaReport.tajika
  tests/tajika_golden.rs          el örneklerinin testi (yeni)
tests/golden/modules/
  varsha/panchavargiya/*.json     sekiz el örneği (yeni)
  varsha/year_lord/*.json         beş el örneği (yeni)
  varsha/saham/*.json             dört el örneği (yeni)
  varsha/REVIEW.md                Plan 28 bölümü: kurallar 11–25, T1–T8, noktalar 13–40, kayıtlar
  README.md                       bir satır ve bir paragraf
app/src-tauri/
  tests/tajika.rs                 gerçek motorla üç çapraz denetim (yeni)
app/ui/
  bindings.ts                     üretilir
  test/fixtures/delhi.json        üretilir
  varsha/TajikaSections.tsx       yıl lordu dökümü ve saham tablosu (yeni)
  varsha/TajikaSections.test.tsx  (yeni)
  panels/VarshaPanel.tsx          bölümün ve "saat bilinmiyor" notunun çizimi
  panels/VarshaPanel.test.tsx     tek satır: tablo sayısı
  i18n/{tr,en,fr}.ts              tajika bloğu
app/e2e/
  tajika.desk.spec.ts             bir akış (yeni)
```

### Kapsam

| Yol haritası maddesi | Yer |
|---|---|
| §5 (1) Tabanlar ve Tajika bakış tablosu (açı, orb, dost-düşman türü) | Task 1 (D3–D6); REVIEW T1, T2; noktalar 13–18 |
| §5 (2) Panchavargiya bala: hadda tablosu ve beş kalem | Task 2 (D7–D10); REVIEW T3–T6; noktalar 19–26 |
| §5 (3) Beş aday ve yıl lordu seçimi, eşitlik kuralları | Task 3 (D11–D14); REVIEW T7; noktalar 27–34 |
| §5 (4) El örnekleri (bala ve seçim) | Task 4 (D20) |
| §5 (5) Saham çekirdeği: formül tablosu, gündüz-gece değişimi, 30° kuralı | Task 5 (D15–D18); REVIEW T8; noktalar 35–40 |
| §5 (6) Saham el örnekleri ve REVIEW kaydı | Task 6 (D20, D21) |
| §5 (7) Panel ekleri (yıl lordu dökümü, saham tablosu), i18n | Task 7 (D22–D24, D26) |
| §5 (8) Kapılar ve elle denetim; sahibin denetimi | Task 8 |
| Y4 "doğrulanmamış tablo" notu; tabloların REVIEW'de hücre hücre yazılması | Task 6 (tablolar), Task 7 (not), Task 8 (kayıt) |
| K2 Doğum saati bilinmiyorsa lagnaya bağlı çıktı yok | Task 5 (çekirdek), Task 6 (gerçek motor), Task 7 (not) |
| §4.14 Kapsam dışı: Tajika yogaları, tri-pataki, yıllık yorum | "Bu planın kapsamadıkları" |

---

### Task 1: Tabanlar; Tajika bakış tablosu, deeptamsha, Tajika dostluğu ve gündüz-gece okuması

Yol haritası §4.14 ("Tajika bakışı") ve §5 "Plan 28" görev (1); D3–D6. Var olan hiçbir hesap değişmez: `zodiac.rs` ve `graha.rs` yalnızca okunur.

**Files:**
- Create: `crates/jyotish-core/src/varsha/tajika.rs`
- Modify: `crates/jyotish-core/src/varsha/mod.rs`
- Test: `tajika.rs` `mod tests` (6)

**Interfaces:**
- Consumes (hepsi var): `crate::graha::Graha`; `crate::zodiac::{angular_distance, normalize, Sign}`.
- Produces (`jyotish_core::varsha` yolunda):
  - `TAJIKA_GRAHAS: [Graha; 7]`, `DEEPTAMSHA_DEG: [f64; 7]`, `deeptamsha(Graha) -> Option<f64>`.
  - `TajikaAspectKind` = `OpenFriend | SecretFriend | SecretEnemy | OpenEnemy`; `tajika_aspect_kind(house: u8) -> Option<TajikaAspectKind>`; `tajika_aspect_angle(house: u8) -> Option<f64>`.
  - `TajikaRelation` = `Friend | Neutral | Enemy`; `tajika_relation(house: u8) -> TajikaRelation`.
  - `TajikaAspect { from, to, house, kind, angle, deviation, orb, within_orb }`; `tajika_aspect(from: (Graha, f64), to: (Graha, f64)) -> Option<TajikaAspect>`; `tajika_aspects(lons: &[f64; 7]) -> Vec<TajikaAspect>`.
  - `is_day_chart(lagna_lon: f64, sun_lon: f64) -> bool`.

- [ ] **Step 1: Tabanları ölç ve özel e2e portunu kur**

```bash
export PATH="$HOME/.rustup/toolchains/stable-aarch64-apple-darwin/bin:$HOME/.cargo/bin:/opt/homebrew/bin:$PATH"
git log -1 --format=%h
git status --short
rustc --version
cargo test --workspace 2>&1 | grep -E "^test result|Running"
pnpm --dir app test 2>&1 | grep -E "Test Files|Tests "
cat > app/playwright.port.config.ts <<'EOF'
// Geçici: e2e'yi özel bir portta koşturur (1420 ve 1421 başka çalışma ağaçlarınındır). Commit edilmez.
import base from "./playwright.config";

const PORT = 14328;
export default {
  ...base,
  use: { ...base.use, baseURL: `http://localhost:${PORT}` },
  webServer: { command: `pnpm exec vite --port ${PORT} --strictPort`, url: `http://localhost:${PORT}`, reuseExistingServer: false },
};
EOF
git status --short
lsof -i :14328
pnpm --dir app exec playwright test --project=e2e --config playwright.port.config.ts 2>&1 | tail -1
pnpm --dir app exec playwright test --project=visual --config playwright.port.config.ts 2>&1 | tail -1
rm -rf app/test-results app/playwright-report
lsof -i :14328
```
Expected: `698203a` (ya da ilerlemiş `main`'in ucu; `BASE` budur); ilk `git status --short` boş; `rustc 1.100.0` ya da yenisi; "Tabanlar" maddesindeki sayılar (`jyotish-core` lib `517 passed`, `varsha_golden` `3 passed`, `jyotish-desk` lib `68 passed`, `varsha` `1 passed`, `store` lib `122 passed; 0 failed; 1 ignored`); Vitest `110 passed (110)`, `1092 passed (1092)`; port dosyasından sonraki `git status --short` yine boş (dosya deponun yerel dışlama listesindedir: `.git/info/exclude`; boş değilse `app/playwright.port.config.ts` satırı çalışma ağacının ortak git dizinindeki `info/exclude` dosyasına eklenir); iki `lsof` çıktısız; e2e `42 passed`; görsel `20 passed`.

- [ ] **Step 2: Modül kaydı ve testler: sayım tablosu, ters yönden sayım, deeptamsha, iki graha arası bakış, çift listesi, gündüz-gece**

````diff
diff --git a/crates/jyotish-core/src/varsha/mod.rs b/crates/jyotish-core/src/varsha/mod.rs
index 9726ccf..8807e6e 100644
--- a/crates/jyotish-core/src/varsha/mod.rs
+++ b/crates/jyotish-core/src/varsha/mod.rs
@@ -13,6 +13,7 @@ mod collect;
 mod mudda;
 mod muntha;
 mod solar_return;
+mod tajika;
 
 pub use collect::{compute_varsha, VarshaReport, VarshaYear};
 pub use mudda::{
@@ -24,6 +25,11 @@ pub use solar_return::{
     completed_years_at, solar_return_jd, varsha_span, RETURN_BRACKET_DAYS, RETURN_RESOLUTION_DAYS,
     SIDEREAL_YEAR_DAYS,
 };
+pub use tajika::{
+    deeptamsha, is_day_chart, tajika_aspect, tajika_aspect_angle, tajika_aspect_kind,
+    tajika_aspects, tajika_relation, TajikaAspect, TajikaAspectKind, TajikaRelation,
+    DEEPTAMSHA_DEG, TAJIKA_GRAHAS,
+};
 
 /// `VarshaReport::method`: bu modüldeki okumaların kimliği.
 pub const VARSHA_METHOD: &str = "varsha.sidereal_return_v1";
````

**Yeni dosya (şimdilik yalnızca test modülü): `crates/jyotish-core/src/varsha/tajika.rs`**

````rust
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
````

- [ ] **Step 3: Testlerin derlenmediğini gör**

```bash
cargo test -p jyotish-core --lib varsha::tajika 2>&1 | grep -E "^error" | head -3
```
Expected: `error[E0432]` ya da `error[E0425]` (`tajika_aspect_kind` ve ötekiler yok).

- [ ] **Step 4: Tablo ve fonksiyonlar**

**Dosyanın başına eklenir (test bloğunun üstüne, arada bir boş satır): `crates/jyotish-core/src/varsha/tajika.rs`**

````rust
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
````

- [ ] **Step 5: Testler ve kapılar**

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings 2>&1 | tail -1
cargo test -p jyotish-core --lib varsha::tajika 2>&1 | grep -E "^test result"
cargo test --workspace 2>&1 | grep -E "^test result" | grep -vc "ok\."
cargo test -p jyotish-core --lib 2>&1 | grep -E "^test result"
pnpm --dir app test 2>&1 | grep -E "Test Files|Tests "
pnpm --dir app build 2>&1 | grep "✓ built"
```
Expected: fmt çıktısız; clippy `Finished`; `6 passed`; sayaç `0`; `523 passed`; Vitest `110 passed (110)`, `1092 passed (1092)`; `✓ built`.

- [ ] **Step 6: Commit**

```bash
git add crates/jyotish-core/src/varsha/mod.rs crates/jyotish-core/src/varsha/tajika.rs
git diff --cached --stat
git diff --cached -U0 -- . ':!app/ui/test/fixtures/delhi.json' | grep '^+' | grep -v '^+++' | grep -inE 'k(a|ā|aa)la|\bcala\b'
git commit -m "feat(core): Tajika aspect table, deeptamsha orbs and the day or night reading of a chart" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
git status --short
```
Expected: iki dosya; yasaklı ad taraması çıktısız; `git status --short` boş.

---

### Task 2: Panchavargiya bala: hadda tablosu, Tajika drekkana lordları ve beş kalem

Yol haritası §4.14 ("panchavargiya bala") ve §5 görev (2); D6–D10. `dignity.rs` (`sign_lord`, `debilitation_point`) ve `varga.rs` (`varga_position`) yalnızca okunur.

**Files:**
- Create: `crates/jyotish-core/src/varsha/panchavargiya.rs`
- Modify: `crates/jyotish-core/src/varsha/mod.rs`
- Test: `panchavargiya.rs` `mod tests` (7)

**Interfaces:**
- Consumes: `crate::dignity::{debilitation_point, sign_lord}`; `crate::varga::{varga_position, Varga}`; `crate::zodiac::{angular_distance, deg_in_sign, Sign}`; Task 1: `tajika_relation`, `TajikaRelation`, `TAJIKA_GRAHAS`.
- Produces (`jyotish_core::varsha` yolunda):
  - `HADDA: [[(Graha, u8); 5]; 12]` (lord, bitiş derecesi); `hadda_lord(sign: Sign, deg: f64) -> Graha`.
  - `TAJIKA_DREKKANA: [[Graha; 3]; 12]`; `tajika_drekkana_lord(sign: Sign, deg: f64) -> Graha`.
  - `PANCHAVARGIYA_MAX: [f64; 5]` = `[30, 20, 15, 10, 5]`; `PANCHAVARGIYA_DIVISOR: f64 = 4.0`.
  - `PanchaStanding` = `Own | Friend | Neutral | Enemy` (`share()`: 1, 0,75, 0,5, 0,25); `PanchaPart { lord, standing, points }`.
  - `PanchavargiyaBala { graha, kshetra: PanchaPart, uccha: f64, hadda: PanchaPart, drekkana: PanchaPart, navamsha: PanchaPart, total, bala }`.
  - `uccha_points(graha: Graha, lon: f64) -> Option<f64>`; `panchavargiya_bala(lons: &[f64; 7]) -> [PanchavargiyaBala; 7]`.

- [ ] **Step 1: Modül kaydı ve testler: hadda tablosunun biçimi ve ikinci yazımı, sınırlar, drekkana sırası, kalem payları, uccha, elle türetilmiş iki bala, sınır taraması**

Testteki `WIDTHS` tablosu hadda dilimlerinin genişlikleridir ve `HADDA`'dan ayrı yazılmıştır (ikinci yazım); bir hücre değişirse ikisi birlikte ve REVIEW'in T5 tablosuyla birlikte değişir.

````diff
diff --git a/crates/jyotish-core/src/varsha/mod.rs b/crates/jyotish-core/src/varsha/mod.rs
index 8807e6e..bf5707a 100644
--- a/crates/jyotish-core/src/varsha/mod.rs
+++ b/crates/jyotish-core/src/varsha/mod.rs
@@ -12,6 +12,7 @@
 mod collect;
 mod mudda;
 mod muntha;
+mod panchavargiya;
 mod solar_return;
 mod tajika;
 
@@ -21,6 +22,10 @@ pub use mudda::{
     MUDDA_OFFSET, MUDDA_ORDER, MUDDA_TOTAL_DAYS,
 };
 pub use muntha::{muntha_sign, year_facts, Muntha, YearFacts};
+pub use panchavargiya::{
+    hadda_lord, panchavargiya_bala, tajika_drekkana_lord, uccha_points, PanchaPart, PanchaStanding,
+    PanchavargiyaBala, HADDA, PANCHAVARGIYA_DIVISOR, PANCHAVARGIYA_MAX, TAJIKA_DREKKANA,
+};
 pub use solar_return::{
     completed_years_at, solar_return_jd, varsha_span, RETURN_BRACKET_DAYS, RETURN_RESOLUTION_DAYS,
     SIDEREAL_YEAR_DAYS,
````

**Yeni dosya (şimdilik yalnızca test modülü): `crates/jyotish-core/src/varsha/panchavargiya.rs`**

````rust
#[cfg(test)]
mod tests {
    use super::*;

    /// İkinci yazım: hadda dilimlerinin genişlikleri (derece), tablodan ayrı yazılmıştır.
    const WIDTHS: [[u8; 5]; 12] = [
        [6, 6, 8, 5, 5],
        [8, 6, 8, 5, 3],
        [6, 6, 5, 7, 6],
        [7, 6, 6, 7, 4],
        [6, 5, 7, 6, 6],
        [7, 10, 4, 7, 2],
        [6, 8, 7, 7, 2],
        [7, 4, 8, 5, 6],
        [12, 5, 4, 5, 4],
        [7, 7, 8, 4, 4],
        [7, 6, 7, 5, 5],
        [12, 4, 3, 9, 2],
    ];

    #[test]
    fn the_hadda_table_fills_every_sign_with_the_five_lords() {
        let mut degrees = [0_u32; 9];
        for (s, row) in HADDA.iter().enumerate() {
            let mut from = 0;
            let mut lords = Vec::new();
            for (c, (lord, end)) in row.iter().enumerate() {
                assert!(*end > from, "sign {s} cell {c}: ends must grow");
                assert_eq!(end - from, WIDTHS[s][c], "sign {s} cell {c}: width");
                degrees[*lord as usize] += u32::from(end - from);
                lords.push(*lord);
                from = *end;
            }
            assert_eq!(from, 30, "sign {s}: the last cell ends at 30");
            // Her burçta beş lordun her biri bir kez; Güneş ve Ay yoktur.
            lords.sort();
            assert_eq!(lords, [Mars, Mercury, Jupiter, Venus, Saturn], "sign {s}");
        }
        // Lord başına toplam derece (Güneş … Satürn); zodyağın tamamı 360°'dir.
        assert_eq!(degrees[..7], [0, 0, 67, 76, 78, 83, 56]);
        assert_eq!(degrees.iter().sum::<u32>(), 360);
    }

    #[test]
    fn the_hadda_lord_is_read_with_the_end_outside() {
        // Koç: Jüpiter 0–6, Venüs 6–12, Merkür 12–20, Mars 20–25, Satürn 25–30.
        assert_eq!(hadda_lord(Sign::Aries, 0.0), Jupiter);
        assert_eq!(hadda_lord(Sign::Aries, 5.999), Jupiter);
        assert_eq!(hadda_lord(Sign::Aries, 6.0), Venus);
        assert_eq!(hadda_lord(Sign::Aries, 19.999), Mercury);
        assert_eq!(hadda_lord(Sign::Aries, 20.0), Mars);
        assert_eq!(hadda_lord(Sign::Aries, 25.0), Saturn);
        assert_eq!(hadda_lord(Sign::Aries, 29.999), Saturn);
        // Aslan 16°: Jüpiter 0–6, Venüs 6–11, Satürn 11–18.
        assert_eq!(hadda_lord(Sign::Leo, 16.0), Saturn);
        // Balık: Venüs 0–12, Jüpiter 12–16, Merkür 16–19, Mars 19–28, Satürn 28–30.
        assert_eq!(hadda_lord(Sign::Pisces, 27.0), Mars);
        assert_eq!(hadda_lord(Sign::Pisces, 28.0), Saturn);
        // Burç içi derece 30'dan küçüktür; taşan değer son dilime düşer.
        assert_eq!(hadda_lord(Sign::Taurus, 30.0), Mars);
    }

    #[test]
    fn the_tajika_drekkana_lords_repeat_one_order_of_seven() {
        // İkinci yazım: otuz altı dilim tek bir yedili sırayı yineler.
        let order = [Mars, Sun, Venus, Mercury, Moon, Saturn, Jupiter];
        for (s, row) in TAJIKA_DREKKANA.iter().enumerate() {
            for (d, lord) in row.iter().enumerate() {
                assert_eq!(*lord, order[(s * 3 + d) % 7], "sign {s} part {d}");
            }
        }
        assert_eq!(tajika_drekkana_lord(Sign::Aries, 0.0), Mars);
        assert_eq!(tajika_drekkana_lord(Sign::Aries, 9.999), Mars);
        assert_eq!(tajika_drekkana_lord(Sign::Aries, 10.0), Sun);
        assert_eq!(tajika_drekkana_lord(Sign::Aries, 20.0), Venus);
        assert_eq!(tajika_drekkana_lord(Sign::Leo, 16.0), Jupiter);
        assert_eq!(tajika_drekkana_lord(Sign::Pisces, 29.999), Mars);
        assert_eq!(tajika_drekkana_lord(Sign::Pisces, 30.0), Mars);
    }

    #[test]
    fn the_share_of_a_part_follows_the_standing_of_its_lord() {
        // Kalem × durum: tam, dörtte üç, yarım, çeyrek.
        let table: Vec<Vec<f64>> = [
            PanchaStanding::Own,
            PanchaStanding::Friend,
            PanchaStanding::Neutral,
            PanchaStanding::Enemy,
        ]
        .into_iter()
        .map(|s| [30.0, 15.0, 10.0, 5.0].map(|max| max * s.share()).to_vec())
        .collect();
        assert_eq!(
            table,
            [
                [30.0, 15.0, 10.0, 5.0],
                [22.5, 11.25, 7.5, 3.75],
                [15.0, 7.5, 5.0, 2.5],
                [7.5, 3.75, 2.5, 1.25],
            ]
        );
        assert_eq!(PANCHAVARGIYA_MAX.iter().sum::<f64>(), 80.0);
        assert_eq!(
            PANCHAVARGIYA_MAX.iter().sum::<f64>() / PANCHAVARGIYA_DIVISOR,
            20.0
        );
    }

    #[test]
    fn uccha_points_grow_from_the_fall_to_the_exaltation() {
        // Güneş: yücelme Koç 10°, düşüş Terazi 10° (190°).
        assert_eq!(uccha_points(Sun, 10.0), Some(20.0));
        assert_eq!(uccha_points(Sun, 190.0), Some(0.0));
        // Yengeç 10° (100°) ve Oğlak 10° (280°) düşüşten 90° uzaktadır: 10 puan.
        assert_eq!(uccha_points(Sun, 100.0), Some(10.0));
        assert_eq!(uccha_points(Sun, 280.0), Some(10.0));
        // Jüpiter: düşüş Oğlak 5° (275°); Aslan 16° (136°) 139° uzaktadır: 139 ÷ 9.
        assert!((uccha_points(Jupiter, 136.0).unwrap() - 139.0 / 9.0).abs() < 1e-12);
        // Her graha derin yücelmesinde 20 alır.
        for (graha, lon) in [
            (Moon, 33.0),
            (Mars, 298.0),
            (Mercury, 165.0),
            (Jupiter, 95.0),
            (Venus, 357.0),
            (Saturn, 200.0),
        ] {
            assert_eq!(uccha_points(graha, lon), Some(20.0), "{graha:?}");
        }
        assert_eq!(uccha_points(Graha::Rahu, 10.0), None);
    }

    #[test]
    fn the_bala_of_a_graha_is_the_sum_of_five_parts_over_four() {
        // Güneş Koç 10°, Ay Boğa 3°, Mars Akrep 5°, Merkür Koç 20°, Jüpiter Aslan 16°,
        // Venüs Balık 27°, Satürn Kova 10°.
        let lons = [10.0, 33.0, 215.0, 20.0, 136.0, 357.0, 310.0];
        let all = panchavargiya_bala(&lons);
        assert_eq!(all.map(|b| b.graha), TAJIKA_GRAHAS);
        // Jüpiter, Aslan 16°:
        //   kshetra: Aslan'ın lordu Güneş Koç'ta; Aslan'dan Koç 9. burç: dost → 22,5.
        //   uccha: düşüş Oğlak 5° (275°); 275 − 136 = 139° → 139 ÷ 9 = 15,4444.
        //   hadda: Aslan 11–18 Satürn; Satürn Kova'da, Aslan'dan 7. burç: düşman → 3,75.
        //   drekkana: Aslan'ın ikinci dilimi Jüpiter: kendi dilimi → 10.
        //   navamsha: Aslan 16° beşinci navamsha; Aslan sabit burçtur, sayım dokuzuncusu
        //     Koç'tan başlar: beşincisi Aslan; lordu Güneş: dost → 3,75.
        //   toplam 55,4444; bala 13,8611.
        let jupiter = all[4];
        assert_eq!(
            jupiter.kshetra,
            PanchaPart {
                lord: Sun,
                standing: PanchaStanding::Friend,
                points: 22.5
            }
        );
        assert_eq!(
            jupiter.hadda,
            PanchaPart {
                lord: Saturn,
                standing: PanchaStanding::Enemy,
                points: 3.75
            }
        );
        assert_eq!(
            jupiter.drekkana,
            PanchaPart {
                lord: Jupiter,
                standing: PanchaStanding::Own,
                points: 10.0
            }
        );
        assert_eq!(
            jupiter.navamsha,
            PanchaPart {
                lord: Sun,
                standing: PanchaStanding::Friend,
                points: 3.75
            }
        );
        assert!((jupiter.uccha - 139.0 / 9.0).abs() < 1e-12);
        assert!((jupiter.total - (40.0 + 139.0 / 9.0)).abs() < 1e-12);
        assert!((jupiter.bala - (10.0 + 139.0 / 36.0)).abs() < 1e-12);
        // Güneş Koç 10°: derin yücelme (20). Burcun lordu Mars Akrep'te, Koç'tan 8. burç: nötr
        // → 15. Hadda Koç 6–12 Venüs; Venüs Balık'ta, Koç'tan 12. burç: nötr → 7,5. Drekkana
        // Koç'un ikinci dilimi Güneş: kendi → 10. Navamsha: Koç 10° dördüncü navamsha, Koç'tan
        // dördüncü burç Yengeç; lordu Ay Boğa'da, Koç'tan 2. burç: nötr → 2,5. Toplam 55; bala
        // 13,75.
        let sun = all[0];
        assert_eq!(
            (
                sun.kshetra.points,
                sun.uccha,
                sun.hadda.points,
                sun.drekkana.points,
                sun.navamsha.points
            ),
            (15.0, 20.0, 7.5, 10.0, 2.5)
        );
        assert_eq!((sun.total, sun.bala), (55.0, 13.75));
        assert_eq!(
            (sun.hadda.lord, sun.navamsha.lord),
            (Venus, Moon),
            "the sun and the moon never hold their own hadda"
        );
    }

    #[test]
    fn every_bala_stays_inside_its_bounds() {
        // Yedi grahayı zodyak boyunca kaydıran tarama: kalemler ve toplam sınırların içindedir.
        for step in 0..360 {
            let lons: [f64; 7] = std::array::from_fn(|i| {
                (step as f64 * (i as f64 + 1.0) * 1.7 + i as f64 * 51.0) % 360.0
            });
            for b in panchavargiya_bala(&lons) {
                assert!((7.5..=30.0).contains(&b.kshetra.points));
                assert!((0.0..=20.0).contains(&b.uccha));
                assert!((3.75..=15.0).contains(&b.hadda.points));
                assert!((2.5..=10.0).contains(&b.drekkana.points));
                assert!((1.25..=5.0).contains(&b.navamsha.points));
                assert!((b.bala * 4.0 - b.total).abs() < 1e-12);
                assert!(b.bala > 3.0 && b.bala <= 20.0);
                // Güneş ve Ay hadda lordu olamaz.
                assert!(!matches!(b.hadda.lord, Sun | Moon));
            }
        }
    }
}
````

- [ ] **Step 2: Testlerin derlenmediğini gör**

```bash
cargo test -p jyotish-core --lib varsha::panchavargiya 2>&1 | grep -E "^error" | head -3
```
Expected: `error[E0432]` ya da `error[E0425]` (`HADDA`, `panchavargiya_bala` yok).

- [ ] **Step 3: Tablolar ve hesap**

**Dosyanın başına eklenir (test bloğunun üstüne, arada bir boş satır): `crates/jyotish-core/src/varsha/panchavargiya.rs`**

````rust
//! Panchavargiya bala (yol haritası §4.14, Plan 28): yıllık haritada yedi grahanın beş kalemlik
//! puanı. Kalemler ve en büyük puanları: kshetra (burç) 30, uccha (yücelme) 20, hadda 15,
//! drekkana 10, navamsha 5; toplam 80 üzerindendir ve dörde bölünerek 20 üzerinden yazılır.
//! Dört kalemde puan, dilimin lordunun grahaya durumundan okunur: kendi dilimi tam puan, dostun
//! dilimi dörtte üç, nötrün yarım, düşmanın çeyrek. Durum Tajika dostluğudur ve yıllık haritadaki
//! burç sayımından gelir (`tajika_relation`). Uccha puanı düşüş noktasından uzaklıkla doğrusal
//! büyür.
//!
//! Hadda tablosu, Tajika drekkana lordları ve kalem puanları bellekten aktarılmıştır ve sahibin
//! basılı kaynak onayını bekler (`tests/golden/modules/varsha/REVIEW.md`). Puan bir hüküm
//! değildir: modül yalnızca sayıyı ve dayandığı lordu döner. Boylamlar rasi çerçevesindedir (K5).

use serde::{Deserialize, Serialize};

use crate::dignity::{debilitation_point, sign_lord};
use crate::graha::Graha;
use crate::varga::{varga_position, Varga};
use crate::zodiac::{angular_distance, deg_in_sign, Sign};

use super::tajika::{tajika_relation, TajikaRelation, TAJIKA_GRAHAS};

use Graha::{Jupiter, Mars, Mercury, Moon, Saturn, Sun, Venus};

/// Hadda tablosu: burç başına beş dilim, her dilim (lord, bitiş derecesi). Dilim, önceki dilimin
/// bitişinden kendi bitişine dek sürer (bitiş dışarıda); son dilim 30°'de biter. Güneş'in ve
/// Ay'ın haddası yoktur.
pub const HADDA: [[(Graha, u8); 5]; 12] = [
    // Koç
    [
        (Jupiter, 6),
        (Venus, 12),
        (Mercury, 20),
        (Mars, 25),
        (Saturn, 30),
    ],
    // Boğa
    [
        (Venus, 8),
        (Mercury, 14),
        (Jupiter, 22),
        (Saturn, 27),
        (Mars, 30),
    ],
    // İkizler
    [
        (Mercury, 6),
        (Venus, 12),
        (Jupiter, 17),
        (Mars, 24),
        (Saturn, 30),
    ],
    // Yengeç
    [
        (Mars, 7),
        (Venus, 13),
        (Mercury, 19),
        (Jupiter, 26),
        (Saturn, 30),
    ],
    // Aslan
    [
        (Jupiter, 6),
        (Venus, 11),
        (Saturn, 18),
        (Mercury, 24),
        (Mars, 30),
    ],
    // Başak
    [
        (Mercury, 7),
        (Venus, 17),
        (Jupiter, 21),
        (Mars, 28),
        (Saturn, 30),
    ],
    // Terazi
    [
        (Saturn, 6),
        (Mercury, 14),
        (Jupiter, 21),
        (Venus, 28),
        (Mars, 30),
    ],
    // Akrep
    [
        (Mars, 7),
        (Venus, 11),
        (Mercury, 19),
        (Jupiter, 24),
        (Saturn, 30),
    ],
    // Yay
    [
        (Jupiter, 12),
        (Venus, 17),
        (Mercury, 21),
        (Mars, 26),
        (Saturn, 30),
    ],
    // Oğlak
    [
        (Mercury, 7),
        (Jupiter, 14),
        (Venus, 22),
        (Saturn, 26),
        (Mars, 30),
    ],
    // Kova
    [
        (Mercury, 7),
        (Venus, 13),
        (Jupiter, 20),
        (Mars, 25),
        (Saturn, 30),
    ],
    // Balık
    [
        (Venus, 12),
        (Jupiter, 16),
        (Mercury, 19),
        (Mars, 28),
        (Saturn, 30),
    ],
];

/// Burç içi `deg` derecesinin hadda lordu.
pub fn hadda_lord(sign: Sign, deg: f64) -> Graha {
    let row = &HADDA[sign.index()];
    row.iter()
        .find(|(_, end)| deg < f64::from(*end))
        .unwrap_or(&row[4])
        .0
}

/// Tajika drekkana lordları: burç başına üç on derecelik dilim. Otuz altı dilim Koç'un ilk
/// diliminden başlayarak Mars, Güneş, Venüs, Merkür, Ay, Satürn, Jüpiter sırasını yineler.
pub const TAJIKA_DREKKANA: [[Graha; 3]; 12] = [
    [Mars, Sun, Venus],
    [Mercury, Moon, Saturn],
    [Jupiter, Mars, Sun],
    [Venus, Mercury, Moon],
    [Saturn, Jupiter, Mars],
    [Sun, Venus, Mercury],
    [Moon, Saturn, Jupiter],
    [Mars, Sun, Venus],
    [Mercury, Moon, Saturn],
    [Jupiter, Mars, Sun],
    [Venus, Mercury, Moon],
    [Saturn, Jupiter, Mars],
];

/// Burç içi `deg` derecesinin Tajika drekkana lordu.
pub fn tajika_drekkana_lord(sign: Sign, deg: f64) -> Graha {
    TAJIKA_DREKKANA[sign.index()][((deg / 10.0) as usize).min(2)]
}

/// Kalemlerin en büyük puanı: kshetra, uccha, hadda, drekkana, navamsha.
pub const PANCHAVARGIYA_MAX: [f64; 5] = [30.0, 20.0, 15.0, 10.0, 5.0];

/// Toplamın (80) bölündüğü sayı: bala 20 üzerinden yazılır.
pub const PANCHAVARGIYA_DIVISOR: f64 = 4.0;

/// Dilimin lordunun grahaya durumu.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub enum PanchaStanding {
    /// Lord grahanın kendisidir.
    Own,
    Friend,
    Neutral,
    Enemy,
}

impl PanchaStanding {
    /// Kalemin en büyük puanından alınan pay: tam, dörtte üç, yarım, çeyrek.
    pub fn share(self) -> f64 {
        match self {
            Self::Own => 1.0,
            Self::Friend => 0.75,
            Self::Neutral => 0.5,
            Self::Enemy => 0.25,
        }
    }
}

/// Lorda bağlı bir kalem: dilimin lordu, grahaya durumu ve puanı.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct PanchaPart {
    pub lord: Graha,
    pub standing: PanchaStanding,
    pub points: f64,
}

/// Bir grahanın panchavargiya balası.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct PanchavargiyaBala {
    pub graha: Graha,
    /// Burç lordundan, en çok 30.
    pub kshetra: PanchaPart,
    /// Düşüş noktasından uzaklık ÷ 9, en çok 20.
    pub uccha: f64,
    /// Hadda lordundan, en çok 15.
    pub hadda: PanchaPart,
    /// Tajika drekkana lordundan, en çok 10.
    pub drekkana: PanchaPart,
    /// Navamsha burcunun lordundan, en çok 5.
    pub navamsha: PanchaPart,
    /// Beş kalemin toplamı, en çok 80.
    pub total: f64,
    /// `total ÷ 4`, en çok 20.
    pub bala: f64,
}

/// Uccha puanı: grahanın derin düşüş noktasından açısal uzaklığı (en çok 180°) ÷ 9. Derin
/// yücelmede 20, derin düşüşte 0. Düğümler için `None`.
pub fn uccha_points(graha: Graha, lon: f64) -> Option<f64> {
    let (sign, deg) = debilitation_point(graha)?;
    let fall = sign.index() as f64 * 30.0 + deg;
    Some(angular_distance(lon, fall) / 9.0)
}

/// Yedi grahanın panchavargiya balası; `lons`, `TAJIKA_GRAHAS` sırasında rasi çerçevesindeki
/// boylamlardır. Sonuç aynı sıradadır.
pub fn panchavargiya_bala(lons: &[f64; 7]) -> [PanchavargiyaBala; 7] {
    let signs = lons.map(Sign::of);
    std::array::from_fn(|i| {
        let graha = TAJIKA_GRAHAS[i];
        let deg = deg_in_sign(lons[i]);
        let part = |lord: Graha, max: f64| {
            let standing = if lord == graha {
                PanchaStanding::Own
            } else {
                match tajika_relation(signs[lord as usize].house_from(signs[i])) {
                    TajikaRelation::Friend => PanchaStanding::Friend,
                    TajikaRelation::Neutral => PanchaStanding::Neutral,
                    TajikaRelation::Enemy => PanchaStanding::Enemy,
                }
            };
            PanchaPart {
                lord,
                standing,
                points: max * standing.share(),
            }
        };
        let [k, _, h, d, n] = PANCHAVARGIYA_MAX;
        let kshetra = part(sign_lord(signs[i]), k);
        let uccha = uccha_points(graha, lons[i]).unwrap_or(0.0);
        let hadda = part(hadda_lord(signs[i], deg), h);
        let drekkana = part(tajika_drekkana_lord(signs[i], deg), d);
        let navamsha = part(sign_lord(varga_position(Varga::D9, lons[i]).0), n);
        let total = kshetra.points + uccha + hadda.points + drekkana.points + navamsha.points;
        PanchavargiyaBala {
            graha,
            kshetra,
            uccha,
            hadda,
            drekkana,
            navamsha,
            total,
            bala: total / PANCHAVARGIYA_DIVISOR,
        }
    })
}
````

- [ ] **Step 4: Testler ve kapılar**

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings 2>&1 | tail -1
cargo test -p jyotish-core --lib varsha::panchavargiya 2>&1 | grep -E "^test result"
cargo test --workspace 2>&1 | grep -E "^test result" | grep -vc "ok\."
cargo test -p jyotish-core --lib 2>&1 | grep -E "^test result"
pnpm --dir app test 2>&1 | grep -E "Test Files|Tests "
pnpm --dir app build 2>&1 | grep "✓ built"
```
Expected: fmt çıktısız; clippy `Finished`; `7 passed`; sayaç `0`; `530 passed`; Vitest `110 passed (110)`, `1092 passed (1092)`; `✓ built`. Elle türetilmiş Jüpiter (bala 13,8611) ve Güneş (bala 13,75) örnekleri ilk koşuda geçmelidir; geçmezse önce test yorumundaki türetme yeniden okunur, beklenen değer motora uydurulmaz.

- [ ] **Step 5: Commit**

```bash
git add crates/jyotish-core/src/varsha/mod.rs crates/jyotish-core/src/varsha/panchavargiya.rs
git diff --cached --stat
git diff --cached -U0 -- . ':!app/ui/test/fixtures/delhi.json' | grep '^+' | grep -v '^+++' | grep -inE 'k(a|ā|aa)la|\bcala\b'
git commit -m "feat(core): panchavargiya bala with the hadda table and the Tajika drekkana lords" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
git status --short
```
Expected: iki dosya; yasaklı ad taraması çıktısız; `git status --short` boş.

---

### Task 3: Yıl lordu: beş görev, üçlülük tablosu, seçim ve eşitlik kuralları

Yol haritası §4.14 ("yıl lordu") ve §5 görev (3); D11–D14. `muntha.rs` (`YearFacts`) yalnızca okunur.

**Files:**
- Create: `crates/jyotish-core/src/varsha/year_lord.rs`
- Modify: `crates/jyotish-core/src/varsha/mod.rs`
- Test: `year_lord.rs` `mod tests` (5)

**Interfaces:**
- Consumes: `crate::dignity::sign_lord`; Plan 27: `YearFacts` (`muntha.lord`, `natal_lagna_lord`, `lagna_lord`, `lagna_sign`); Task 1: `tajika_aspect_kind`, `TajikaAspectKind`; Task 2: `panchavargiya_bala`, `PanchavargiyaBala`.
- Produces (`jyotish_core::varsha` yolunda):
  - `YearOffice` = `MunthaLord | NatalLagnaLord | AnnualLagnaLord | TrirashiLord | DayNightLord` (`YearOffice::ALL`: görev sırası).
  - `TRIRASHI_LORDS: [(Graha, Graha); 12]` (gündüz, gece); `trirashi_lord(annual_lagna: Sign, day: bool) -> Graha`; `day_night_lord(sun_sign: Sign, moon_sign: Sign, day: bool) -> Graha`.
  - `YearLordCandidate { graha, offices: Vec<YearOffice>, bala: PanchavargiyaBala, lagna_house: u8, lagna_aspect: Option<TajikaAspectKind> }`.
  - `YearLordRule` = `Strongest | MoreOffices | OfficeOrder | MunthaLord`; `YearLord { candidates, lord, rule }`.
  - `year_lord(facts: &YearFacts, lons: &[f64; 7], day: bool) -> YearLord`.

- [ ] **Step 1: Modül kaydı ve testler: üçlülük tablosunun element kuralıyla ikinci yazımı, gün-gece lordu, seçimin dört dalı, adayların toplanması ve elle türetilmiş bir yıl**

Seçim testleri özel `choose` fonksiyonunu sentetik adaylarla sınar (eşit bala gerçek konumlarla kurulamaz: D20).

````diff
diff --git a/crates/jyotish-core/src/varsha/mod.rs b/crates/jyotish-core/src/varsha/mod.rs
index bf5707a..4cb1eb6 100644
--- a/crates/jyotish-core/src/varsha/mod.rs
+++ b/crates/jyotish-core/src/varsha/mod.rs
@@ -15,6 +15,7 @@ mod muntha;
 mod panchavargiya;
 mod solar_return;
 mod tajika;
+mod year_lord;
 
 pub use collect::{compute_varsha, VarshaReport, VarshaYear};
 pub use mudda::{
@@ -35,6 +36,10 @@ pub use tajika::{
     tajika_aspects, tajika_relation, TajikaAspect, TajikaAspectKind, TajikaRelation,
     DEEPTAMSHA_DEG, TAJIKA_GRAHAS,
 };
+pub use year_lord::{
+    day_night_lord, trirashi_lord, year_lord, YearLord, YearLordCandidate, YearLordRule,
+    YearOffice, TRIRASHI_LORDS,
+};
 
 /// `VarshaReport::method`: bu modüldeki okumaların kimliği.
 pub const VARSHA_METHOD: &str = "varsha.sidereal_return_v1";
````

**Yeni dosya (şimdilik yalnızca test modülü): `crates/jyotish-core/src/varsha/year_lord.rs`**

````rust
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
````

- [ ] **Step 2: Testlerin derlenmediğini gör**

```bash
cargo test -p jyotish-core --lib varsha::year_lord 2>&1 | grep -E "^error" | head -3
```
Expected: `error[E0432]` ya da `error[E0425]` (`TRIRASHI_LORDS`, `year_lord`, `choose` yok).

- [ ] **Step 3: Tablo, adaylar ve seçim**

**Dosyanın başına eklenir (test bloğunun üstüne, arada bir boş satır): `crates/jyotish-core/src/varsha/year_lord.rs`**

````rust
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
````

- [ ] **Step 4: Testler ve kapılar**

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings 2>&1 | tail -1
cargo test -p jyotish-core --lib varsha::year_lord 2>&1 | grep -E "^test result"
cargo test --workspace 2>&1 | grep -E "^test result" | grep -vc "ok\."
cargo test -p jyotish-core --lib 2>&1 | grep -E "^test result"
pnpm --dir app test 2>&1 | grep -E "Test Files|Tests "
pnpm --dir app build 2>&1 | grep "✓ built"
```
Expected: fmt çıktısız; clippy `Finished`; `5 passed`; sayaç `0`; `535 passed`; Vitest `110 passed (110)`, `1092 passed (1092)`; `✓ built`. Sayaç `1` yazarsa ve düşen test `modules`'ün süre iddiasıysa "Bütçe testleri yük altında düşebilir" maddesi uygulanır.

- [ ] **Step 5: Commit**

```bash
git add crates/jyotish-core/src/varsha/mod.rs crates/jyotish-core/src/varsha/year_lord.rs
git diff --cached --stat
git diff --cached -U0 -- . ':!app/ui/test/fixtures/delhi.json' | grep '^+' | grep -v '^+++' | grep -inE 'k(a|ā|aa)la|\bcala\b'
git commit -m "feat(core): year lord from the five offices, the trirashi table and the tie rules" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
git status --short
```
Expected: iki dosya; yasaklı ad taraması çıktısız; `git status --short` boş.

---

### Task 4: El örnekleri: panchavargiya bala ve yıl lordu seçimi

Yol haritası §5 görev (4); İM spec §13, K9; D20. On üç JSON dosyası ve bir test dosyası; motor kodu değişmez. Beklenen değerler bu plan yazılırken motorun kaynağından ayrı bir türetmeyle kural metninden üretilmiştir; dosyalar aşağıda tam içerikle verilir ve **motor çıktısına bakılarak değiştirilmez**. Dört sentetik harita kullanılır (boylamlar sidereal sayılır): yedi grahanın altısı derin yücelmeye yakın bir harita, hepsi derin düşüşte bir harita, kesirli dereceli sıradan bir harita ve hiçbir adayın lagnaya bakmadığı bir harita.

**Files:**
- Create: `tests/golden/modules/varsha/panchavargiya/*.json` (8), `tests/golden/modules/varsha/year_lord/*.json` (5), `crates/jyotish-core/tests/tajika_golden.rs`
- Test: `tajika_golden.rs` (3)

**Interfaces:**
- Consumes: Task 1–3'ün `jyotish_core::varsha` adları; Plan 27: `year_facts`; `jyotish_core::{Graha, Sign}`.
- Produces: el örneği biçimi. `panchavargiya/`: `input { lons: [7], graha }`, `expected { kshetra, uccha, hadda, drekkana, navamsha, total, bala }`. `year_lord/`: `input { natal_lagna_lon, annual_lagna_lon, age, lons }`, `expected { day, holders: [5], candidates: [{ graha, offices, bala, lagna_house, lagna_aspect }], lord, rule }`. Puanlar altı ondalığa yuvarlanmıştır; test toleransı 10⁻⁶'dır.

- [ ] **Step 1: Sekiz bala örneği**

**Yeni dosya: `tests/golden/modules/varsha/panchavargiya/jupiter-friend-sign-enemy-hadda-own-drekkana.json`**

````json
{
  "id": "jupiter-friend-sign-enemy-hadda-own-drekkana",
  "source": "hand",
  "rule_ref": "Tajika yıllık harita: panchavargiya bala (alıntı yapılmaz); okuma kuralları ve tablolar varsha/REVIEW.md",
  "derivation": [
    "Harita (sidereal sayılan boylamlar): Güneş Koç 10°, Ay Boğa 3°, Mars Akrep 5°, Merkür Koç 20°, Jüpiter Aslan 16°, Venüs Balık 27°, Satürn Kova 10°.",
    "Jüpiter 136° ÷ 30° → Aslan 16°.",
    "Kshetra: Aslan burcunun lordu Güneş; Güneş Koç burcunda, Aslan burcundan 9. burç: dost → 30 × 0,75 = 22,5.",
    "Uccha: derin düşüş Oğlak 5° (275°); uzaklık 139° ÷ 9 = 15,4444.",
    "Hadda: Aslan 11°–18° dilimi Satürn; Satürn Kova burcunda, Aslan burcundan 7. burç: düşman → 15 × 0,25 = 3,75.",
    "Drekkana: Aslan burcunun 2. on dereceliği, zodyağın 14. dilimi: Jüpiter; grahanın kendisi → 10 × 1 = 10.",
    "Navamsha: 5. navamsha Aslan, lordu Güneş; Güneş Koç burcunda, Aslan burcundan 9. burç: dost → 5 × 0,75 = 3,75.",
    "Toplam 55,4444; bala = toplam ÷ 4 = 13,8611."
  ],
  "input": {
    "lons": [10.0, 33.0, 215.0, 20.0, 136.0, 357.0, 310.0],
    "graha": "Jupiter"
  },
  "expected": {
    "kshetra": {"lord": "Sun", "standing": "Friend", "points": 22.5},
    "uccha": 15.444444,
    "hadda": {"lord": "Saturn", "standing": "Enemy", "points": 3.75},
    "drekkana": {"lord": "Jupiter", "standing": "Own", "points": 10.0},
    "navamsha": {"lord": "Sun", "standing": "Friend", "points": 3.75},
    "total": 55.444444,
    "bala": 13.861111
  }
}
````

**Yeni dosya: `tests/golden/modules/varsha/panchavargiya/mars-deep-fall-enemy-sign.json`**

````json
{
  "id": "mars-deep-fall-enemy-sign",
  "source": "hand",
  "rule_ref": "Tajika yıllık harita: panchavargiya bala (alıntı yapılmaz); okuma kuralları ve tablolar varsha/REVIEW.md",
  "derivation": [
    "Harita (sidereal sayılan boylamlar): Güneş Terazi 10°, Ay Akrep 3°, Mars Yengeç 28°, Merkür Balık 15°, Jüpiter Oğlak 5°, Venüs Başak 27°, Satürn Koç 20°.",
    "Mars 118° ÷ 30° → Yengeç 28°.",
    "Kshetra: Yengeç burcunun lordu Ay; Ay Akrep burcunda, Yengeç burcundan 5. burç: dost → 30 × 0,75 = 22,5.",
    "Uccha: derin düşüş Yengeç 28° (118°); uzaklık 0° ÷ 9 = 0.",
    "Hadda: Yengeç 26°–30° dilimi Satürn; Satürn Koç burcunda, Yengeç burcundan 10. burç: düşman → 15 × 0,25 = 3,75.",
    "Drekkana: Yengeç burcunun 3. on dereceliği, zodyağın 12. dilimi: Ay; Ay Akrep burcunda, Yengeç burcundan 5. burç: dost → 10 × 0,75 = 7,5.",
    "Navamsha: 9. navamsha Balık, lordu Jüpiter; Jüpiter Oğlak burcunda, Yengeç burcundan 7. burç: düşman → 5 × 0,25 = 1,25.",
    "Toplam 35; bala = toplam ÷ 4 = 8,75."
  ],
  "input": {
    "lons": [190.0, 213.0, 118.0, 345.0, 275.0, 177.0, 20.0],
    "graha": "Mars"
  },
  "expected": {
    "kshetra": {"lord": "Moon", "standing": "Friend", "points": 22.5},
    "uccha": 0.0,
    "hadda": {"lord": "Saturn", "standing": "Enemy", "points": 3.75},
    "drekkana": {"lord": "Moon", "standing": "Friend", "points": 7.5},
    "navamsha": {"lord": "Jupiter", "standing": "Enemy", "points": 1.25},
    "total": 35.0,
    "bala": 8.75
  }
}
````

**Yeni dosya: `tests/golden/modules/varsha/panchavargiya/mercury-last-hadda-of-the-sign.json`**

````json
{
  "id": "mercury-last-hadda-of-the-sign",
  "source": "hand",
  "rule_ref": "Tajika yıllık harita: panchavargiya bala (alıntı yapılmaz); okuma kuralları ve tablolar varsha/REVIEW.md",
  "derivation": [
    "Harita (sidereal sayılan boylamlar): Güneş İkizler 14,2°, Ay Akrep 21,5°, Mars Boğa 9,75°, Merkür İkizler 28,1°, Jüpiter Başak 3,4°, Venüs Yengeç 17°, Satürn Oğlak 12,6°.",
    "Merkür 88,1° ÷ 30° → İkizler 28,1°.",
    "Kshetra: İkizler burcunun lordu Merkür; grahanın kendisi → 30 × 1 = 30.",
    "Uccha: derin düşüş Balık 15° (345°); uzaklık 103,1° ÷ 9 = 11,4556.",
    "Hadda: İkizler 24°–30° dilimi Satürn; Satürn Oğlak burcunda, İkizler burcundan 8. burç: nötr → 15 × 0,5 = 7,5.",
    "Drekkana: İkizler burcunun 3. on dereceliği, zodyağın 9. dilimi: Güneş; Güneş İkizler burcunda, İkizler burcundan 1. burç: düşman → 10 × 0,25 = 2,5.",
    "Navamsha: 9. navamsha İkizler, lordu Merkür; grahanın kendisi → 5 × 1 = 5.",
    "Toplam 56,4556; bala = toplam ÷ 4 = 14,1139."
  ],
  "input": {
    "lons": [74.2, 231.5, 39.75, 88.1, 153.4, 107.0, 282.6],
    "graha": "Mercury"
  },
  "expected": {
    "kshetra": {"lord": "Mercury", "standing": "Own", "points": 30.0},
    "uccha": 11.455556,
    "hadda": {"lord": "Saturn", "standing": "Neutral", "points": 7.5},
    "drekkana": {"lord": "Sun", "standing": "Enemy", "points": 2.5},
    "navamsha": {"lord": "Mercury", "standing": "Own", "points": 5.0},
    "total": 56.455556,
    "bala": 14.113889
  }
}
````

**Yeni dosya: `tests/golden/modules/varsha/panchavargiya/moon-own-sign-fractional-degrees.json`**

````json
{
  "id": "moon-own-sign-fractional-degrees",
  "source": "hand",
  "rule_ref": "Tajika yıllık harita: panchavargiya bala (alıntı yapılmaz); okuma kuralları ve tablolar varsha/REVIEW.md",
  "derivation": [
    "Harita (sidereal sayılan boylamlar): Güneş Yay 16,5°, Ay Yengeç 11,25°, Mars Terazi 7,4°, Merkür Yay 2,9°, Jüpiter İkizler 27,1°, Venüs Akrep 11,75°, Satürn Boğa 25,3°.",
    "Ay 101,25° ÷ 30° → Yengeç 11,25°.",
    "Kshetra: Yengeç burcunun lordu Ay; grahanın kendisi → 30 × 1 = 30.",
    "Uccha: derin düşüş Akrep 3° (213°); uzaklık 111,75° ÷ 9 = 12,4167.",
    "Hadda: Yengeç 7°–13° dilimi Venüs; Venüs Akrep burcunda, Yengeç burcundan 5. burç: dost → 15 × 0,75 = 11,25.",
    "Drekkana: Yengeç burcunun 2. on dereceliği, zodyağın 11. dilimi: Merkür; Merkür Yay burcunda, Yengeç burcundan 6. burç: nötr → 10 × 0,5 = 5.",
    "Navamsha: 4. navamsha Terazi, lordu Venüs; Venüs Akrep burcunda, Yengeç burcundan 5. burç: dost → 5 × 0,75 = 3,75.",
    "Toplam 62,4167; bala = toplam ÷ 4 = 15,6042."
  ],
  "input": {
    "lons": [256.5, 101.25, 187.4, 242.9, 87.1, 221.75, 55.3],
    "graha": "Moon"
  },
  "expected": {
    "kshetra": {"lord": "Moon", "standing": "Own", "points": 30.0},
    "uccha": 12.416667,
    "hadda": {"lord": "Venus", "standing": "Friend", "points": 11.25},
    "drekkana": {"lord": "Mercury", "standing": "Neutral", "points": 5.0},
    "navamsha": {"lord": "Venus", "standing": "Friend", "points": 3.75},
    "total": 62.416667,
    "bala": 15.604167
  }
}
````

**Yeni dosya: `tests/golden/modules/varsha/panchavargiya/saturn-own-sign-and-own-navamsha.json`**

````json
{
  "id": "saturn-own-sign-and-own-navamsha",
  "source": "hand",
  "rule_ref": "Tajika yıllık harita: panchavargiya bala (alıntı yapılmaz); okuma kuralları ve tablolar varsha/REVIEW.md",
  "derivation": [
    "Harita (sidereal sayılan boylamlar): Güneş Koç 10°, Ay Boğa 3°, Mars Akrep 5°, Merkür Koç 20°, Jüpiter Aslan 16°, Venüs Balık 27°, Satürn Kova 10°.",
    "Satürn 310° ÷ 30° → Kova 10°.",
    "Kshetra: Kova burcunun lordu Satürn; grahanın kendisi → 30 × 1 = 30.",
    "Uccha: derin düşüş Koç 20° (20°); uzaklık 70° ÷ 9 = 7,7778.",
    "Hadda: Kova 7°–13° dilimi Venüs; Venüs Balık burcunda, Kova burcundan 2. burç: nötr → 15 × 0,5 = 7,5.",
    "Drekkana: Kova burcunun 2. on dereceliği, zodyağın 32. dilimi: Merkür; Merkür Koç burcunda, Kova burcundan 3. burç: dost → 10 × 0,75 = 7,5.",
    "Navamsha: 4. navamsha Oğlak, lordu Satürn; grahanın kendisi → 5 × 1 = 5.",
    "Toplam 57,7778; bala = toplam ÷ 4 = 14,4444."
  ],
  "input": {
    "lons": [10.0, 33.0, 215.0, 20.0, 136.0, 357.0, 310.0],
    "graha": "Saturn"
  },
  "expected": {
    "kshetra": {"lord": "Saturn", "standing": "Own", "points": 30.0},
    "uccha": 7.777778,
    "hadda": {"lord": "Venus", "standing": "Neutral", "points": 7.5},
    "drekkana": {"lord": "Mercury", "standing": "Friend", "points": 7.5},
    "navamsha": {"lord": "Saturn", "standing": "Own", "points": 5.0},
    "total": 57.777778,
    "bala": 14.444444
  }
}
````

**Yeni dosya: `tests/golden/modules/varsha/panchavargiya/sun-deep-exaltation-neutral-lords.json`**

````json
{
  "id": "sun-deep-exaltation-neutral-lords",
  "source": "hand",
  "rule_ref": "Tajika yıllık harita: panchavargiya bala (alıntı yapılmaz); okuma kuralları ve tablolar varsha/REVIEW.md",
  "derivation": [
    "Harita (sidereal sayılan boylamlar): Güneş Koç 10°, Ay Boğa 3°, Mars Akrep 5°, Merkür Koç 20°, Jüpiter Aslan 16°, Venüs Balık 27°, Satürn Kova 10°.",
    "Güneş 10° ÷ 30° → Koç 10°.",
    "Kshetra: Koç burcunun lordu Mars; Mars Akrep burcunda, Koç burcundan 8. burç: nötr → 30 × 0,5 = 15.",
    "Uccha: derin düşüş Terazi 10° (190°); uzaklık 180° ÷ 9 = 20.",
    "Hadda: Koç 6°–12° dilimi Venüs; Venüs Balık burcunda, Koç burcundan 12. burç: nötr → 15 × 0,5 = 7,5.",
    "Drekkana: Koç burcunun 2. on dereceliği, zodyağın 2. dilimi: Güneş; grahanın kendisi → 10 × 1 = 10.",
    "Navamsha: 4. navamsha Yengeç, lordu Ay; Ay Boğa burcunda, Koç burcundan 2. burç: nötr → 5 × 0,5 = 2,5.",
    "Toplam 55; bala = toplam ÷ 4 = 13,75."
  ],
  "input": {
    "lons": [10.0, 33.0, 215.0, 20.0, 136.0, 357.0, 310.0],
    "graha": "Sun"
  },
  "expected": {
    "kshetra": {"lord": "Mars", "standing": "Neutral", "points": 15.0},
    "uccha": 20.0,
    "hadda": {"lord": "Venus", "standing": "Neutral", "points": 7.5},
    "drekkana": {"lord": "Sun", "standing": "Own", "points": 10.0},
    "navamsha": {"lord": "Moon", "standing": "Neutral", "points": 2.5},
    "total": 55.0,
    "bala": 13.75
  }
}
````

**Yeni dosya: `tests/golden/modules/varsha/panchavargiya/sun-deep-fall-zero-uccha.json`**

````json
{
  "id": "sun-deep-fall-zero-uccha",
  "source": "hand",
  "rule_ref": "Tajika yıllık harita: panchavargiya bala (alıntı yapılmaz); okuma kuralları ve tablolar varsha/REVIEW.md",
  "derivation": [
    "Harita (sidereal sayılan boylamlar): Güneş Terazi 10°, Ay Akrep 3°, Mars Yengeç 28°, Merkür Balık 15°, Jüpiter Oğlak 5°, Venüs Başak 27°, Satürn Koç 20°.",
    "Güneş 190° ÷ 30° → Terazi 10°.",
    "Kshetra: Terazi burcunun lordu Venüs; Venüs Başak burcunda, Terazi burcundan 12. burç: nötr → 30 × 0,5 = 15.",
    "Uccha: derin düşüş Terazi 10° (190°); uzaklık 0° ÷ 9 = 0.",
    "Hadda: Terazi 6°–14° dilimi Merkür; Merkür Balık burcunda, Terazi burcundan 6. burç: nötr → 15 × 0,5 = 7,5.",
    "Drekkana: Terazi burcunun 2. on dereceliği, zodyağın 20. dilimi: Satürn; Satürn Koç burcunda, Terazi burcundan 7. burç: düşman → 10 × 0,25 = 2,5.",
    "Navamsha: 4. navamsha Oğlak, lordu Satürn; Satürn Koç burcunda, Terazi burcundan 7. burç: düşman → 5 × 0,25 = 1,25.",
    "Toplam 26,25; bala = toplam ÷ 4 = 6,5625."
  ],
  "input": {
    "lons": [190.0, 213.0, 118.0, 345.0, 275.0, 177.0, 20.0],
    "graha": "Sun"
  },
  "expected": {
    "kshetra": {"lord": "Venus", "standing": "Neutral", "points": 15.0},
    "uccha": 0.0,
    "hadda": {"lord": "Mercury", "standing": "Neutral", "points": 7.5},
    "drekkana": {"lord": "Saturn", "standing": "Enemy", "points": 2.5},
    "navamsha": {"lord": "Saturn", "standing": "Enemy", "points": 1.25},
    "total": 26.25,
    "bala": 6.5625
  }
}
````

**Yeni dosya: `tests/golden/modules/varsha/panchavargiya/venus-enemy-sign-fractional-degrees.json`**

````json
{
  "id": "venus-enemy-sign-fractional-degrees",
  "source": "hand",
  "rule_ref": "Tajika yıllık harita: panchavargiya bala (alıntı yapılmaz); okuma kuralları ve tablolar varsha/REVIEW.md",
  "derivation": [
    "Harita (sidereal sayılan boylamlar): Güneş Yay 16,5°, Ay Yengeç 11,25°, Mars Terazi 7,4°, Merkür Yay 2,9°, Jüpiter İkizler 27,1°, Venüs Akrep 11,75°, Satürn Boğa 25,3°.",
    "Venüs 221,75° ÷ 30° → Akrep 11,75°.",
    "Kshetra: Akrep burcunun lordu Mars; Mars Terazi burcunda, Akrep burcundan 12. burç: nötr → 30 × 0,5 = 15.",
    "Uccha: derin düşüş Başak 27° (177°); uzaklık 44,75° ÷ 9 = 4,9722.",
    "Hadda: Akrep 11°–19° dilimi Merkür; Merkür Yay burcunda, Akrep burcundan 2. burç: nötr → 15 × 0,5 = 7,5.",
    "Drekkana: Akrep burcunun 2. on dereceliği, zodyağın 23. dilimi: Güneş; Güneş Yay burcunda, Akrep burcundan 2. burç: nötr → 10 × 0,5 = 5.",
    "Navamsha: 4. navamsha Terazi, lordu Venüs; grahanın kendisi → 5 × 1 = 5.",
    "Toplam 37,4722; bala = toplam ÷ 4 = 9,3681."
  ],
  "input": {
    "lons": [256.5, 101.25, 187.4, 242.9, 87.1, 221.75, 55.3],
    "graha": "Venus"
  },
  "expected": {
    "kshetra": {"lord": "Mars", "standing": "Neutral", "points": 15.0},
    "uccha": 4.972222,
    "hadda": {"lord": "Mercury", "standing": "Neutral", "points": 7.5},
    "drekkana": {"lord": "Sun", "standing": "Neutral", "points": 5.0},
    "navamsha": {"lord": "Venus", "standing": "Own", "points": 5.0},
    "total": 37.472222,
    "bala": 9.368056
  }
}
````

- [ ] **Step 2: Beş yıl lordu örneği**

**Yeni dosya: `tests/golden/modules/varsha/year_lord/day-muntha-lord-strongest-but-in-the-sixth.json`**

````json
{
  "id": "day-muntha-lord-strongest-but-in-the-sixth",
  "source": "hand",
  "rule_ref": "Tajika yıllık harita: beş görev ve yıl lordu seçimi (alıntı yapılmaz); okuma kuralları ve tablolar varsha/REVIEW.md",
  "derivation": [
    "Harita (sidereal sayılan boylamlar): Güneş Yay 16,5°, Ay Yengeç 11,25°, Mars Terazi 7,4°, Merkür Yay 2,9°, Jüpiter İkizler 27,1°, Venüs Akrep 11,75°, Satürn Boğa 25,3°.",
    "Doğum lagnası Terazi, yıl 9: muntha Yengeç; yıl lagnası Kova (300°).",
    "Güneş lagnadan 316,5° ileride: 180° ile 360° arasında, gündüz.",
    "Görevler: muntha lordu Ay; doğum lagnasının lordu Venüs; yıl lagnasının lordu Satürn; Kova burcunun gündüz üçlülük lordu Jüpiter; Güneş Yay burcunda, gün-gece lordu Jüpiter.",
    "Ay: 1 görev; bala 15,6042; Kova burcundan 6. burç: bakış yok.",
    "Venüs: 1 görev; bala 9,3681; Kova burcundan 10. burç: gizli düşman bakış.",
    "Satürn: 1 görev; bala 9,7306; Kova burcundan 4. burç: gizli düşman bakış.",
    "Jüpiter: 2 görev; bala 9,4681; Kova burcundan 5. burç: açık dost bakış.",
    "Lagnaya bakan adayların balası en yüksek olanı Satürn (9,7306): yıl lordu."
  ],
  "input": {"natal_lagna_lon": 200.0, "annual_lagna_lon": 300.0, "age": 9, "lons": [256.5, 101.25, 187.4, 242.9, 87.1, 221.75, 55.3]},
  "expected": {
    "day": true,
    "holders": ["Moon", "Venus", "Saturn", "Jupiter", "Jupiter"],
    "candidates": [
      {"graha": "Moon", "offices": ["MunthaLord"], "bala": 15.604167, "lagna_house": 6, "lagna_aspect": null},
      {"graha": "Venus", "offices": ["NatalLagnaLord"], "bala": 9.368056, "lagna_house": 10, "lagna_aspect": "SecretEnemy"},
      {"graha": "Saturn", "offices": ["AnnualLagnaLord"], "bala": 9.730556, "lagna_house": 4, "lagna_aspect": "SecretEnemy"},
      {"graha": "Jupiter", "offices": ["TrirashiLord", "DayNightLord"], "bala": 9.468056, "lagna_house": 5, "lagna_aspect": "OpenFriend"}
    ],
    "lord": "Saturn",
    "rule": "Strongest"
  }
}
````

**Yeni dosya: `tests/golden/modules/varsha/year_lord/day-two-stronger-candidates-do-not-aspect.json`**

````json
{
  "id": "day-two-stronger-candidates-do-not-aspect",
  "source": "hand",
  "rule_ref": "Tajika yıllık harita: beş görev ve yıl lordu seçimi (alıntı yapılmaz); okuma kuralları ve tablolar varsha/REVIEW.md",
  "derivation": [
    "Harita (sidereal sayılan boylamlar): Güneş Terazi 10°, Ay Akrep 3°, Mars Yengeç 28°, Merkür Balık 15°, Jüpiter Oğlak 5°, Venüs Başak 27°, Satürn Koç 20°.",
    "Doğum lagnası Koç, yıl 40: muntha Aslan; yıl lagnası Yay (250°).",
    "Güneş lagnadan 300° ileride: 180° ile 360° arasında, gündüz.",
    "Görevler: muntha lordu Güneş; doğum lagnasının lordu Mars; yıl lagnasının lordu Jüpiter; Yay burcunun gündüz üçlülük lordu Satürn; Güneş Terazi burcunda, gün-gece lordu Venüs.",
    "Güneş: 1 görev; bala 6,5625; Yay burcundan 11. burç: gizli dost bakış.",
    "Mars: 1 görev; bala 8,75; Yay burcundan 8. burç: bakış yok.",
    "Jüpiter: 1 görev; bala 7,5; Yay burcundan 2. burç: bakış yok.",
    "Satürn: 1 görev; bala 4,6875; Yay burcundan 5. burç: açık dost bakış.",
    "Venüs: 1 görev; bala 5,625; Yay burcundan 10. burç: gizli düşman bakış.",
    "Lagnaya bakan adayların balası en yüksek olanı Güneş (6,5625): yıl lordu."
  ],
  "input": {"natal_lagna_lon": 15.0, "annual_lagna_lon": 250.0, "age": 40, "lons": [190.0, 213.0, 118.0, 345.0, 275.0, 177.0, 20.0]},
  "expected": {
    "day": true,
    "holders": ["Sun", "Mars", "Jupiter", "Saturn", "Venus"],
    "candidates": [
      {"graha": "Sun", "offices": ["MunthaLord"], "bala": 6.5625, "lagna_house": 11, "lagna_aspect": "SecretFriend"},
      {"graha": "Mars", "offices": ["NatalLagnaLord"], "bala": 8.75, "lagna_house": 8, "lagna_aspect": null},
      {"graha": "Jupiter", "offices": ["AnnualLagnaLord"], "bala": 7.5, "lagna_house": 2, "lagna_aspect": null},
      {"graha": "Saturn", "offices": ["TrirashiLord"], "bala": 4.6875, "lagna_house": 5, "lagna_aspect": "OpenFriend"},
      {"graha": "Venus", "offices": ["DayNightLord"], "bala": 5.625, "lagna_house": 10, "lagna_aspect": "SecretEnemy"}
    ],
    "lord": "Sun",
    "rule": "Strongest"
  }
}
````

**Yeni dosya: `tests/golden/modules/varsha/year_lord/night-no-aspect-falls-to-the-muntha-lord.json`**

````json
{
  "id": "night-no-aspect-falls-to-the-muntha-lord",
  "source": "hand",
  "rule_ref": "Tajika yıllık harita: beş görev ve yıl lordu seçimi (alıntı yapılmaz); okuma kuralları ve tablolar varsha/REVIEW.md",
  "derivation": [
    "Harita (sidereal sayılan boylamlar): Güneş İkizler 14,2°, Ay Akrep 21,5°, Mars Boğa 9,75°, Merkür İkizler 28,1°, Jüpiter Başak 3,4°, Venüs Yengeç 17°, Satürn Oğlak 12,6°.",
    "Doğum lagnası Yay, yıl 4: muntha Koç; yıl lagnası Koç (12°).",
    "Güneş lagnadan 62,2° ileride: 180°’den az, gece.",
    "Görevler: muntha lordu Mars; doğum lagnasının lordu Jüpiter; yıl lagnasının lordu Mars; Koç burcunun gece üçlülük lordu Jüpiter; Ay Akrep burcunda, gün-gece lordu Mars.",
    "Mars: 3 görev; bala 11,8611; Koç burcundan 2. burç: bakış yok.",
    "Jüpiter: 2 görev; bala 7,7528; Koç burcundan 6. burç: bakış yok.",
    "Hiçbir aday lagnaya bakmıyor: yıl lordu muntha lordu Mars."
  ],
  "input": {"natal_lagna_lon": 255.0, "annual_lagna_lon": 12.0, "age": 4, "lons": [74.2, 231.5, 39.75, 88.1, 153.4, 107.0, 282.6]},
  "expected": {
    "day": false,
    "holders": ["Mars", "Jupiter", "Mars", "Jupiter", "Mars"],
    "candidates": [
      {"graha": "Mars", "offices": ["MunthaLord", "AnnualLagnaLord", "DayNightLord"], "bala": 11.861111, "lagna_house": 2, "lagna_aspect": null},
      {"graha": "Jupiter", "offices": ["NatalLagnaLord", "TrirashiLord"], "bala": 7.752778, "lagna_house": 6, "lagna_aspect": null}
    ],
    "lord": "Mars",
    "rule": "MunthaLord"
  }
}
````

**Yeni dosya: `tests/golden/modules/varsha/year_lord/night-one-graha-holds-three-offices.json`**

````json
{
  "id": "night-one-graha-holds-three-offices",
  "source": "hand",
  "rule_ref": "Tajika yıllık harita: beş görev ve yıl lordu seçimi (alıntı yapılmaz); okuma kuralları ve tablolar varsha/REVIEW.md",
  "derivation": [
    "Harita (sidereal sayılan boylamlar): Güneş Yay 16,5°, Ay Yengeç 11,25°, Mars Terazi 7,4°, Merkür Yay 2,9°, Jüpiter İkizler 27,1°, Venüs Akrep 11,75°, Satürn Boğa 25,3°.",
    "Doğum lagnası Boğa, yıl 5: muntha Terazi; yıl lagnası Terazi (200°).",
    "Güneş lagnadan 56,5° ileride: 180°’den az, gece.",
    "Görevler: muntha lordu Venüs; doğum lagnasının lordu Venüs; yıl lagnasının lordu Venüs; Terazi burcunun gece üçlülük lordu Satürn; Ay Yengeç burcunda, gün-gece lordu Ay.",
    "Venüs: 3 görev; bala 9,3681; Terazi burcundan 2. burç: bakış yok.",
    "Satürn: 1 görev; bala 9,7306; Terazi burcundan 8. burç: bakış yok.",
    "Ay: 1 görev; bala 15,6042; Terazi burcundan 10. burç: gizli düşman bakış.",
    "Lagnaya bakan adayların balası en yüksek olanı Ay (15,6042): yıl lordu."
  ],
  "input": {"natal_lagna_lon": 46.0, "annual_lagna_lon": 200.0, "age": 5, "lons": [256.5, 101.25, 187.4, 242.9, 87.1, 221.75, 55.3]},
  "expected": {
    "day": false,
    "holders": ["Venus", "Venus", "Venus", "Saturn", "Moon"],
    "candidates": [
      {"graha": "Venus", "offices": ["MunthaLord", "NatalLagnaLord", "AnnualLagnaLord"], "bala": 9.368056, "lagna_house": 2, "lagna_aspect": null},
      {"graha": "Saturn", "offices": ["TrirashiLord"], "bala": 9.730556, "lagna_house": 8, "lagna_aspect": null},
      {"graha": "Moon", "offices": ["DayNightLord"], "bala": 15.604167, "lagna_house": 10, "lagna_aspect": "SecretEnemy"}
    ],
    "lord": "Moon",
    "rule": "Strongest"
  }
}
````

**Yeni dosya: `tests/golden/modules/varsha/year_lord/night-strongest-aspecting-candidate.json`**

````json
{
  "id": "night-strongest-aspecting-candidate",
  "source": "hand",
  "rule_ref": "Tajika yıllık harita: beş görev ve yıl lordu seçimi (alıntı yapılmaz); okuma kuralları ve tablolar varsha/REVIEW.md",
  "derivation": [
    "Harita (sidereal sayılan boylamlar): Güneş Koç 10°, Ay Boğa 3°, Mars Akrep 5°, Merkür Koç 20°, Jüpiter Aslan 16°, Venüs Balık 27°, Satürn Kova 10°.",
    "Doğum lagnası Boğa, yıl 3: muntha Aslan; yıl lagnası Kova (322,87°).",
    "Güneş lagnadan 47,13° ileride: 180°’den az, gece.",
    "Görevler: muntha lordu Güneş; doğum lagnasının lordu Venüs; yıl lagnasının lordu Satürn; Kova burcunun gece üçlülük lordu Jüpiter; Ay Boğa burcunda, gün-gece lordu Venüs.",
    "Güneş: 1 görev; bala 13,75; Kova burcundan 3. burç: gizli dost bakış.",
    "Venüs: 2 görev; bala 14,0625; Kova burcundan 2. burç: bakış yok.",
    "Satürn: 1 görev; bala 14,4444; Kova burcundan 1. burç: açık düşman bakış.",
    "Jüpiter: 1 görev; bala 13,8611; Kova burcundan 7. burç: açık düşman bakış.",
    "Lagnaya bakan adayların balası en yüksek olanı Satürn (14,4444): yıl lordu."
  ],
  "input": {"natal_lagna_lon": 46.0, "annual_lagna_lon": 322.87, "age": 3, "lons": [10.0, 33.0, 215.0, 20.0, 136.0, 357.0, 310.0]},
  "expected": {
    "day": false,
    "holders": ["Sun", "Venus", "Saturn", "Jupiter", "Venus"],
    "candidates": [
      {"graha": "Sun", "offices": ["MunthaLord"], "bala": 13.75, "lagna_house": 3, "lagna_aspect": "SecretFriend"},
      {"graha": "Venus", "offices": ["NatalLagnaLord", "DayNightLord"], "bala": 14.0625, "lagna_house": 2, "lagna_aspect": null},
      {"graha": "Saturn", "offices": ["AnnualLagnaLord"], "bala": 14.444444, "lagna_house": 1, "lagna_aspect": "OpenEnemy"},
      {"graha": "Jupiter", "offices": ["TrirashiLord"], "bala": 13.861111, "lagna_house": 7, "lagna_aspect": "OpenEnemy"}
    ],
    "lord": "Saturn",
    "rule": "Strongest"
  }
}
````

- [ ] **Step 3: Test dosyası: iki dizinin yükleyicisi, motorla karşılaştırma ve kapsam**

**Yeni dosya: `crates/jyotish-core/tests/tajika_golden.rs`**

````rust
//! Varshaphala II el örnekleri (yol haritası §4.14, Plan 28; ileri modüller spec'i §13): beklenen
//! değerler kuraldan elle türetilir (`derivation`), başka yazılımın çıktısı olamaz (K9). Alt
//! klasörler `tests/golden/modules/varsha/` altındadır: `panchavargiya/` (beş kalem ve bala) ve
//! `year_lord/` (beş görev, adaylar ve seçim). Tablolar ve onay bekleyen varyant noktaları
//! `varsha/REVIEW.md`'dedir. Boylamlar sidereal sayılır (rasi çerçevesi).

use std::path::PathBuf;

use jyotish_core::varsha::{
    is_day_chart, panchavargiya_bala, year_facts, year_lord, PanchaPart, PanchaStanding,
    TajikaAspectKind, YearLordRule, YearOffice,
};
use jyotish_core::{Graha, Sign};
use serde::de::DeserializeOwned;
use serde::Deserialize;

/// Örnek silmek testi düşürür.
const MIN_PANCHAVARGIYA: usize = 8;
const MIN_YEAR_LORD: usize = 5;
/// Örneklerdeki puanlar altı ondalığa yuvarlanmıştır.
const POINT_TOLERANCE: f64 = 1e-6;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Fixture<X, I> {
    id: String,
    source: String,
    rule_ref: String,
    derivation: Vec<String>,
    input: I,
    expected: X,
}

/// Bir dizinin el örnekleri, ortak denetimleriyle: en az sayı, dosya adı, kaynak, gönderme ve
/// türetme adımları.
fn load<X: DeserializeOwned, I: DeserializeOwned>(series: &str, min: usize) -> Vec<Fixture<X, I>> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/golden/modules/varsha")
        .join(series);
    let mut paths: Vec<PathBuf> = std::fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("cannot read {}: {e}", dir.display()))
        .map(|e| e.expect("dir entry").path())
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .collect();
    paths.sort();
    assert!(
        paths.len() >= min,
        "{series}: {} hand fixtures, at least {min} required",
        paths.len()
    );
    paths
        .into_iter()
        .map(|p| {
            let text =
                std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
            let f: Fixture<X, I> =
                serde_json::from_str(&text).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
            assert_eq!(
                p.file_stem().and_then(|s| s.to_str()),
                Some(f.id.as_str()),
                "id must equal the file name"
            );
            // Başka yazılımın çıktısı fixture olamaz (K9).
            assert_eq!(f.source, "hand", "{}: only hand-derived fixtures", f.id);
            assert!(!f.rule_ref.trim().is_empty(), "{}: rule_ref", f.id);
            assert!(
                !f.derivation.is_empty() && f.derivation.iter().all(|s| !s.trim().is_empty()),
                "{}: derivation steps",
                f.id
            );
            f
        })
        .collect()
}

fn close(got: f64, want: f64, id: &str, what: &str) {
    assert!(
        (got - want).abs() <= POINT_TOLERANCE,
        "{id}: {what}: got {got}, expected {want}"
    );
}

/// Yedi grahanın boylamı (Güneş … Satürn) ve puanı sorulan graha.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct BalaInput {
    lons: [f64; 7],
    graha: Graha,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct BalaExpected {
    kshetra: PanchaPart,
    uccha: f64,
    hadda: PanchaPart,
    drekkana: PanchaPart,
    navamsha: PanchaPart,
    total: f64,
    bala: f64,
}

fn bala_fixtures() -> Vec<Fixture<BalaExpected, BalaInput>> {
    load("panchavargiya", MIN_PANCHAVARGIYA)
}

#[test]
fn panchavargiya_fixtures_match_the_engine() {
    for f in bala_fixtures() {
        let got = panchavargiya_bala(&f.input.lons)[f.input.graha as usize];
        assert_eq!(got.graha, f.input.graha, "{}", f.id);
        let parts = [
            ("kshetra", got.kshetra, f.expected.kshetra),
            ("hadda", got.hadda, f.expected.hadda),
            ("drekkana", got.drekkana, f.expected.drekkana),
            ("navamsha", got.navamsha, f.expected.navamsha),
        ];
        for (name, part, want) in parts {
            assert_eq!(
                (part.lord, part.standing),
                (want.lord, want.standing),
                "{}: {name}",
                f.id
            );
            close(part.points, want.points, &f.id, name);
        }
        close(got.uccha, f.expected.uccha, &f.id, "uccha");
        close(got.total, f.expected.total, &f.id, "total");
        close(got.bala, f.expected.bala, &f.id, "bala");
        // Örneğin kendi aritmetiği: beş kalemin toplamı ve dörde bölümü.
        let sum = f.expected.kshetra.points
            + f.expected.uccha
            + f.expected.hadda.points
            + f.expected.drekkana.points
            + f.expected.navamsha.points;
        assert!((sum - f.expected.total).abs() < 5e-6, "{}: parts sum", f.id);
        assert!(
            (f.expected.total / 4.0 - f.expected.bala).abs() < 5e-6,
            "{}: total over four",
            f.id
        );
    }
}

/// İki lagna boylamı, tamamlanan yıl ve yıllık haritanın yedi grahası.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct LordInput {
    natal_lagna_lon: f64,
    annual_lagna_lon: f64,
    age: u8,
    lons: [f64; 7],
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct CandidateExpected {
    graha: Graha,
    offices: Vec<YearOffice>,
    bala: f64,
    lagna_house: u8,
    lagna_aspect: Option<TajikaAspectKind>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct LordExpected {
    day: bool,
    /// Beş görevi tutan grahalar, görev sırasında.
    holders: [Graha; 5],
    candidates: Vec<CandidateExpected>,
    lord: Graha,
    rule: YearLordRule,
}

fn lord_fixtures() -> Vec<Fixture<LordExpected, LordInput>> {
    load("year_lord", MIN_YEAR_LORD)
}

#[test]
fn year_lord_fixtures_match_the_engine() {
    for f in lord_fixtures() {
        let i = &f.input;
        let facts = year_facts(
            Sign::of(i.natal_lagna_lon),
            Sign::of(i.annual_lagna_lon),
            i.age,
        );
        let day = is_day_chart(i.annual_lagna_lon, i.lons[0]);
        assert_eq!(day, f.expected.day, "{}: day", f.id);
        let got = year_lord(&facts, &i.lons, day);
        assert_eq!(
            got.candidates.len(),
            f.expected.candidates.len(),
            "{}: candidates",
            f.id
        );
        for (c, want) in got.candidates.iter().zip(&f.expected.candidates) {
            assert_eq!(
                (c.graha, &c.offices, c.lagna_house, c.lagna_aspect),
                (
                    want.graha,
                    &want.offices,
                    want.lagna_house,
                    want.lagna_aspect
                ),
                "{}: candidate",
                f.id
            );
            close(c.bala.bala, want.bala, &f.id, "candidate bala");
        }
        assert_eq!(
            (got.lord, got.rule),
            (f.expected.lord, f.expected.rule),
            "{}",
            f.id
        );
        // Örneğin kendi tutarlılığı: beş görevin her biri bir adayın görevidir ve adayların
        // görevleri `holders` ile aynı grahayı gösterir.
        for (office, holder) in YearOffice::ALL.into_iter().zip(f.expected.holders) {
            let owner = f
                .expected
                .candidates
                .iter()
                .find(|c| c.offices.contains(&office))
                .unwrap_or_else(|| panic!("{}: {office:?} has no candidate", f.id));
            assert_eq!(owner.graha, holder, "{}: {office:?}", f.id);
        }
    }
}

#[test]
fn the_fixtures_cover_the_standings_the_offices_and_the_rules() {
    let bala = bala_fixtures();
    let parts: Vec<PanchaPart> = bala
        .iter()
        .flat_map(|f| {
            [
                f.expected.kshetra,
                f.expected.hadda,
                f.expected.drekkana,
                f.expected.navamsha,
            ]
        })
        .collect();
    for standing in [
        PanchaStanding::Own,
        PanchaStanding::Friend,
        PanchaStanding::Neutral,
        PanchaStanding::Enemy,
    ] {
        assert!(
            parts.iter().any(|p| p.standing == standing),
            "no fixture with {standing:?}"
        );
    }
    // Derin yücelme (20), derin düşüş (0) ve kesirli bir uccha puanı.
    assert!(bala.iter().any(|f| f.expected.uccha == 20.0));
    assert!(bala.iter().any(|f| f.expected.uccha == 0.0));
    assert!(bala.iter().any(|f| f.expected.uccha.fract() != 0.0));
    // En az bir örnekte graha kendi burcundadır.
    assert!(bala
        .iter()
        .any(|f| f.expected.kshetra.standing == PanchaStanding::Own));

    let lords = lord_fixtures();
    assert!(lords.iter().any(|f| f.expected.day));
    assert!(lords.iter().any(|f| !f.expected.day));
    assert!(lords
        .iter()
        .any(|f| f.expected.rule == YearLordRule::Strongest));
    assert!(lords
        .iter()
        .any(|f| f.expected.rule == YearLordRule::MunthaLord));
    // Balası seçilenden yüksek ama lagnaya bakmayan bir aday.
    assert!(lords.iter().any(|f| {
        let chosen = f
            .expected
            .candidates
            .iter()
            .find(|c| c.graha == f.expected.lord)
            .expect("the lord is a candidate");
        f.expected
            .candidates
            .iter()
            .any(|c| c.lagna_aspect.is_none() && c.bala > chosen.bala)
    }));
    // Üç görev tutan bir aday ve beş ayrı adaylı bir örnek.
    assert!(lords
        .iter()
        .any(|f| f.expected.candidates.iter().any(|c| c.offices.len() >= 3)));
    assert!(lords.iter().any(|f| f.expected.candidates.len() == 5));
    // Eşitlik kuralları (daha çok görev, görev sırası) gerçek konumlarda uccha puanının
    // sürekliliği yüzünden kurulamaz: `year_lord.rs`'in birim testlerindedir.
}
````

- [ ] **Step 4: Testler ve kapılar**

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings 2>&1 | tail -1
cargo test -p jyotish-core --test tajika_golden 2>&1 | grep -E "^test result"
cargo test --workspace 2>&1 | grep -E "^test result" | grep -vc "ok\."
ls tests/golden/modules/varsha/panchavargiya tests/golden/modules/varsha/year_lord | grep -c '\.json$'
grep -rinE 'k(a|ā|aa)la|\bcala\b' tests/golden/modules/varsha
```
Expected: fmt çıktısız; clippy `Finished`; `3 passed`; sayaç `0`; `13`; son komut çıktısız. On üç dosya motorla ilk koşuda uyuşmalıdır. Bir dosya uyuşmazsa `derivation` adımları ve REVIEW'deki tablolar (Task 6) yeniden okunur; fark bir tablo hücresindeyse çekirdek testlerindeki ikinci yazım da düşmüş olmalıdır ve hata Task 2 ya da Task 3'ün uygulanışındadır.

- [ ] **Step 5: Commit**

```bash
git add crates/jyotish-core/tests/tajika_golden.rs tests/golden/modules/varsha/panchavargiya tests/golden/modules/varsha/year_lord
git diff --cached --stat
git diff --cached -U0 -- . ':!app/ui/test/fixtures/delhi.json' | grep '^+' | grep -v '^+++' | grep -inE 'k(a|ā|aa)la|\bcala\b'
git commit -m "test(core): hand examples for panchavargiya bala and the choice of the year lord" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
git status --short
```
Expected: on dört dosya; yasaklı ad taraması çıktısız; `git status --short` boş.

---

### Task 5: Sahamlar; raporun `tajika` bölümü; bağlamalar ve fikstür

Yol haritası §4.14 ("sahamlar") ve §5 görev (5); D2, D15–D18, D25. `collect.rs`'te üç satır değişir ve yedi satır eklenir; Plan 27'nin testleri olduğu gibi geçer.

**Files:**
- Create: `crates/jyotish-core/src/varsha/saham.rs`, `crates/jyotish-core/src/varsha/tajika_report.rs`
- Modify: `crates/jyotish-core/src/varsha/mod.rs`, `crates/jyotish-core/src/varsha/collect.rs`, `app/ui/bindings.ts` (üretilir), `app/ui/test/fixtures/delhi.json` (üretilir)
- Test: `saham.rs` `mod tests` (6), `tajika_report.rs` `mod tests` (3)

**Interfaces:**
- Consumes: `crate::dignity::sign_lord`; `crate::zodiac::{deg_in_sign, normalize, Sign}`; `crate::chart::Chart` (`grahas[i].lon`, `lagna.lon`: rasi çerçevesi); Task 1: `is_day_chart`; Task 3: `year_lord`, `YearLord`; Plan 27: `YearFacts`, `compute_varsha`; testte `crate::fake::FakeEph`.
- Produces (`jyotish_core::varsha` yolunda):
  - `SahamId` (on iki ad, tablo sırasında); `SahamPoint` = `Graha(Graha) | Lagna | Saham(SahamId)`; `SahamFormula { id, minuend, subtrahend, night_swap }`; `SAHAM_FORMULAS: [SahamFormula; 12]`.
  - `Saham { id, minuend, subtrahend, swapped, shifted, lon, sign, deg_in_sign, lord, house }`; `saham_lon(minuend: f64, subtrahend: f64, lagna: f64) -> (f64, bool)`; `sahams(lagna_lon: f64, lons: &[f64; 7], day: bool) -> Vec<Saham>`.
  - `TAJIKA_METHOD: &str = "varsha.tajika_v1"`; `TajikaReport { day, year_lord, sahams, method }`; `tajika_report(annual: &Chart, facts: &YearFacts) -> TajikaReport`.
  - `VarshaReport.tajika: Option<TajikaReport>`.
  - Bağlamalar: `PanchaPart`, `PanchaStanding`, `PanchavargiyaBala`, `Saham`, `SahamId`, `SahamPoint`, `TajikaAspectKind`, `TajikaReport`, `YearLord`, `YearLordCandidate`, `YearLordRule`, `YearOffice`; `VarshaReport`'ta `tajika: TajikaReport | null`.

- [ ] **Step 1: Modül kaydı ve testler: tablonun biçimi, 30° kuralı ve ikinci yazımı, gündüz ve gece biçimleri, raporun bölümü, saat bilinmeyen harita, tropikal-rasi kipi**

````diff
diff --git a/crates/jyotish-core/src/varsha/mod.rs b/crates/jyotish-core/src/varsha/mod.rs
index 4cb1eb6..bfdee60 100644
--- a/crates/jyotish-core/src/varsha/mod.rs
+++ b/crates/jyotish-core/src/varsha/mod.rs
@@ -13,8 +13,10 @@ mod collect;
 mod mudda;
 mod muntha;
 mod panchavargiya;
+mod saham;
 mod solar_return;
 mod tajika;
+mod tajika_report;
 mod year_lord;
 
 pub use collect::{compute_varsha, VarshaReport, VarshaYear};
@@ -27,6 +29,7 @@ pub use panchavargiya::{
     hadda_lord, panchavargiya_bala, tajika_drekkana_lord, uccha_points, PanchaPart, PanchaStanding,
     PanchavargiyaBala, HADDA, PANCHAVARGIYA_DIVISOR, PANCHAVARGIYA_MAX, TAJIKA_DREKKANA,
 };
+pub use saham::{saham_lon, sahams, Saham, SahamFormula, SahamId, SahamPoint, SAHAM_FORMULAS};
 pub use solar_return::{
     completed_years_at, solar_return_jd, varsha_span, RETURN_BRACKET_DAYS, RETURN_RESOLUTION_DAYS,
     SIDEREAL_YEAR_DAYS,
@@ -36,6 +39,7 @@ pub use tajika::{
     tajika_aspects, tajika_relation, TajikaAspect, TajikaAspectKind, TajikaRelation,
     DEEPTAMSHA_DEG, TAJIKA_GRAHAS,
 };
+pub use tajika_report::{tajika_report, TajikaReport, TAJIKA_METHOD};
 pub use year_lord::{
     day_night_lord, trirashi_lord, year_lord, YearLord, YearLordCandidate, YearLordRule,
     YearOffice, TRIRASHI_LORDS,
````

**Yeni dosya (şimdilik yalnızca test modülü): `crates/jyotish-core/src/varsha/saham.rs`**

````rust
#[cfg(test)]
mod tests {
    use super::*;
    use crate::zodiac::angular_distance;

    fn by_id(list: &[Saham], id: SahamId) -> Saham {
        *list.iter().find(|s| s.id == id).expect("saham")
    }

    #[test]
    fn the_table_lists_twelve_sahams_and_a_saham_term_comes_after_its_saham() {
        let ids: Vec<SahamId> = SAHAM_FORMULAS.iter().map(|f| f.id).collect();
        use SahamId::*;
        assert_eq!(
            ids,
            [
                Punya, Vidya, Yashas, Mahatmya, Bhratri, Pitri, Matri, Putra, Vivaha, Karma, Roga,
                Shatru
            ]
        );
        for (i, f) in SAHAM_FORMULAS.iter().enumerate() {
            for term in [f.minuend, f.subtrahend] {
                match term {
                    SahamPoint::Saham(id) => {
                        let at = ids.iter().position(|x| *x == id).expect("listed");
                        assert!(at < i, "{:?} uses {id:?} before it is computed", f.id);
                    }
                    // Düğümler formüllerde yoktur.
                    SahamPoint::Graha(graha) => assert!(!graha.is_node(), "{:?}", f.id),
                    SahamPoint::Lagna => {}
                }
            }
            assert_ne!(f.minuend, f.subtrahend, "{:?}", f.id);
        }
        // Gece değişimi olmayanlar: Bhratri, Putra, Vivaha, Roga.
        let fixed: Vec<SahamId> = SAHAM_FORMULAS
            .iter()
            .filter(|f| !f.night_swap)
            .map(|f| f.id)
            .collect();
        assert_eq!(fixed, [Bhratri, Putra, Vivaha, Roga]);
    }

    #[test]
    fn the_thirty_degree_rule_looks_for_the_lagna_between_the_two_terms() {
        // Eksilen 100°, çıkan 40°: yay 40° → 100°. Lagna 70° yayın üstünde: 100 − 40 + 70 = 130°.
        assert_eq!(saham_lon(100.0, 40.0, 70.0), (130.0, false));
        // Lagna 200° yayın dışında: 100 − 40 + 200 = 260°, 30° eklenir → 290°.
        assert_eq!(saham_lon(100.0, 40.0, 200.0), (290.0, true));
        // Uçlar yayın içindedir.
        assert_eq!(saham_lon(100.0, 40.0, 40.0), (100.0, false));
        assert_eq!(saham_lon(100.0, 40.0, 100.0), (160.0, false));
        // Yay 0°'yi geçer: çıkan 300°, eksilen 20° (yay 80°). Lagna 350° üstünde: 20 − 300 +
        // 350 = 70°. Lagna 100° dışında: 20 − 300 + 100 = −180 → 180°, 30° eklenir → 210°.
        assert_eq!(saham_lon(20.0, 300.0, 350.0), (70.0, false));
        assert_eq!(saham_lon(20.0, 300.0, 100.0), (210.0, true));
        // Toplam 360°'yi aşınca sarılır: 350 − 10 + 340 = 680 → 320°.
        assert_eq!(saham_lon(350.0, 10.0, 340.0), (320.0, false));
    }

    #[test]
    fn second_formulation_of_the_rule_by_adding_the_two_arcs() {
        // Lagna yayın üstündeyse çıkan → lagna ve lagna → eksilen yayları toplanınca çıkan →
        // eksilen yayını verir; dışındaysa toplam bir tam tur fazladır.
        for a in (0..360).step_by(17) {
            for b in (0..360).step_by(23) {
                for c in (0..360).step_by(29) {
                    let (a, b, c) = (f64::from(a), f64::from(b), f64::from(c));
                    let whole = normalize(a - b);
                    let split = normalize(c - b) + normalize(a - c);
                    let between = (split - whole).abs() < 1e-9;
                    let (lon, shifted) = saham_lon(a, b, c);
                    assert_eq!(shifted, !between, "{a} {b} {c}");
                    let plain = normalize(a - b + c);
                    let moved = angular_distance(lon, plain);
                    assert!(
                        (moved - if shifted { 30.0 } else { 0.0 }).abs() < 1e-9,
                        "{a} {b} {c}"
                    );
                }
            }
        }
    }

    #[test]
    fn a_day_chart_uses_the_day_forms() {
        // Lagna Koç 12°; Güneş İkizler 14° (74°), Ay Akrep 21° (231°), Mars Boğa 9° (39°),
        // Merkür İkizler 28° (88°), Jüpiter Başak 3° (153°), Venüs Yengeç 17° (107°),
        // Satürn Oğlak 12° (282°).
        let lons = [74.0, 231.0, 39.0, 88.0, 153.0, 107.0, 282.0];
        let list = sahams(12.0, &lons, true);
        assert_eq!(list.len(), 12);
        assert!(list.iter().all(|s| !s.swapped));
        // Punya = Ay − Güneş + lagna: yay 74° → 231° (157°); lagna 12°, Güneş'ten 298° ileride:
        // dışarıda. 231 − 74 + 12 = 169°, 30° eklenir → 199° (Terazi 19°), lordu Venüs, 7. ev.
        let punya = by_id(&list, SahamId::Punya);
        assert_eq!(
            punya,
            Saham {
                id: SahamId::Punya,
                minuend: g(Graha::Moon),
                subtrahend: g(Graha::Sun),
                swapped: false,
                shifted: true,
                lon: 199.0,
                sign: Sign::Libra,
                deg_in_sign: 19.0,
                lord: Graha::Venus,
                house: 7,
            }
        );
        // Vidya = Güneş − Ay + lagna: yay 231° → 74° (203°); lagna Ay'dan 141° ileride:
        // üstünde. 74 − 231 + 12 = −145 → 215° (Akrep 5°), 8. ev.
        let vidya = by_id(&list, SahamId::Vidya);
        assert_eq!(
            (vidya.lon, vidya.shifted, vidya.sign, vidya.house),
            (215.0, false, Sign::Scorpio, 8)
        );
        // Yashas = Jüpiter − Punya + lagna: yay 199° → 153° (314°); lagna Punya'dan 173°
        // ileride: üstünde. 153 − 199 + 12 = −34 → 326° (Kova 26°), 11. ev.
        let yashas = by_id(&list, SahamId::Yashas);
        assert_eq!(
            (yashas.minuend, yashas.subtrahend),
            (g(Graha::Jupiter), PUNYA)
        );
        assert_eq!(
            (yashas.lon, yashas.shifted, yashas.sign, yashas.house),
            (326.0, false, Sign::Aquarius, 11)
        );
        // Roga = lagna − Ay + lagna: lagna eksilenin kendisidir, yayın ucundadır; 30° eklenmez.
        // 12 − 231 + 12 = −207 → 153° (Başak 3°), 6. ev.
        let roga = by_id(&list, SahamId::Roga);
        assert_eq!(
            (roga.lon, roga.shifted, roga.sign, roga.house),
            (153.0, false, Sign::Virgo, 6)
        );
    }

    #[test]
    fn a_night_chart_swaps_the_terms_of_the_marked_sahams() {
        let lons = [74.0, 231.0, 39.0, 88.0, 153.0, 107.0, 282.0];
        let day = sahams(12.0, &lons, true);
        let night = sahams(12.0, &lons, false);
        for (d, n) in day.iter().zip(&night) {
            let f = SAHAM_FORMULAS.iter().find(|f| f.id == d.id).unwrap();
            assert_eq!(n.swapped, f.night_swap, "{:?}", d.id);
            if f.night_swap {
                assert_eq!((n.minuend, n.subtrahend), (d.subtrahend, d.minuend));
            } else {
                // Değişmeyen sahamlar gece de aynıdır.
                assert_eq!(n, d, "{:?}", d.id);
            }
        }
        // Gece Punya = Güneş − Ay + lagna: gündüz Vidya ile aynı noktadır (215°); gece Vidya,
        // gündüz Punya ile aynıdır (199°).
        assert_eq!(
            by_id(&night, SahamId::Punya).lon,
            by_id(&day, SahamId::Vidya).lon
        );
        assert_eq!(
            by_id(&night, SahamId::Vidya).lon,
            by_id(&day, SahamId::Punya).lon
        );
        // Gece Yashas = Punya − Jüpiter + lagna, gece Punya'sıyla (215°): yay 153° → 215° (62°);
        // lagna Jüpiter'den 219° ileride: dışarıda. 215 − 153 + 12 = 74°, 30° eklenir → 104°.
        let yashas = by_id(&night, SahamId::Yashas);
        assert_eq!(
            (
                yashas.minuend,
                yashas.subtrahend,
                yashas.lon,
                yashas.shifted
            ),
            (PUNYA, g(Graha::Jupiter), 104.0, true)
        );
    }

    #[test]
    fn every_saham_has_a_sign_a_lord_and_a_house_from_the_lagna() {
        for step in 0..120 {
            let lagna = f64::from(step) * 3.1;
            let lons: [f64; 7] = std::array::from_fn(|i| {
                (f64::from(step) * (i as f64 + 2.0) * 2.3 + i as f64 * 47.0) % 360.0
            });
            for day in [true, false] {
                for s in sahams(lagna, &lons, day) {
                    assert!((0.0..360.0).contains(&s.lon));
                    assert_eq!(s.sign, Sign::of(s.lon));
                    assert_eq!(s.lord, sign_lord(s.sign));
                    assert_eq!(s.house, s.sign.house_from(Sign::of(lagna)));
                    assert!((s.sign.index() as f64 * 30.0 + s.deg_in_sign - s.lon).abs() < 1e-9);
                }
            }
        }
    }
}
````

**Yeni dosya (şimdilik yalnızca test modülü): `crates/jyotish-core/src/varsha/tajika_report.rs`**

````rust
#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::FakeEph;
    use crate::positions::ChartInput;
    use crate::settings::{CalcSettings, ZodiacMode};
    use crate::varsha::{
        compute_varsha, SahamId, VarshaYear, YearOffice, SIDEREAL_YEAR_DAYS, TAJIKA_GRAHAS,
    };
    use crate::zodiac::Sign;
    use ephemeris::Body;

    const JD: f64 = 2_451_545.0;

    /// Güneş tam bir sidereal yılda döner; lagna günde bir tur atar.
    fn eph() -> FakeEph {
        FakeEph {
            asc_speed: 360.0,
            ..FakeEph::default().with(Body::Sun, 10.0, 360.0 / SIDEREAL_YEAR_DAYS)
        }
    }

    fn input(settings: CalcSettings, time_known: bool) -> ChartInput {
        ChartInput {
            jd_ut: JD,
            lat: 41.0,
            lon: 29.0,
            settings,
            time_known,
            lagna_number: None,
        }
    }

    #[test]
    fn the_report_reads_day_or_night_the_year_lord_and_the_sahams_from_the_annual_chart() {
        let mut eph = eph();
        let r = compute_varsha(
            &mut eph,
            &input(CalcSettings::default(), true),
            VarshaYear::Age(3),
            None,
        )
        .unwrap();
        let (chart, facts) = (r.chart.as_ref().unwrap(), r.facts.unwrap());
        let t = r.tajika.as_ref().expect("tajika");
        assert_eq!(t.method, TAJIKA_METHOD);
        assert_eq!(t, &tajika_report(chart, &facts));
        // Yıllık lagna sidereal 322,87° (Kova); Güneş doğum boylamında, sidereal 346° (Balık):
        // lagnadan 23,13° ileride, ufkun altında → gece.
        assert_eq!(chart.lagna.sign, Sign::Aquarius);
        assert_eq!(chart.grahas[0].sign, Sign::Pisces);
        assert!(!t.day);
        // Rapor, yıllık haritanın boylamlarından saf fonksiyonların verdiğidir.
        let lons: [f64; 7] = std::array::from_fn(|i| chart.grahas[i].lon);
        assert_eq!(
            std::array::from_fn::<_, 7, _>(|i| chart.grahas[i].graha),
            TAJIKA_GRAHAS
        );
        assert_eq!(t.year_lord, year_lord(&facts, &lons, false));
        assert_eq!(t.sahams, sahams(chart.lagna.lon, &lons, false));
        assert_eq!(t.sahams.len(), 12);
        // Muntha lordu ilk adaydır ve ilk görevi tutar; seçilen lord adaylardan biridir.
        let first = &t.year_lord.candidates[0];
        assert_eq!(
            (first.graha, first.offices[0]),
            (facts.muntha.lord, YearOffice::MunthaLord)
        );
        assert!(t
            .year_lord
            .candidates
            .iter()
            .any(|c| c.graha == t.year_lord.lord));
        // Gece: Punya = Güneş − Ay + lagna biçimindedir.
        let punya = t.sahams.iter().find(|s| s.id == SahamId::Punya).unwrap();
        assert!(punya.swapped);
    }

    #[test]
    fn without_a_birth_time_there_is_no_tajika_section() {
        let mut eph = eph();
        let r = compute_varsha(
            &mut eph,
            &input(CalcSettings::default(), false),
            VarshaYear::Age(3),
            None,
        )
        .unwrap();
        assert_eq!((r.chart.is_none(), r.facts, &r.tajika), (true, None, &None));
    }

    #[test]
    fn tropical_rasi_mode_reads_the_signs_in_the_rasi_frame() {
        let mut eph = eph();
        let sidereal = compute_varsha(
            &mut eph,
            &input(CalcSettings::default(), true),
            VarshaYear::Age(3),
            None,
        )
        .unwrap();
        let settings = CalcSettings {
            zodiac: ZodiacMode::TropicalRasiSiderealNakshatra,
            ..CalcSettings::default()
        };
        let tropical =
            compute_varsha(&mut eph, &input(settings, true), VarshaYear::Age(3), None).unwrap();
        let (s, t) = (sidereal.tajika.unwrap(), tropical.tajika.unwrap());
        // Gündüz-gece çerçeveye bağlı değildir (iki boylam birlikte kayar).
        assert_eq!(s.day, t.day);
        // Sahamın boylamı çerçeveyle birlikte ayanamsa (24°) kadar kayar; 30° kuralı aynı kalır.
        for (a, b) in s.sahams.iter().zip(&t.sahams) {
            assert_eq!((a.id, a.swapped, a.shifted), (b.id, b.swapped, b.shifted));
            assert!(
                ((b.lon - a.lon).rem_euclid(360.0) - 24.0).abs() < 1e-6,
                "{:?}",
                a.id
            );
            assert_eq!(b.sign, Sign::of(b.lon));
        }
        // Adayların lagnaya sayımı da tropikal burçlardandır.
        let tropical_chart = tropical.chart.unwrap();
        for c in &t.year_lord.candidates {
            let sign = tropical_chart.grahas[c.graha as usize].sign;
            assert_eq!(c.lagna_house, sign.house_from(tropical_chart.lagna.sign));
        }
    }
}
````

- [ ] **Step 2: Testlerin derlenmediğini gör**

```bash
cargo test -p jyotish-core --lib varsha 2>&1 | grep -E "^error" | head -3
```
Expected: `error[E0432]` ya da `error[E0425]` (`sahams`, `tajika_report` yok).

- [ ] **Step 3: Saham tablosu ve hesabı, raporun bölümü ve toplayıcı**

**Dosyanın başına eklenir (test bloğunun üstüne, arada bir boş satır): `crates/jyotish-core/src/varsha/saham.rs`**

````rust
//! Sahamlar (yol haritası §4.14, Plan 28): yıllık haritanın üç noktalı duyarlı noktaları. Her
//! saham `eksilen − çıkan + lagna` biçimindedir. Bazı sahamlarda gece haritasında eksilen ile
//! çıkan yer değiştirir (`night_swap`). Lagna, çıkandan eksilene ileri doğru giden yayın üstünde
//! değilse sonuca bir burç (30°) eklenir.
//!
//! İlk sürüm on iki sahamdır; liste, formüller ve gece değişimi bellekten aktarılmıştır ve
//! sahibin basılı kaynak onayını bekler (`tests/golden/modules/varsha/REVIEW.md`). Boylamlar rasi
//! çerçevesindedir (K5); ev, yıl lagnasından sayılan burç evidir (K4). Yorum yoktur: modül
//! noktanın yerini ve hangi biçimin kullanıldığını döner.

use serde::{Deserialize, Serialize};

use crate::dignity::sign_lord;
use crate::graha::Graha;
use crate::zodiac::{deg_in_sign, normalize, Sign};

/// İlk sürümün sahamları, tablo sırasında.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub enum SahamId {
    Punya,
    Vidya,
    Yashas,
    Mahatmya,
    Bhratri,
    Pitri,
    Matri,
    Putra,
    Vivaha,
    Karma,
    Roga,
    Shatru,
}

/// Formülün bir terimi.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub enum SahamPoint {
    Graha(Graha),
    Lagna,
    /// Tabloda daha önce gelen bir saham.
    Saham(SahamId),
}

/// Bir sahamın gündüz biçimi: `minuend − subtrahend + lagna`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct SahamFormula {
    pub id: SahamId,
    /// Eksilen.
    pub minuend: SahamPoint,
    /// Çıkan.
    pub subtrahend: SahamPoint,
    /// Gece haritasında eksilen ile çıkan yer değiştirir.
    pub night_swap: bool,
}

const fn formula(
    id: SahamId,
    minuend: SahamPoint,
    subtrahend: SahamPoint,
    night_swap: bool,
) -> SahamFormula {
    SahamFormula {
        id,
        minuend,
        subtrahend,
        night_swap,
    }
}

use SahamPoint::Lagna;

const fn g(graha: Graha) -> SahamPoint {
    SahamPoint::Graha(graha)
}

const PUNYA: SahamPoint = SahamPoint::Saham(SahamId::Punya);

/// Formül tablosu (gündüz biçimi). Başka bir sahamı kullanan satır, o sahamdan sonra gelir.
pub const SAHAM_FORMULAS: [SahamFormula; 12] = [
    formula(SahamId::Punya, g(Graha::Moon), g(Graha::Sun), true),
    formula(SahamId::Vidya, g(Graha::Sun), g(Graha::Moon), true),
    formula(SahamId::Yashas, g(Graha::Jupiter), PUNYA, true),
    formula(SahamId::Mahatmya, PUNYA, g(Graha::Mars), true),
    formula(SahamId::Bhratri, g(Graha::Jupiter), g(Graha::Saturn), false),
    formula(SahamId::Pitri, g(Graha::Saturn), g(Graha::Sun), true),
    formula(SahamId::Matri, g(Graha::Moon), g(Graha::Venus), true),
    formula(SahamId::Putra, g(Graha::Jupiter), g(Graha::Moon), false),
    formula(SahamId::Vivaha, g(Graha::Venus), g(Graha::Saturn), false),
    formula(SahamId::Karma, g(Graha::Mars), g(Graha::Mercury), true),
    formula(SahamId::Roga, Lagna, g(Graha::Moon), false),
    formula(SahamId::Shatru, g(Graha::Mars), g(Graha::Saturn), true),
];

/// Bir sahamın yıllık haritadaki yeri.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct Saham {
    pub id: SahamId,
    /// Kullanılan eksilen ve çıkan (gece değişiminden sonra).
    pub minuend: SahamPoint,
    pub subtrahend: SahamPoint,
    /// Gece biçimi kullanıldı: eksilen ile çıkan yer değiştirdi.
    pub swapped: bool,
    /// Lagna iki terimin arasında değildi: 30° eklendi.
    pub shifted: bool,
    /// Rasi çerçevesinde boylam, [0, 360).
    pub lon: f64,
    pub sign: Sign,
    pub deg_in_sign: f64,
    /// Sahamın burcunun lordu.
    pub lord: Graha,
    /// Yıl lagnasından sayılan burç evi, 1..=12.
    pub house: u8,
}

/// `minuend − subtrahend + lagna` ve 30° kuralı: lagna, çıkandan eksilene ileri giden yayın
/// üstünde (uçlar dahil) değilse 30° eklenir. Dönen çift: (boylam, 30° eklendi mi).
pub fn saham_lon(minuend: f64, subtrahend: f64, lagna: f64) -> (f64, bool) {
    let between = normalize(lagna - subtrahend) <= normalize(minuend - subtrahend);
    let shift = if between { 0.0 } else { 30.0 };
    (normalize(minuend - subtrahend + lagna + shift), !between)
}

/// On iki saham, tablo sırasında. `lagna_lon` yıl lagnasıdır; `lons`, yıllık haritanın yedi
/// grahasının `Graha::ALL` sırasında rasi çerçevesindeki boylamlarıdır; `day`, dönüş anının
/// gündüz olup olmadığıdır.
pub fn sahams(lagna_lon: f64, lons: &[f64; 7], day: bool) -> Vec<Saham> {
    let lagna_sign = Sign::of(lagna_lon);
    let mut out: Vec<Saham> = Vec::with_capacity(SAHAM_FORMULAS.len());
    for f in SAHAM_FORMULAS {
        let swapped = f.night_swap && !day;
        let (minuend, subtrahend) = if swapped {
            (f.subtrahend, f.minuend)
        } else {
            (f.minuend, f.subtrahend)
        };
        let value = |p: SahamPoint| match p {
            SahamPoint::Graha(graha) => lons.get(graha as usize).copied().unwrap_or(lagna_lon),
            SahamPoint::Lagna => lagna_lon,
            // Tablo sırası, kullanılan sahamın önce hesaplanmasını sağlar.
            SahamPoint::Saham(id) => out.iter().find(|s| s.id == id).map_or(lagna_lon, |s| s.lon),
        };
        let (lon, shifted) = saham_lon(value(minuend), value(subtrahend), lagna_lon);
        let sign = Sign::of(lon);
        out.push(Saham {
            id: f.id,
            minuend,
            subtrahend,
            swapped,
            shifted,
            lon,
            sign,
            deg_in_sign: deg_in_sign(lon),
            lord: sign_lord(sign),
            house: sign.house_from(lagna_sign),
        });
    }
    out
}
````

**Dosyanın başına eklenir (test bloğunun üstüne, arada bir boş satır): `crates/jyotish-core/src/varsha/tajika_report.rs`**

````rust
//! Varshaphala raporunun Tajika bölümü (yol haritası §4.14, Plan 28): dönüş anının gündüz ya da
//! gece oluşu, yıl lordu dökümü ve sahamlar. Yıllık haritadan ve yılın lagna olgularından saf
//! olarak türetilir; lagnaya bağlıdır, dolayısıyla doğum saati bilinmiyorsa verilmez (K2).

use serde::{Deserialize, Serialize};

use crate::chart::Chart;

use super::muntha::YearFacts;
use super::saham::{sahams, Saham};
use super::tajika::is_day_chart;
use super::year_lord::{year_lord, YearLord};

/// `TajikaReport::method`: yıl lordu ve saham okumalarının kimliği.
pub const TAJIKA_METHOD: &str = "varsha.tajika_v1";

/// Yıllık haritanın Tajika olguları.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct TajikaReport {
    /// Dönüş anında Güneş yıllık haritanın ufkunun üstündeydi.
    pub day: bool,
    pub year_lord: YearLord,
    /// On iki saham, tablo sırasında.
    pub sahams: Vec<Saham>,
    pub method: String,
}

/// Yıllık haritanın Tajika bölümü. Boylamlar haritanın rasi çerçevesinden okunur (K5).
pub fn tajika_report(annual: &Chart, facts: &YearFacts) -> TajikaReport {
    let lons: [f64; 7] = std::array::from_fn(|i| annual.grahas[i].lon);
    let lagna = annual.lagna.lon;
    let day = is_day_chart(lagna, lons[0]);
    TajikaReport {
        day,
        year_lord: year_lord(facts, &lons, day),
        sahams: sahams(lagna, &lons, day),
        method: TAJIKA_METHOD.to_owned(),
    }
}
````

````diff
diff --git a/crates/jyotish-core/src/varsha/collect.rs b/crates/jyotish-core/src/varsha/collect.rs
index 862bfec..6a7d2df 100644
--- a/crates/jyotish-core/src/varsha/collect.rs
+++ b/crates/jyotish-core/src/varsha/collect.rs
@@ -12,6 +12,7 @@ use crate::CoreError;
 use super::mudda::{mudda_dasha, MuddaDasha};
 use super::muntha::{year_facts, YearFacts};
 use super::solar_return::{completed_years_at, varsha_span};
+use super::tajika_report::{tajika_report, TajikaReport};
 use super::VARSHA_METHOD;
 
 /// İstenen yıl.
@@ -42,6 +43,8 @@ pub struct VarshaReport {
     /// Yılın lagnaya bağlı olguları (yıllık lagna, doğum lagnası, muntha); doğum saati
     /// bilinmiyorsa `None`.
     pub facts: Option<YearFacts>,
+    /// Yıl lordu ve sahamlar (Plan 28); lagnaya bağlıdır: doğum saati bilinmiyorsa `None`.
+    pub tajika: Option<TajikaReport>,
     pub mudda: MuddaDasha,
     /// Doğum haritasının ya da yıllık haritanın konum duyarlılığı uyarısı (`LowPrecision`).
     pub warnings: Vec<ChartWarning>,
@@ -78,13 +81,14 @@ pub fn compute_varsha<E: Ephemeris + ?Sized>(
     )?;
     let low = |chart: &Chart| chart.meta.warnings.contains(&ChartWarning::LowPrecision);
     let mut low_precision = low(&natal);
-    let (chart, facts) = if input.time_known {
+    let (chart, facts, tajika) = if input.time_known {
         let annual = compute_chart(eph, start_jd_ut, lat, lon, &input.settings)?;
         low_precision |= low(&annual);
         let facts = year_facts(natal.lagna.sign, annual.lagna.sign, age);
-        (Some(annual), Some(facts))
+        let tajika = tajika_report(&annual, &facts);
+        (Some(annual), Some(facts), Some(tajika))
     } else {
-        (None, None)
+        (None, None, None)
     };
     Ok(VarshaReport {
         age,
@@ -93,6 +97,7 @@ pub fn compute_varsha<E: Ephemeris + ?Sized>(
         time_known: input.time_known,
         chart,
         facts,
+        tajika,
         mudda,
         warnings: if low_precision {
             vec![ChartWarning::LowPrecision]
````

- [ ] **Step 4: Çekirdek testleri**

```bash
cargo fmt --all --check
cargo test -p jyotish-core --lib varsha::saham 2>&1 | grep -E "^test result"
cargo test -p jyotish-core --lib varsha::tajika_report 2>&1 | grep -E "^test result"
cargo test -p jyotish-core --lib 2>&1 | grep -E "^test result"
```
Expected: fmt çıktısız; `6 passed`; `3 passed`; `544 passed` (Plan 27'nin `collect.rs` testleri değişmeden geçer).

- [ ] **Step 5: Bağlamalar ve fikstür (C10)**

Rapor tipi alan kazandı: bağlama dosyası ve fikstür bayatladı (`bindings` ve `ui_fixture` testleri bu adımdan önce düşer). İkisi de yalnızca şu komutlarla yenilenir:

```bash
UPDATE_BINDINGS=1 cargo test -p jyotish-desk --test bindings 2>&1 | grep -E "^test result"
UPDATE_FIXTURES=1 cargo test -p jyotish-desk --test ui_fixture 2>&1 | grep -E "^test result"
git diff --numstat -- app/ui/bindings.ts
grep -c '"tajika":' app/ui/test/fixtures/delhi.json
grep -ciE 'k(a|ā|aa)la' app/ui/test/fixtures/delhi.json
python3 - <<'EOF'
import json
v = json.load(open("app/ui/test/fixtures/delhi.json"))["varsha"]
for key in ("current", "next", "time_unknown"):
    t = v[key]["report"]["tajika"]
    print(key, None if t is None else (t["day"], t["year_lord"]["lord"], t["year_lord"]["rule"], len(t["year_lord"]["candidates"]), len(t["sahams"]), t["method"]))
EOF
```
Expected: `1 passed`; `2 passed`; `116	0	app/ui/bindings.ts` (yalnızca ekleme); `1` (dosya tek satırdır); `0`; üç satır: `current (True, 'Saturn', 'Strongest', 5, 12, 'varsha.tajika_v1')`, `next (True, 'Jupiter', 'Strongest', 3, 12, 'varsha.tajika_v1')`, `time_unknown None`. (Betik yalnızca okur; depoya dosya yazmaz.)

- [ ] **Step 6: Kapılar**

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings 2>&1 | tail -1
cargo test --workspace 2>&1 | grep -E "^test result" | grep -vc "ok\."
pnpm --dir app test 2>&1 | grep -E "Test Files|Tests "
pnpm --dir app build 2>&1 | grep "✓ built"
```
Expected: fmt çıktısız; clippy `Finished`; sayaç `0`; Vitest `110 passed (110)`, `1092 passed (1092)` (arayüz yeni alanı henüz çizmez; var olan testler değişmez); `✓ built` (`tsc` yeni tipleri görür).

- [ ] **Step 7: Commit**

```bash
git add crates/jyotish-core/src/varsha app/ui/bindings.ts app/ui/test/fixtures/delhi.json
git diff --cached --stat
git diff --cached -U0 -- . ':!app/ui/test/fixtures/delhi.json' | grep '^+' | grep -v '^+++' | grep -inE 'k(a|ā|aa)la|\bcala\b'
git commit -m "feat(core): sahams with the night forms and the thirty degree rule; Tajika section in the Varshaphala report" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
git status --short
```
Expected: altı dosya; yasaklı ad taraması çıktısız; `git status --short` boş.

---

### Task 6: Saham el örnekleri, gerçek motorla çapraz denetim ve REVIEW'in tabloları

Yol haritası §5 görev (6); Y4; D20, D21. Dört JSON dosyası, bir test dosyasına ek, yeni bir entegrasyon testi ve iki belge. Motor kodu değişmez.

**Files:**
- Create: `tests/golden/modules/varsha/saham/*.json` (4), `app/src-tauri/tests/tajika.rs`
- Modify: `crates/jyotish-core/tests/tajika_golden.rs`, `tests/golden/modules/varsha/REVIEW.md`, `tests/golden/modules/README.md`
- Test: `tajika_golden.rs` (+2 → 5), `tests/tajika.rs` (1)

**Interfaces:**
- Consumes: Task 5'in `sahams`, `SahamId`, `SAHAM_FORMULAS`, `TajikaReport`, `TAJIKA_METHOD`; `jyotish_desk_lib::varsha_commands::compute_varsha_blocking`; `jyotish_desk_lib::muhurta_commands::MuhurtaPlace`; `Chart.panchang.{sunrise_jd_ut, sunset_jd_ut}`.
- Produces: `saham/` el örneği biçimi (`input { lagna_lon, lons }`, `expected { day, sahams: [{ id, swapped, shifted, lon, sign, lord, house }] }`); REVIEW'in Plan 28 bölümü (kurallar 11–25, T1–T8, noktalar 13–40).

- [ ] **Step 1: Dört saham örneği (her biri on iki saham)**

**Yeni dosya: `tests/golden/modules/varsha/saham/day-chart-capricorn-lagna.json`**

````json
{
  "id": "day-chart-capricorn-lagna",
  "source": "hand",
  "rule_ref": "Tajika yıllık harita: sahamlar, gece değişimi ve 30° kuralı (alıntı yapılmaz); formül tablosu varsha/REVIEW.md",
  "derivation": [
    "Harita (sidereal sayılan boylamlar): Güneş Yay 16,5°, Ay Yengeç 11,25°, Mars Terazi 7,4°, Merkür Yay 2,9°, Jüpiter İkizler 27,1°, Venüs Akrep 11,75°, Satürn Boğa 25,3°.",
    "Yıl lagnası Kova 0° (300°). Güneş lagnadan 316,5° ileride: gündüz.",
    "Punya = Ay − Güneş + lagna: yay 256,5° → 101,25° (204,75°); lagna çıkandan 43,5° ileride: yayın üstünde. 101,25 − 256,5 + 300 → 144,75°: Aslan 24,75°, lordu Güneş, 7. ev.",
    "Vidya = Güneş − Ay + lagna: yay 101,25° → 256,5° (155,25°); lagna çıkandan 198,75° ileride: yayın dışında, 30° eklenir. 256,5 − 101,25 + 300 + 30 → 125,25°: Aslan 5,25°, lordu Güneş, 7. ev.",
    "Yashas = Jüpiter − Punya + lagna: yay 144,75° → 87,1° (302,35°); lagna çıkandan 155,25° ileride: yayın üstünde. 87,1 − 144,75 + 300 → 242,35°: Yay 2,35°, lordu Jüpiter, 11. ev.",
    "Mahatmya = Punya − Mars + lagna: yay 187,4° → 144,75° (317,35°); lagna çıkandan 112,6° ileride: yayın üstünde. 144,75 − 187,4 + 300 → 257,35°: Yay 17,35°, lordu Jüpiter, 11. ev.",
    "Bhratri = Jüpiter − Satürn + lagna: yay 55,3° → 87,1° (31,8°); lagna çıkandan 244,7° ileride: yayın dışında, 30° eklenir. 87,1 − 55,3 + 300 + 30 → 1,8°: Koç 1,8°, lordu Mars, 3. ev.",
    "Pitri = Satürn − Güneş + lagna: yay 256,5° → 55,3° (158,8°); lagna çıkandan 43,5° ileride: yayın üstünde. 55,3 − 256,5 + 300 → 98,8°: Yengeç 8,8°, lordu Ay, 6. ev.",
    "Matri = Ay − Venüs + lagna: yay 221,75° → 101,25° (239,5°); lagna çıkandan 78,25° ileride: yayın üstünde. 101,25 − 221,75 + 300 → 179,5°: Başak 29,5°, lordu Merkür, 8. ev.",
    "Putra = Jüpiter − Ay + lagna: yay 101,25° → 87,1° (345,85°); lagna çıkandan 198,75° ileride: yayın üstünde. 87,1 − 101,25 + 300 → 285,85°: Oğlak 15,85°, lordu Satürn, 12. ev.",
    "Vivaha = Venüs − Satürn + lagna: yay 55,3° → 221,75° (166,45°); lagna çıkandan 244,7° ileride: yayın dışında, 30° eklenir. 221,75 − 55,3 + 300 + 30 → 136,45°: Aslan 16,45°, lordu Güneş, 7. ev.",
    "Karma = Mars − Merkür + lagna: yay 242,9° → 187,4° (304,5°); lagna çıkandan 57,1° ileride: yayın üstünde. 187,4 − 242,9 + 300 → 244,5°: Yay 4,5°, lordu Jüpiter, 11. ev.",
    "Roga = lagna − Ay + lagna: yay 101,25° → 300° (198,75°); lagna çıkandan 198,75° ileride: yayın üstünde. 300 − 101,25 + 300 → 138,75°: Aslan 18,75°, lordu Güneş, 7. ev.",
    "Shatru = Mars − Satürn + lagna: yay 55,3° → 187,4° (132,1°); lagna çıkandan 244,7° ileride: yayın dışında, 30° eklenir. 187,4 − 55,3 + 300 + 30 → 102,1°: Yengeç 12,1°, lordu Ay, 6. ev."
  ],
  "input": {"lagna_lon": 300.0, "lons": [256.5, 101.25, 187.4, 242.9, 87.1, 221.75, 55.3]},
  "expected": {
    "day": true,
    "sahams": [
      {"id": "Punya", "swapped": false, "shifted": false, "lon": 144.75, "sign": "Leo", "lord": "Sun", "house": 7},
      {"id": "Vidya", "swapped": false, "shifted": true, "lon": 125.25, "sign": "Leo", "lord": "Sun", "house": 7},
      {"id": "Yashas", "swapped": false, "shifted": false, "lon": 242.35, "sign": "Sagittarius", "lord": "Jupiter", "house": 11},
      {"id": "Mahatmya", "swapped": false, "shifted": false, "lon": 257.35, "sign": "Sagittarius", "lord": "Jupiter", "house": 11},
      {"id": "Bhratri", "swapped": false, "shifted": true, "lon": 1.8, "sign": "Aries", "lord": "Mars", "house": 3},
      {"id": "Pitri", "swapped": false, "shifted": false, "lon": 98.8, "sign": "Cancer", "lord": "Moon", "house": 6},
      {"id": "Matri", "swapped": false, "shifted": false, "lon": 179.5, "sign": "Virgo", "lord": "Mercury", "house": 8},
      {"id": "Putra", "swapped": false, "shifted": false, "lon": 285.85, "sign": "Capricorn", "lord": "Saturn", "house": 12},
      {"id": "Vivaha", "swapped": false, "shifted": true, "lon": 136.45, "sign": "Leo", "lord": "Sun", "house": 7},
      {"id": "Karma", "swapped": false, "shifted": false, "lon": 244.5, "sign": "Sagittarius", "lord": "Jupiter", "house": 11},
      {"id": "Roga", "swapped": false, "shifted": false, "lon": 138.75, "sign": "Leo", "lord": "Sun", "house": 7},
      {"id": "Shatru", "swapped": false, "shifted": true, "lon": 102.1, "sign": "Cancer", "lord": "Moon", "house": 6}
    ]
  }
}
````

**Yeni dosya: `tests/golden/modules/varsha/saham/day-chart-sagittarius-lagna-all-fallen.json`**

````json
{
  "id": "day-chart-sagittarius-lagna-all-fallen",
  "source": "hand",
  "rule_ref": "Tajika yıllık harita: sahamlar, gece değişimi ve 30° kuralı (alıntı yapılmaz); formül tablosu varsha/REVIEW.md",
  "derivation": [
    "Harita (sidereal sayılan boylamlar): Güneş Terazi 10°, Ay Akrep 3°, Mars Yengeç 28°, Merkür Balık 15°, Jüpiter Oğlak 5°, Venüs Başak 27°, Satürn Koç 20°.",
    "Yıl lagnası Yay 10° (250°). Güneş lagnadan 300° ileride: gündüz.",
    "Punya = Ay − Güneş + lagna: yay 190° → 213° (23°); lagna çıkandan 60° ileride: yayın dışında, 30° eklenir. 213 − 190 + 250 + 30 → 303°: Kova 3°, lordu Satürn, 3. ev.",
    "Vidya = Güneş − Ay + lagna: yay 213° → 190° (337°); lagna çıkandan 37° ileride: yayın üstünde. 190 − 213 + 250 → 227°: Akrep 17°, lordu Mars, 12. ev.",
    "Yashas = Jüpiter − Punya + lagna: yay 303° → 275° (332°); lagna çıkandan 307° ileride: yayın üstünde. 275 − 303 + 250 → 222°: Akrep 12°, lordu Mars, 12. ev.",
    "Mahatmya = Punya − Mars + lagna: yay 118° → 303° (185°); lagna çıkandan 132° ileride: yayın üstünde. 303 − 118 + 250 → 75°: İkizler 15°, lordu Merkür, 7. ev.",
    "Bhratri = Jüpiter − Satürn + lagna: yay 20° → 275° (255°); lagna çıkandan 230° ileride: yayın üstünde. 275 − 20 + 250 → 145°: Aslan 25°, lordu Güneş, 9. ev.",
    "Pitri = Satürn − Güneş + lagna: yay 190° → 20° (190°); lagna çıkandan 60° ileride: yayın üstünde. 20 − 190 + 250 → 80°: İkizler 20°, lordu Merkür, 7. ev.",
    "Matri = Ay − Venüs + lagna: yay 177° → 213° (36°); lagna çıkandan 73° ileride: yayın dışında, 30° eklenir. 213 − 177 + 250 + 30 → 316°: Kova 16°, lordu Satürn, 3. ev.",
    "Putra = Jüpiter − Ay + lagna: yay 213° → 275° (62°); lagna çıkandan 37° ileride: yayın üstünde. 275 − 213 + 250 → 312°: Kova 12°, lordu Satürn, 3. ev.",
    "Vivaha = Venüs − Satürn + lagna: yay 20° → 177° (157°); lagna çıkandan 230° ileride: yayın dışında, 30° eklenir. 177 − 20 + 250 + 30 → 77°: İkizler 17°, lordu Merkür, 7. ev.",
    "Karma = Mars − Merkür + lagna: yay 345° → 118° (133°); lagna çıkandan 265° ileride: yayın dışında, 30° eklenir. 118 − 345 + 250 + 30 → 53°: Boğa 23°, lordu Venüs, 6. ev.",
    "Roga = lagna − Ay + lagna: yay 213° → 250° (37°); lagna çıkandan 37° ileride: yayın üstünde. 250 − 213 + 250 → 287°: Oğlak 17°, lordu Satürn, 2. ev.",
    "Shatru = Mars − Satürn + lagna: yay 20° → 118° (98°); lagna çıkandan 230° ileride: yayın dışında, 30° eklenir. 118 − 20 + 250 + 30 → 18°: Koç 18°, lordu Mars, 5. ev."
  ],
  "input": {"lagna_lon": 250.0, "lons": [190.0, 213.0, 118.0, 345.0, 275.0, 177.0, 20.0]},
  "expected": {
    "day": true,
    "sahams": [
      {"id": "Punya", "swapped": false, "shifted": true, "lon": 303.0, "sign": "Aquarius", "lord": "Saturn", "house": 3},
      {"id": "Vidya", "swapped": false, "shifted": false, "lon": 227.0, "sign": "Scorpio", "lord": "Mars", "house": 12},
      {"id": "Yashas", "swapped": false, "shifted": false, "lon": 222.0, "sign": "Scorpio", "lord": "Mars", "house": 12},
      {"id": "Mahatmya", "swapped": false, "shifted": false, "lon": 75.0, "sign": "Gemini", "lord": "Mercury", "house": 7},
      {"id": "Bhratri", "swapped": false, "shifted": false, "lon": 145.0, "sign": "Leo", "lord": "Sun", "house": 9},
      {"id": "Pitri", "swapped": false, "shifted": false, "lon": 80.0, "sign": "Gemini", "lord": "Mercury", "house": 7},
      {"id": "Matri", "swapped": false, "shifted": true, "lon": 316.0, "sign": "Aquarius", "lord": "Saturn", "house": 3},
      {"id": "Putra", "swapped": false, "shifted": false, "lon": 312.0, "sign": "Aquarius", "lord": "Saturn", "house": 3},
      {"id": "Vivaha", "swapped": false, "shifted": true, "lon": 77.0, "sign": "Gemini", "lord": "Mercury", "house": 7},
      {"id": "Karma", "swapped": false, "shifted": true, "lon": 53.0, "sign": "Taurus", "lord": "Venus", "house": 6},
      {"id": "Roga", "swapped": false, "shifted": false, "lon": 287.0, "sign": "Capricorn", "lord": "Saturn", "house": 2},
      {"id": "Shatru", "swapped": false, "shifted": true, "lon": 18.0, "sign": "Aries", "lord": "Mars", "house": 5}
    ]
  }
}
````

**Yeni dosya: `tests/golden/modules/varsha/saham/night-chart-aquarius-lagna.json`**

````json
{
  "id": "night-chart-aquarius-lagna",
  "source": "hand",
  "rule_ref": "Tajika yıllık harita: sahamlar, gece değişimi ve 30° kuralı (alıntı yapılmaz); formül tablosu varsha/REVIEW.md",
  "derivation": [
    "Harita (sidereal sayılan boylamlar): Güneş Koç 10°, Ay Boğa 3°, Mars Akrep 5°, Merkür Koç 20°, Jüpiter Aslan 16°, Venüs Balık 27°, Satürn Kova 10°.",
    "Yıl lagnası Kova 22,87° (322,87°). Güneş lagnadan 47,13° ileride: gece.",
    "Punya (gece biçimi) = Güneş − Ay + lagna: yay 33° → 10° (337°); lagna çıkandan 289,87° ileride: yayın üstünde. 10 − 33 + 322,87 → 299,87°: Oğlak 29,87°, lordu Satürn, 12. ev.",
    "Vidya (gece biçimi) = Ay − Güneş + lagna: yay 10° → 33° (23°); lagna çıkandan 312,87° ileride: yayın dışında, 30° eklenir. 33 − 10 + 322,87 + 30 → 15,87°: Koç 15,87°, lordu Mars, 3. ev.",
    "Yashas (gece biçimi) = Punya − Jüpiter + lagna: yay 136° → 299,87° (163,87°); lagna çıkandan 186,87° ileride: yayın dışında, 30° eklenir. 299,87 − 136 + 322,87 + 30 → 156,74°: Başak 6,74°, lordu Merkür, 8. ev.",
    "Mahatmya (gece biçimi) = Mars − Punya + lagna: yay 299,87° → 215° (275,13°); lagna çıkandan 23° ileride: yayın üstünde. 215 − 299,87 + 322,87 → 238°: Akrep 28°, lordu Mars, 10. ev.",
    "Bhratri = Jüpiter − Satürn + lagna: yay 310° → 136° (186°); lagna çıkandan 12,87° ileride: yayın üstünde. 136 − 310 + 322,87 → 148,87°: Aslan 28,87°, lordu Güneş, 7. ev.",
    "Pitri (gece biçimi) = Güneş − Satürn + lagna: yay 310° → 10° (60°); lagna çıkandan 12,87° ileride: yayın üstünde. 10 − 310 + 322,87 → 22,87°: Koç 22,87°, lordu Mars, 3. ev.",
    "Matri (gece biçimi) = Venüs − Ay + lagna: yay 33° → 357° (324°); lagna çıkandan 289,87° ileride: yayın üstünde. 357 − 33 + 322,87 → 286,87°: Oğlak 16,87°, lordu Satürn, 12. ev.",
    "Putra = Jüpiter − Ay + lagna: yay 33° → 136° (103°); lagna çıkandan 289,87° ileride: yayın dışında, 30° eklenir. 136 − 33 + 322,87 + 30 → 95,87°: Yengeç 5,87°, lordu Ay, 6. ev.",
    "Vivaha = Venüs − Satürn + lagna: yay 310° → 357° (47°); lagna çıkandan 12,87° ileride: yayın üstünde. 357 − 310 + 322,87 → 9,87°: Koç 9,87°, lordu Mars, 3. ev.",
    "Karma (gece biçimi) = Merkür − Mars + lagna: yay 215° → 20° (165°); lagna çıkandan 107,87° ileride: yayın üstünde. 20 − 215 + 322,87 → 127,87°: Aslan 7,87°, lordu Güneş, 7. ev.",
    "Roga = lagna − Ay + lagna: yay 33° → 322,87° (289,87°); lagna çıkandan 289,87° ileride: yayın üstünde. 322,87 − 33 + 322,87 → 252,74°: Yay 12,74°, lordu Jüpiter, 11. ev.",
    "Shatru (gece biçimi) = Satürn − Mars + lagna: yay 215° → 310° (95°); lagna çıkandan 107,87° ileride: yayın dışında, 30° eklenir. 310 − 215 + 322,87 + 30 → 87,87°: İkizler 27,87°, lordu Merkür, 5. ev."
  ],
  "input": {"lagna_lon": 322.87, "lons": [10.0, 33.0, 215.0, 20.0, 136.0, 357.0, 310.0]},
  "expected": {
    "day": false,
    "sahams": [
      {"id": "Punya", "swapped": true, "shifted": false, "lon": 299.87, "sign": "Capricorn", "lord": "Saturn", "house": 12},
      {"id": "Vidya", "swapped": true, "shifted": true, "lon": 15.87, "sign": "Aries", "lord": "Mars", "house": 3},
      {"id": "Yashas", "swapped": true, "shifted": true, "lon": 156.74, "sign": "Virgo", "lord": "Mercury", "house": 8},
      {"id": "Mahatmya", "swapped": true, "shifted": false, "lon": 238.0, "sign": "Scorpio", "lord": "Mars", "house": 10},
      {"id": "Bhratri", "swapped": false, "shifted": false, "lon": 148.87, "sign": "Leo", "lord": "Sun", "house": 7},
      {"id": "Pitri", "swapped": true, "shifted": false, "lon": 22.87, "sign": "Aries", "lord": "Mars", "house": 3},
      {"id": "Matri", "swapped": true, "shifted": false, "lon": 286.87, "sign": "Capricorn", "lord": "Saturn", "house": 12},
      {"id": "Putra", "swapped": false, "shifted": true, "lon": 95.87, "sign": "Cancer", "lord": "Moon", "house": 6},
      {"id": "Vivaha", "swapped": false, "shifted": false, "lon": 9.87, "sign": "Aries", "lord": "Mars", "house": 3},
      {"id": "Karma", "swapped": true, "shifted": false, "lon": 127.87, "sign": "Leo", "lord": "Sun", "house": 7},
      {"id": "Roga", "swapped": false, "shifted": false, "lon": 252.74, "sign": "Sagittarius", "lord": "Jupiter", "house": 11},
      {"id": "Shatru", "swapped": true, "shifted": true, "lon": 87.87, "sign": "Gemini", "lord": "Mercury", "house": 5}
    ]
  }
}
````

**Yeni dosya: `tests/golden/modules/varsha/saham/night-chart-aries-lagna.json`**

````json
{
  "id": "night-chart-aries-lagna",
  "source": "hand",
  "rule_ref": "Tajika yıllık harita: sahamlar, gece değişimi ve 30° kuralı (alıntı yapılmaz); formül tablosu varsha/REVIEW.md",
  "derivation": [
    "Harita (sidereal sayılan boylamlar): Güneş İkizler 14,2°, Ay Akrep 21,5°, Mars Boğa 9,75°, Merkür İkizler 28,1°, Jüpiter Başak 3,4°, Venüs Yengeç 17°, Satürn Oğlak 12,6°.",
    "Yıl lagnası Koç 12° (12°). Güneş lagnadan 62,2° ileride: gece.",
    "Punya (gece biçimi) = Güneş − Ay + lagna: yay 231,5° → 74,2° (202,7°); lagna çıkandan 140,5° ileride: yayın üstünde. 74,2 − 231,5 + 12 → 214,7°: Akrep 4,7°, lordu Mars, 8. ev.",
    "Vidya (gece biçimi) = Ay − Güneş + lagna: yay 74,2° → 231,5° (157,3°); lagna çıkandan 297,8° ileride: yayın dışında, 30° eklenir. 231,5 − 74,2 + 12 + 30 → 199,3°: Terazi 19,3°, lordu Venüs, 7. ev.",
    "Yashas (gece biçimi) = Punya − Jüpiter + lagna: yay 153,4° → 214,7° (61,3°); lagna çıkandan 218,6° ileride: yayın dışında, 30° eklenir. 214,7 − 153,4 + 12 + 30 → 103,3°: Yengeç 13,3°, lordu Ay, 4. ev.",
    "Mahatmya (gece biçimi) = Mars − Punya + lagna: yay 214,7° → 39,75° (185,05°); lagna çıkandan 157,3° ileride: yayın üstünde. 39,75 − 214,7 + 12 → 197,05°: Terazi 17,05°, lordu Venüs, 7. ev.",
    "Bhratri = Jüpiter − Satürn + lagna: yay 282,6° → 153,4° (230,8°); lagna çıkandan 89,4° ileride: yayın üstünde. 153,4 − 282,6 + 12 → 242,8°: Yay 2,8°, lordu Jüpiter, 9. ev.",
    "Pitri (gece biçimi) = Güneş − Satürn + lagna: yay 282,6° → 74,2° (151,6°); lagna çıkandan 89,4° ileride: yayın üstünde. 74,2 − 282,6 + 12 → 163,6°: Başak 13,6°, lordu Merkür, 6. ev.",
    "Matri (gece biçimi) = Venüs − Ay + lagna: yay 231,5° → 107° (235,5°); lagna çıkandan 140,5° ileride: yayın üstünde. 107 − 231,5 + 12 → 247,5°: Yay 7,5°, lordu Jüpiter, 9. ev.",
    "Putra = Jüpiter − Ay + lagna: yay 231,5° → 153,4° (281,9°); lagna çıkandan 140,5° ileride: yayın üstünde. 153,4 − 231,5 + 12 → 293,9°: Oğlak 23,9°, lordu Satürn, 10. ev.",
    "Vivaha = Venüs − Satürn + lagna: yay 282,6° → 107° (184,4°); lagna çıkandan 89,4° ileride: yayın üstünde. 107 − 282,6 + 12 → 196,4°: Terazi 16,4°, lordu Venüs, 7. ev.",
    "Karma (gece biçimi) = Merkür − Mars + lagna: yay 39,75° → 88,1° (48,35°); lagna çıkandan 332,25° ileride: yayın dışında, 30° eklenir. 88,1 − 39,75 + 12 + 30 → 90,35°: Yengeç 0,35°, lordu Ay, 4. ev.",
    "Roga = lagna − Ay + lagna: yay 231,5° → 12° (140,5°); lagna çıkandan 140,5° ileride: yayın üstünde. 12 − 231,5 + 12 → 152,5°: Başak 2,5°, lordu Merkür, 6. ev.",
    "Shatru (gece biçimi) = Satürn − Mars + lagna: yay 39,75° → 282,6° (242,85°); lagna çıkandan 332,25° ileride: yayın dışında, 30° eklenir. 282,6 − 39,75 + 12 + 30 → 284,85°: Oğlak 14,85°, lordu Satürn, 10. ev."
  ],
  "input": {"lagna_lon": 12.0, "lons": [74.2, 231.5, 39.75, 88.1, 153.4, 107.0, 282.6]},
  "expected": {
    "day": false,
    "sahams": [
      {"id": "Punya", "swapped": true, "shifted": false, "lon": 214.7, "sign": "Scorpio", "lord": "Mars", "house": 8},
      {"id": "Vidya", "swapped": true, "shifted": true, "lon": 199.3, "sign": "Libra", "lord": "Venus", "house": 7},
      {"id": "Yashas", "swapped": true, "shifted": true, "lon": 103.3, "sign": "Cancer", "lord": "Moon", "house": 4},
      {"id": "Mahatmya", "swapped": true, "shifted": false, "lon": 197.05, "sign": "Libra", "lord": "Venus", "house": 7},
      {"id": "Bhratri", "swapped": false, "shifted": false, "lon": 242.8, "sign": "Sagittarius", "lord": "Jupiter", "house": 9},
      {"id": "Pitri", "swapped": true, "shifted": false, "lon": 163.6, "sign": "Virgo", "lord": "Mercury", "house": 6},
      {"id": "Matri", "swapped": true, "shifted": false, "lon": 247.5, "sign": "Sagittarius", "lord": "Jupiter", "house": 9},
      {"id": "Putra", "swapped": false, "shifted": false, "lon": 293.9, "sign": "Capricorn", "lord": "Saturn", "house": 10},
      {"id": "Vivaha", "swapped": false, "shifted": false, "lon": 196.4, "sign": "Libra", "lord": "Venus", "house": 7},
      {"id": "Karma", "swapped": true, "shifted": true, "lon": 90.35, "sign": "Cancer", "lord": "Moon", "house": 4},
      {"id": "Roga", "swapped": false, "shifted": false, "lon": 152.5, "sign": "Virgo", "lord": "Mercury", "house": 6},
      {"id": "Shatru", "swapped": true, "shifted": true, "lon": 284.85, "sign": "Capricorn", "lord": "Saturn", "house": 10}
    ]
  }
}
````

- [ ] **Step 2: El örneği testine saham dizisi**

````diff
diff --git a/crates/jyotish-core/tests/tajika_golden.rs b/crates/jyotish-core/tests/tajika_golden.rs
index 0999373..46436c8 100644
--- a/crates/jyotish-core/tests/tajika_golden.rs
+++ b/crates/jyotish-core/tests/tajika_golden.rs
@@ -1,14 +1,15 @@
 //! Varshaphala II el örnekleri (yol haritası §4.14, Plan 28; ileri modüller spec'i §13): beklenen
 //! değerler kuraldan elle türetilir (`derivation`), başka yazılımın çıktısı olamaz (K9). Alt
-//! klasörler `tests/golden/modules/varsha/` altındadır: `panchavargiya/` (beş kalem ve bala) ve
-//! `year_lord/` (beş görev, adaylar ve seçim). Tablolar ve onay bekleyen varyant noktaları
-//! `varsha/REVIEW.md`'dedir. Boylamlar sidereal sayılır (rasi çerçevesi).
+//! klasörler `tests/golden/modules/varsha/` altındadır: `panchavargiya/` (beş kalem ve bala),
+//! `year_lord/` (beş görev, adaylar ve seçim) ve `saham/` (on iki saham, gece biçimi ve 30°
+//! kuralı). Tablolar ve onay bekleyen varyant noktaları `varsha/REVIEW.md`'dedir. Boylamlar
+//! sidereal sayılır (rasi çerçevesi).
 
 use std::path::PathBuf;
 
 use jyotish_core::varsha::{
-    is_day_chart, panchavargiya_bala, year_facts, year_lord, PanchaPart, PanchaStanding,
-    TajikaAspectKind, YearLordRule, YearOffice,
+    is_day_chart, panchavargiya_bala, sahams, year_facts, year_lord, PanchaPart, PanchaStanding,
+    SahamId, TajikaAspectKind, YearLordRule, YearOffice, SAHAM_FORMULAS,
 };
 use jyotish_core::{Graha, Sign};
 use serde::de::DeserializeOwned;
@@ -17,6 +18,7 @@ use serde::Deserialize;
 /// Örnek silmek testi düşürür.
 const MIN_PANCHAVARGIYA: usize = 8;
 const MIN_YEAR_LORD: usize = 5;
+const MIN_SAHAM: usize = 4;
 /// Örneklerdeki puanlar altı ondalığa yuvarlanmıştır.
 const POINT_TOLERANCE: f64 = 1e-6;
 
@@ -293,3 +295,96 @@ fn the_fixtures_cover_the_standings_the_offices_and_the_rules() {
     // Eşitlik kuralları (daha çok görev, görev sırası) gerçek konumlarda uccha puanının
     // sürekliliği yüzünden kurulamaz: `year_lord.rs`'in birim testlerindedir.
 }
+
+/// Yıl lagnası ve yıllık haritanın yedi grahası.
+#[derive(Debug, Deserialize)]
+#[serde(deny_unknown_fields)]
+struct SahamInput {
+    lagna_lon: f64,
+    lons: [f64; 7],
+}
+
+#[derive(Debug, Deserialize)]
+#[serde(deny_unknown_fields)]
+struct SahamRow {
+    id: SahamId,
+    swapped: bool,
+    shifted: bool,
+    lon: f64,
+    sign: Sign,
+    lord: Graha,
+    house: u8,
+}
+
+#[derive(Debug, Deserialize)]
+#[serde(deny_unknown_fields)]
+struct SahamExpected {
+    day: bool,
+    sahams: Vec<SahamRow>,
+}
+
+fn saham_fixtures() -> Vec<Fixture<SahamExpected, SahamInput>> {
+    load("saham", MIN_SAHAM)
+}
+
+#[test]
+fn saham_fixtures_match_the_engine() {
+    for f in saham_fixtures() {
+        let day = is_day_chart(f.input.lagna_lon, f.input.lons[0]);
+        assert_eq!(day, f.expected.day, "{}: day", f.id);
+        let got = sahams(f.input.lagna_lon, &f.input.lons, day);
+        assert_eq!(got.len(), f.expected.sahams.len(), "{}", f.id);
+        for (s, want) in got.iter().zip(&f.expected.sahams) {
+            assert_eq!(
+                (s.id, s.swapped, s.shifted, s.sign, s.lord, s.house),
+                (
+                    want.id,
+                    want.swapped,
+                    want.shifted,
+                    want.sign,
+                    want.lord,
+                    want.house
+                ),
+                "{}",
+                f.id
+            );
+            close(s.lon, want.lon, &f.id, "saham lon");
+            // Örneğin kendi tutarlılığı: burç boylamdan okunur.
+            assert_eq!(want.sign, Sign::of(want.lon), "{}: {:?}", f.id, want.id);
+        }
+    }
+}
+
+#[test]
+fn the_saham_fixtures_list_the_whole_table_by_day_and_by_night() {
+    let fixtures = saham_fixtures();
+    assert!(fixtures.iter().any(|f| f.expected.day));
+    assert!(fixtures.iter().any(|f| !f.expected.day));
+    for f in &fixtures {
+        // Her örnek on iki sahamı tablo sırasında yazar.
+        let ids: Vec<SahamId> = f.expected.sahams.iter().map(|s| s.id).collect();
+        let table: Vec<SahamId> = SAHAM_FORMULAS.iter().map(|x| x.id).collect();
+        assert_eq!(ids, table, "{}", f.id);
+        // Gece biçimi yalnızca gece haritasında ve yalnızca işaretli sahamlarda kullanılır.
+        for (row, formula) in f.expected.sahams.iter().zip(SAHAM_FORMULAS) {
+            assert_eq!(
+                row.swapped,
+                formula.night_swap && !f.expected.day,
+                "{}: {:?}",
+                f.id,
+                row.id
+            );
+        }
+    }
+    let rows: Vec<&SahamRow> = fixtures.iter().flat_map(|f| &f.expected.sahams).collect();
+    // 30° kuralı iki yönde de görülür; Roga'da lagna yayın ucudur ve hiç eklenmez.
+    assert!(rows.iter().filter(|r| r.shifted).count() >= 10);
+    assert!(rows.iter().filter(|r| !r.shifted).count() >= 10);
+    assert!(rows
+        .iter()
+        .filter(|r| r.id == SahamId::Roga)
+        .all(|r| !r.shifted));
+    // Punya, gündüz ve gece örneklerinin ikisinde de vardır ve gece biçimi görülür.
+    assert!(rows.iter().any(|r| r.id == SahamId::Punya && r.swapped));
+    assert!(rows.iter().any(|r| r.id == SahamId::Punya && !r.swapped));
+}
````

- [ ] **Step 3: Gerçek motorla çapraz denetim**

Gündüz-gece okuması (D3) burada ikinci bir tanımla karşılaştırılır: yıllık haritanın panchangı dönüşten önceki son gün doğumunu ve onu izleyen gün batımını taşır. İki tanım ufka birkaç dakika uzakta ayrışabilir (kırılma ve diskin kenarı); on dakikadan yakın dönüşler sayılır ama karşılaştırılmaz.

**Yeni dosya: `app/src-tauri/tests/tajika.rs`**

````rust
//! Varshaphala raporunun Tajika bölümü, gerçek `Engine` ile (yol haritası §4.14, Plan 28; ileri
//! modüller spec'i §13). Tek test: süreçte yalnızca bir SE örneği açılabilir. Ayrı dosyadır:
//! `tests/varsha.rs` ve `tests/modules.rs` değişmez. Üç çapraz denetim: gündüz-gece okuması
//! yıllık haritanın gün doğumu ve batımıyla; yıl lordu seçimi adayların dökümünden yeniden;
//! sahamlar yıllık haritanın boylamlarından ayrı bir yazımla.

use std::path::PathBuf;

use atlas::Timestamp;
use ephemeris::Engine;
use jyotish_core::dignity::sign_lord;
use jyotish_core::varsha::{
    SahamId, SahamPoint, TajikaReport, YearLordRule, YearOffice, MAX_VARSHA_AGE, TAJIKA_METHOD,
};
use jyotish_core::{Chart, ChartInput, Graha, Sign};
use jyotish_desk_lib::muhurta_commands::MuhurtaPlace;
use jyotish_desk_lib::varsha_commands::compute_varsha_blocking;
use serde_json::Value;
use store::TzChoice;

/// Ufka bu denli yakın (gün) dönüşlerde iki gündüz tanımı ayrışabilir: lagna Güneş'in merkezinin
/// geometrik ufkudur; gün doğumu kırılmayı ve diskin kenarını da sayar.
const HORIZON_MARGIN_DAYS: f64 = 10.0 / 1440.0;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// `tests/golden/*.json` fixture'larının anları (ad, girdi).
fn golden_inputs() -> Vec<(String, ChartInput)> {
    let dir = root().join("../../tests/golden");
    let mut out: Vec<(String, ChartInput)> = std::fs::read_dir(&dir)
        .expect("golden dir")
        .map(|e| e.expect("dir entry").path())
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .map(|p| {
            let v: Value =
                serde_json::from_str(&std::fs::read_to_string(&p).expect("read fixture"))
                    .expect("parse fixture");
            let num = |k: &str| v["input"][k].as_f64().expect("number");
            let input = ChartInput {
                jd_ut: num("jd_ut"),
                lat: num("lat"),
                lon: num("lon"),
                settings: serde_json::from_value(v["settings"].clone()).expect("settings"),
                time_known: true,
                lagna_number: None,
            };
            (v["id"].as_str().expect("id").to_owned(), input)
        })
        .collect();
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out
}

fn wrap(deg: f64) -> f64 {
    deg.rem_euclid(360.0)
}

/// Sahamın ikinci yazımı: iki yayın toplamı çıkan → eksilen yayını veriyorsa lagna aradadır.
fn saham_by_arcs(minuend: f64, subtrahend: f64, lagna: f64) -> (f64, bool) {
    let whole = wrap(minuend - subtrahend);
    let between = (wrap(lagna - subtrahend) + wrap(minuend - lagna) - whole).abs() < 1e-9;
    let shift = if between { 0.0 } else { 30.0 };
    (wrap(minuend - subtrahend + lagna + shift), !between)
}

fn check_year_lord(id: &str, chart: &Chart, t: &TajikaReport, holders: [Graha; 3]) {
    let y = &t.year_lord;
    let holder = |office: YearOffice| {
        y.candidates
            .iter()
            .find(|c| c.offices.contains(&office))
            .unwrap_or_else(|| panic!("{id}: {office:?} has no candidate"))
            .graha
    };
    // Tablo riski taşımayan üç görev Plan 27'nin olgularıdır; gün-gece lordu haritadan okunur.
    assert_eq!(holder(YearOffice::MunthaLord), holders[0], "{id}");
    assert_eq!(holder(YearOffice::NatalLagnaLord), holders[1], "{id}");
    assert_eq!(holder(YearOffice::AnnualLagnaLord), holders[2], "{id}");
    let luminary = if t.day { Graha::Sun } else { Graha::Moon };
    assert_eq!(
        holder(YearOffice::DayNightLord),
        sign_lord(chart.grahas[luminary as usize].sign),
        "{id}: day-night lord"
    );
    assert!(!holder(YearOffice::TrirashiLord).is_node(), "{id}");
    let offices: usize = y.candidates.iter().map(|c| c.offices.len()).sum();
    assert_eq!(offices, 5, "{id}: five offices");
    for c in &y.candidates {
        let g = &chart.grahas[c.graha as usize];
        assert_eq!(c.lagna_house, g.sign.house_from(chart.lagna.sign), "{id}");
        assert_eq!(
            c.lagna_aspect.is_some(),
            !matches!(c.lagna_house, 2 | 6 | 8 | 12),
            "{id}: {:?}",
            c.graha
        );
        let b = &c.bala;
        let sum =
            b.kshetra.points + b.uccha + b.hadda.points + b.drekkana.points + b.navamsha.points;
        assert!((sum - b.total).abs() < 1e-9 && (b.total / 4.0 - b.bala).abs() < 1e-9);
        assert!(b.bala > 3.0 && b.bala <= 20.0, "{id}: bala {}", b.bala);
        assert_eq!(b.kshetra.lord, sign_lord(g.sign), "{id}: sign lord");
    }
    // Seçim, dökümden yeniden: lagnaya bakanların en güçlüsü; hiçbiri bakmıyorsa muntha lordu.
    let seeing: Vec<_> = y
        .candidates
        .iter()
        .filter(|c| c.lagna_aspect.is_some())
        .collect();
    match y.rule {
        YearLordRule::MunthaLord => {
            assert!(seeing.is_empty(), "{id}");
            assert_eq!(y.lord, holders[0], "{id}");
        }
        _ => {
            let chosen = seeing
                .iter()
                .find(|c| c.graha == y.lord)
                .unwrap_or_else(|| panic!("{id}: the lord must aspect the lagna"));
            assert!(
                seeing
                    .iter()
                    .all(|c| c.bala.bala <= chosen.bala.bala + 1e-9),
                "{id}: a stronger aspecting candidate exists"
            );
        }
    }
}

fn check_sahams(id: &str, chart: &Chart, t: &TajikaReport) {
    let lagna = chart.lagna.lon;
    assert_eq!(t.sahams.len(), 12, "{id}");
    let mut found: Vec<(SahamId, f64)> = Vec::new();
    for s in &t.sahams {
        let value = |p: SahamPoint| match p {
            SahamPoint::Graha(g) => chart.grahas[g as usize].lon,
            SahamPoint::Lagna => lagna,
            SahamPoint::Saham(other) => {
                found
                    .iter()
                    .find(|(x, _)| *x == other)
                    .unwrap_or_else(|| panic!("{id}: {other:?} not yet computed"))
                    .1
            }
        };
        let (lon, shifted) = saham_by_arcs(value(s.minuend), value(s.subtrahend), lagna);
        let off = wrap(lon - s.lon);
        assert!(off.min(360.0 - off) < 1e-6, "{id}: {:?} lon", s.id);
        assert_eq!(shifted, s.shifted, "{id}: {:?} thirty degree rule", s.id);
        assert_eq!(s.sign, Sign::of(s.lon), "{id}: {:?}", s.id);
        assert_eq!(s.lord, sign_lord(s.sign), "{id}: {:?}", s.id);
        assert_eq!(
            s.house,
            s.sign.house_from(chart.lagna.sign),
            "{id}: {:?}",
            s.id
        );
        // Gece biçimi yalnızca gece haritasında kullanılır.
        assert!(!(s.swapped && t.day), "{id}: {:?}", s.id);
        found.push((s.id, s.lon));
    }
    // Punya'nın gündüz biçimi Ay − Güneş + lagna, gece biçimi Güneş − Ay + lagna'dır.
    let (sun, moon) = (chart.grahas[0].lon, chart.grahas[1].lon);
    let (a, b) = if t.day { (moon, sun) } else { (sun, moon) };
    let off = wrap(saham_by_arcs(a, b, lagna).0 - found[0].1);
    assert_eq!(found[0].0, SahamId::Punya);
    assert!(off.min(360.0 - off) < 1e-6, "{id}: punya");
}

#[test]
fn the_tajika_section_agrees_with_the_annual_chart_on_the_real_engine() {
    let engine = Engine::spawn(root().join("../../data/ephe")).expect("spawn engine");
    let now = Timestamp::from_second(1_795_600_800).expect("timestamp");
    let (mut days, mut nights, mut near_horizon, mut fallbacks, mut reports) = (0, 0, 0, 0, 0);
    for (name, input) in golden_inputs() {
        let place = MuhurtaPlace {
            lat: input.lat,
            lon: input.lon,
            tz: TzChoice::Fixed(0),
        };
        for age in (0..=MAX_VARSHA_AGE).step_by(3) {
            let id = format!("{name} age {age}");
            let view =
                compute_varsha_blocking(&engine, input.clone(), Some(age), place.clone(), now)
                    .unwrap_or_else(|e| panic!("{id}: {e:?}"));
            let r = view.report;
            let chart = r.chart.as_ref().expect("annual chart");
            let facts = r.facts.expect("facts");
            let t = r.tajika.as_ref().expect("tajika");
            assert_eq!(t.method, TAJIKA_METHOD);
            reports += 1;
            // Gündüz-gece: yıllık haritanın panchangı dönüşten önceki son gün doğumunu ve onu
            // izleyen gün batımını taşır; dönüş gün batımından önceyse gündüzdür.
            if let (Some(rise), Some(set)) =
                (chart.panchang.sunrise_jd_ut, chart.panchang.sunset_jd_ut)
            {
                let near = (r.start_jd_ut - rise).abs() < HORIZON_MARGIN_DAYS
                    || (r.start_jd_ut - set).abs() < HORIZON_MARGIN_DAYS;
                if near {
                    near_horizon += 1;
                } else {
                    assert_eq!(
                        t.day,
                        r.start_jd_ut < set,
                        "{id}: day by sunrise and sunset"
                    );
                }
            }
            if t.day {
                days += 1;
            } else {
                nights += 1;
            }
            check_year_lord(
                &id,
                chart,
                t,
                [facts.muntha.lord, facts.natal_lagna_lord, facts.lagna_lord],
            );
            if t.year_lord.rule == YearLordRule::MunthaLord {
                fallbacks += 1;
            }
            check_sahams(&id, chart, t);
        }
    }
    eprintln!(
        "tajika: {reports} reports, {days} day, {nights} night, {near_horizon} near the horizon, {fallbacks} muntha-lord fallbacks"
    );
    // Örneklem iki durumu da görmüş olmalı.
    assert!(days > 10 && nights > 10, "{days} day, {nights} night");

    // Doğum saati bilinmiyorsa bölüm yoktur (K2).
    let (_, mut unknown) = golden_inputs().remove(0);
    unknown.time_known = false;
    let place = MuhurtaPlace {
        lat: unknown.lat,
        lon: unknown.lon,
        tz: TzChoice::Fixed(0),
    };
    let view = compute_varsha_blocking(&engine, unknown, Some(26), place, now).expect("varsha");
    assert!(view.report.tajika.is_none() && view.report.chart.is_none());
}
````

- [ ] **Step 4: REVIEW'in Plan 28 bölümü ve golden README**

Bölüm `REVIEW.md`'nin sonuna eklenir; Plan 27'nin bölümü değişmez. T5–T8'in "Onay" sütunları ve 13–40. noktaların "Durum" sütunu **doldurulmaz**: yalnızca sahibi doldurur. Tablolar çekirdekteki sabitlerle aynı hücreleri taşır; bir hücre değişirse sabit, ikinci yazım, el örnekleri ve bu tablo birlikte değişir.

````diff
diff --git a/tests/golden/modules/varsha/REVIEW.md b/tests/golden/modules/varsha/REVIEW.md
index 27b5ff5..cf998df 100644
--- a/tests/golden/modules/varsha/REVIEW.md
+++ b/tests/golden/modules/varsha/REVIEW.md
@@ -111,3 +111,219 @@ bulduğu farkları yazar.
 |---|---|---|
 | Plan 27'yi yazan oturum (örneklerin yazarı) | 2026-11-28 | Örnekler, motorun kaynağından ayrı yazılmış bir türetmeyle kural metninden üretildi ve motorla karşılaştırıldı: `muntha/` beş örnek; `mudda/` dokuz örnek, 81 dönem bitişi ve üç örnekte 27 alt dönem bitişi; fark yok. Sınır: türetmeyi ve motoru aynı yazar yazdı; kuralın okunuşundaki ortak bir yanlış ikisinde de aynıdır. Bu kayıt aritmetiği ve kuralların uygulanışını doğrular, okuma seçimlerini (yukarıdaki onay tablosu) değil. |
 | Plan 27 Task 8'i yürüten ajan (örnekleri yazan oturum dışında) | 2026-11-28 | 14/14 uyuştu: beş muntha örneği; dokuz mudda örneğinde 81 dönem ve 27 alt dönem bitişi, fark yok. Hesap yalnızca `input`'tan ve bu dosyanın kural ve tablolarından başlar, motoru çalıştırmaz. Sınır: yürüten ajan aynı planın kodunu da yazdı; bu kayıt kuralların uygulanışını ve aritmetiği doğrular, okuma seçimlerini (onay tablosu) değil. |
+
+# Varshaphala II (Plan 28): Tajika bakışları, panchavargiya bala, yıl lordu ve sahamlar
+
+Kaynak: eksikler yol haritası §4.14 (ikinci yarı) ve Plan 28'in kararları; klasik dayanak Tajika
+geleneğinin yıl lordu ve saham bölümleridir (genel gönderme; alıntı yapılmaz). Sahibi tabloları
+sağlamadı: aşağıdaki **her tablo bellekten aktarılmıştır** (yol haritası Y4) ve hücre hücre basılı
+bir kaynakla karşılaştırılmayı bekler. Onaya dek Varshaphala panelinin yıl lordu ve saham
+bölümleri "doğrulanmamış tablo" notunu taşır. Yöntem kimliği `varsha.tajika_v1`'dir; bir hücre ya
+da okuma değişirse önce bu dosya ve el örnekleri, sonra kod değişir ve kimlik `v2` olur.
+
+Bu dizine üç dizi eklenir; hepsi `crates/jyotish-core/tests/tajika_golden.rs` ile yüklenir:
+
+- `panchavargiya/`: yıllık haritanın yedi grahasının boylamı (sidereal sayılır) ve puanı sorulan
+  graha. Her dosya beş kalemi (lord, durum, puan), toplamı ve balayı yazar.
+- `year_lord/`: iki lagna boylamı, tamamlanan yıl ve yedi graha. Her dosya gündüz-gece okumasını,
+  beş görevi tutan grahaları, adayların balasını ve lagnaya bakışını, seçilen lordu ve kuralı
+  yazar.
+- `saham/`: yıl lagnası ve yedi graha. Her dosya on iki sahamın boylamını, burcunu, lordunu,
+  evini, gece biçiminin kullanılıp kullanılmadığını ve 30° eklenip eklenmediğini yazar.
+
+Gerçek motorla çapraz denetim `app/src-tauri/tests/tajika.rs`'tedir: gündüz-gece okuması yıllık
+haritanın gün doğumu ve batımıyla, seçim adayların dökümünden, sahamlar haritanın boylamlarından
+ayrı bir yazımla yeniden kurulur.
+
+## Okuma kuralları (11–25)
+
+11. **Gündüz ve gece.** Dönüş anında Güneş yıllık haritanın ufkunun üstündeyse yıl gündüz
+    yılıdır. Güneş, lagnadan ileri sayınca 180° ile 360° arasındaysa ufkun üstündedir (lagnadan
+    sayılan 7–12. eşit evler). Tam ufukta: batarken gündüz, doğarken gece sayılır.
+12. **Tajika bakışı.** Bakış burçtan burca sayılır (bakanın burcu 1): T1 tablosu. Bakış
+    karşılıklıdır: 3. burca bakan, 11. burçtan bakılır ve tür aynıdır. Yalnızca yedi graha bakar;
+    düğümlerin bakışı yoktur.
+13. **Deeptamsha ve orb.** Her grahanın deeptamshası T2'dedir. İki graha arasındaki bakışın orbu
+    iki deeptamshanın ortalamasıdır. Bakışın tam açısı `(sayım − 1) × 30°`'dir; iki grahanın
+    arasındaki yayın tam açıdan uzaklığı orbu aşmıyorsa (sınır dahil) bakış "orb içinde"dir.
+    Bakışa güç puanı verilmez.
+14. **Tajika dostluğu.** Bir grahadan sayınca 3, 5, 9 ve 11. burçtaki graha dostudur; 1, 4, 7 ve
+    10. burçtaki düşmanıdır; 2, 6, 8 ve 12. burçtaki nötrdür. Sayım yıllık haritanın burçlarından
+    yapılır ve iki yönden aynı sonucu verir.
+15. **Panchavargiya bala.** Yedi grahanın her biri için beş kalem toplanır (T3): kshetra, uccha,
+    hadda, drekkana, navamsha. Uccha dışındaki dört kalemde puan, grahanın bulunduğu dilimin
+    lordunun grahaya durumundan okunur: lord grahanın kendisiyse tam puan; dostuysa dörtte üç;
+    nötrse yarım; düşmanıysa çeyrek. Durum 14. kuraldaki dostluktur. Toplam 80 üzerindendir; bala
+    toplamın dörtte biridir (20 üzerinden).
+16. **Uccha.** Grahanın derin düşüş noktasından açısal uzaklığı (en çok 180°) dokuza bölünür:
+    derin yücelmede 20, derin düşüşte 0 (T4).
+17. **Hadda.** Burç içi derece T5 tablosundaki dilime düşer; dilimin bitiş derecesi sonraki
+    dilime aittir. Güneş'in ve Ay'ın haddası yoktur: ikisi hadda kaleminde hiçbir zaman tam puan
+    almaz.
+18. **Drekkana.** Tajika drekkana lordları kullanılır (T6): otuz altı on derecelik dilim, Koç'un
+    ilk diliminden başlayarak Mars, Güneş, Venüs, Merkür, Ay, Satürn, Jüpiter sırasını yineler.
+19. **Navamsha.** Uygulamanın ortak navamsha bölümüdür (D9); kalemin lordu navamsha burcunun
+    lordudur.
+20. **Beş görev.** (1) Muntha lordu; (2) doğum lagnasının lordu; (3) yıl lagnasının lordu;
+    (4) üçlülük lordu: yıl lagnasının burcundan, gündüz ve gece ayrı (T7); (5) gün-gece lordu:
+    gündüz Güneş'in, gece Ay'ın yıllık haritada bulunduğu burcun lordu. Bir graha birden çok
+    görev tutabilir; adaylar görev tutan ayrı grahalardır. Düğümler görev tutamaz.
+21. **Lagnaya bakış.** Adayın burcu yıl lagnasının burcundan sayılır; 1, 3, 4, 5, 7, 9, 10 ve
+    11. burçtaki aday lagnaya bakar, 2, 6, 8 ve 12. burçtaki bakmaz. Orb aranmaz.
+22. **Seçim.** Yıl lordu, lagnaya bakan adayların balası en yüksek olanıdır. Bala eşitse daha çok
+    görev tutan; o da eşitse görev sırasında (20. kuraldaki sıra) önce gelen seçilir. Hiçbir aday
+    lagnaya bakmıyorsa yıl lordu muntha lordudur. Ay için özel bir kural uygulanmaz.
+23. **Sahamlar.** Her saham `eksilen − çıkan + lagna`'dır (T8). Gece yılında, tabloda gece biçimi
+    yazılı sahamlarda eksilen ile çıkan yer değiştirir. Lagna, çıkandan eksilene ileri doğru
+    giden yayın üstünde değilse (uçlar yayın üstündedir) sonuca 30° eklenir. Terimi Punya olan
+    sahamlar, 30° kuralı uygulanmış Punya'yı kullanır.
+24. **Doğum saati bilinmiyorsa** yıl lordu ve sahamlar verilmez (hepsi lagna ister).
+25. **Çerçeve.** Burçlar, dilimler ve saham boylamları rasi çerçevesindedir (tropikal-rasi
+    kipinde tropikal). Gündüz-gece okuması ve 30° kuralı çerçeveden bağımsızdır.
+
+## Tablolar (T1–T8)
+
+**T1. Bakışın türü** (bakanın burcundan sayım):
+
+| Sayım | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 |
+|---|---|---|---|---|---|---|---|---|---|---|---|---|
+| Tür | açık düşman | yok | gizli dost | gizli düşman | açık dost | yok | açık düşman | yok | açık dost | gizli düşman | gizli dost | yok |
+| Tam açı | 0° | — | 60° | 90° | 120° | — | 180° | — | 240° | 270° | 300° | — |
+| Dostluk | düşman | nötr | dost | düşman | dost | nötr | düşman | nötr | dost | düşman | dost | nötr |
+
+**T2. Deeptamsha** (derece):
+
+| Graha | Güneş | Ay | Mars | Merkür | Jüpiter | Venüs | Satürn |
+|---|---|---|---|---|---|---|---|
+| Deeptamsha | 15 | 12 | 8 | 7 | 9 | 7 | 9 |
+
+**T3. Panchavargiya kalem puanları:**
+
+| Kalem | Kendi dilimi | Dostun dilimi | Nötrün dilimi | Düşmanın dilimi |
+|---|---|---|---|---|
+| Kshetra (burç) | 30 | 22,5 | 15 | 7,5 |
+| Hadda | 15 | 11,25 | 7,5 | 3,75 |
+| Drekkana | 10 | 7,5 | 5 | 2,5 |
+| Navamsha | 5 | 3,75 | 2,5 | 1,25 |
+
+Uccha: 0–20 (düşüş noktasından uzaklık ÷ 9). Toplam en çok 80; bala = toplam ÷ 4, en çok 20.
+
+**T4. Derin yücelme ve düşüş noktaları** (uygulamanın ortak tablosu):
+
+| Graha | Güneş | Ay | Mars | Merkür | Jüpiter | Venüs | Satürn |
+|---|---|---|---|---|---|---|---|
+| Yücelme | Koç 10° | Boğa 3° | Oğlak 28° | Başak 15° | Yengeç 5° | Balık 27° | Terazi 20° |
+| Düşüş | Terazi 10° | Akrep 3° | Yengeç 28° | Balık 15° | Oğlak 5° | Başak 27° | Koç 20° |
+
+**T5. Hadda tablosu** (on iki burç × beş dilim; her hücre lord ve derece aralığı, bitiş dışarıda):
+
+| Burç | 1. dilim | 2. dilim | 3. dilim | 4. dilim | 5. dilim | Onay |
+|---|---|---|---|---|---|---|
+| Koç | Jüpiter 0°–6° | Venüs 6°–12° | Merkür 12°–20° | Mars 20°–25° | Satürn 25°–30° | Bekliyor |
+| Boğa | Venüs 0°–8° | Merkür 8°–14° | Jüpiter 14°–22° | Satürn 22°–27° | Mars 27°–30° | Bekliyor |
+| İkizler | Merkür 0°–6° | Venüs 6°–12° | Jüpiter 12°–17° | Mars 17°–24° | Satürn 24°–30° | Bekliyor |
+| Yengeç | Mars 0°–7° | Venüs 7°–13° | Merkür 13°–19° | Jüpiter 19°–26° | Satürn 26°–30° | Bekliyor |
+| Aslan | Jüpiter 0°–6° | Venüs 6°–11° | Satürn 11°–18° | Merkür 18°–24° | Mars 24°–30° | Bekliyor |
+| Başak | Merkür 0°–7° | Venüs 7°–17° | Jüpiter 17°–21° | Mars 21°–28° | Satürn 28°–30° | Bekliyor |
+| Terazi | Satürn 0°–6° | Merkür 6°–14° | Jüpiter 14°–21° | Venüs 21°–28° | Mars 28°–30° | Bekliyor |
+| Akrep | Mars 0°–7° | Venüs 7°–11° | Merkür 11°–19° | Jüpiter 19°–24° | Satürn 24°–30° | Bekliyor |
+| Yay | Jüpiter 0°–12° | Venüs 12°–17° | Merkür 17°–21° | Mars 21°–26° | Satürn 26°–30° | Bekliyor |
+| Oğlak | Merkür 0°–7° | Jüpiter 7°–14° | Venüs 14°–22° | Satürn 22°–26° | Mars 26°–30° | Bekliyor |
+| Kova | Merkür 0°–7° | Venüs 7°–13° | Jüpiter 13°–20° | Mars 20°–25° | Satürn 25°–30° | Bekliyor |
+| Balık | Venüs 0°–12° | Jüpiter 12°–16° | Merkür 16°–19° | Mars 19°–28° | Satürn 28°–30° | Bekliyor |
+
+Lord başına toplam derece: Mars 67, Merkür 76, Jüpiter 78, Venüs 83, Satürn 56 (toplam 360).
+
+**T6. Tajika drekkana lordları** (burç başına üç on derecelik dilim):
+
+| Burç | 0°–10° | 10°–20° | 20°–30° | Onay |
+|---|---|---|---|---|
+| Koç | Mars | Güneş | Venüs | Bekliyor |
+| Boğa | Merkür | Ay | Satürn | Bekliyor |
+| İkizler | Jüpiter | Mars | Güneş | Bekliyor |
+| Yengeç | Venüs | Merkür | Ay | Bekliyor |
+| Aslan | Satürn | Jüpiter | Mars | Bekliyor |
+| Başak | Güneş | Venüs | Merkür | Bekliyor |
+| Terazi | Ay | Satürn | Jüpiter | Bekliyor |
+| Akrep | Mars | Güneş | Venüs | Bekliyor |
+| Yay | Merkür | Ay | Satürn | Bekliyor |
+| Oğlak | Jüpiter | Mars | Güneş | Bekliyor |
+| Kova | Venüs | Merkür | Ay | Bekliyor |
+| Balık | Satürn | Jüpiter | Mars | Bekliyor |
+
+**T7. Üçlülük lordları** (yıl lagnasının burcundan):
+
+| Yıl lagnası | Gündüz | Gece | Onay |
+|---|---|---|---|
+| Koç | Güneş | Jüpiter | Bekliyor |
+| Boğa | Venüs | Ay | Bekliyor |
+| İkizler | Satürn | Merkür | Bekliyor |
+| Yengeç | Venüs | Mars | Bekliyor |
+| Aslan | Jüpiter | Güneş | Bekliyor |
+| Başak | Ay | Venüs | Bekliyor |
+| Terazi | Merkür | Satürn | Bekliyor |
+| Akrep | Mars | Venüs | Bekliyor |
+| Yay | Satürn | Satürn | Bekliyor |
+| Oğlak | Mars | Mars | Bekliyor |
+| Kova | Jüpiter | Jüpiter | Bekliyor |
+| Balık | Ay | Ay | Bekliyor |
+
+**T8. Saham formülleri** (ilk sürümün on iki sahamı):
+
+| Saham | Gündüz biçimi | Gece biçimi | Onay |
+|---|---|---|---|
+| Punya | Ay − Güneş + lagna | Güneş − Ay + lagna | Bekliyor |
+| Vidya | Güneş − Ay + lagna | Ay − Güneş + lagna | Bekliyor |
+| Yashas | Jüpiter − Punya + lagna | Punya − Jüpiter + lagna | Bekliyor |
+| Mahatmya | Punya − Mars + lagna | Mars − Punya + lagna | Bekliyor |
+| Bhratri | Jüpiter − Satürn + lagna | gündüz biçimiyle aynı | Bekliyor |
+| Pitri | Satürn − Güneş + lagna | Güneş − Satürn + lagna | Bekliyor |
+| Matri | Ay − Venüs + lagna | Venüs − Ay + lagna | Bekliyor |
+| Putra | Jüpiter − Ay + lagna | gündüz biçimiyle aynı | Bekliyor |
+| Vivaha | Venüs − Satürn + lagna | gündüz biçimiyle aynı | Bekliyor |
+| Karma | Mars − Merkür + lagna | Merkür − Mars + lagna | Bekliyor |
+| Roga | lagna − Ay + lagna | gündüz biçimiyle aynı | Bekliyor |
+| Shatru | Mars − Satürn + lagna | Satürn − Mars + lagna | Bekliyor |
+
+## Sahibin onayını bekleyen kurallar ve bilinen varyant noktaları (13–40)
+
+Numaralar yukarıdaki listeyi (1–12) sürdürür. Her satır ve T1–T8'in her hücresi basılı bir Tajika
+kaynağıyla karşılaştırılmayı bekler. Yürüten ajan bu noktaları başka bir yazılımla ya da çevrimiçi
+bir kaynakla karşılaştırmaz.
+
+| No | Nokta | Bu plandaki okuma | Bilinen öteki okuma | Durum |
+|---|---|---|---|---|
+| 13 | Gündüz-gece tanımı | Güneş'in merkezi geometrik ufkun üstünde (lagnadan 180°–360° ileride) | Gün doğumu ve batımı anları (kırılma ve diskin kenarı sayılır; ufka birkaç dakika uzakta ayrışır) | Bekliyor |
+| 14 | Bakış türleri (T1, on iki hücre) | 5/9 açık dost; 3/11 gizli dost; 4/10 gizli düşman; 1/7 açık düşman; 2/6/8/12 yok | Kavuşumun (1) bakış sayılmaması | Bekliyor |
+| 15 | Bakışın güç puanı | Verilmez | Her sayım için altmış üzerinden ayrı bir puan | Bekliyor |
+| 16 | Deeptamsha (T2, yedi hücre) | 15, 12, 8, 7, 9, 7, 9 | — | Bekliyor |
+| 17 | Orb | İki deeptamshanın ortalaması; sınır dahil | Her grahanın kendi deeptamshası; iki deeptamshanın toplamı | Bekliyor |
+| 18 | Kalemlerde dostluk | Tajika dostluğu: yıllık haritadaki burç sayımı (3/5/9/11 dost; 1/4/7/10 düşman; 2/6/8/12 nötr) | Doğal dostluk tablosu; doğal ve geçici dostluğun bileşimi | Bekliyor |
+| 19 | Kalem puanları (T3, on altı hücre) | 30 / 15 / 10 / 5 ve dörtte üç, yarım, çeyrek | — | Bekliyor |
+| 20 | Bölme kuralı | Toplam ÷ 4 (20 üzerinden) | Toplamın bölünmeden yazılması | Bekliyor |
+| 21 | Uccha | Düşüş noktasından uzaklık ÷ 9; derin noktalar T4 | — | Bekliyor |
+| 22 | Hadda tablosu (T5, altmış hücre) | T5 | İkizler: 2. dilim Jüpiter 6°–12°, 3. dilim Venüs 12°–17°. Yay: 4. dilim Satürn 21°–26°, 5. dilim Mars 26°–30° (bu okumada lord toplamları 66, 76, 79, 82, 57 olur) | Bekliyor |
+| 23 | Hadda sınırı | Bitiş derecesi sonraki dilime aittir | Bitiş derecesi dilimin içindedir | Bekliyor |
+| 24 | Güneş'in ve Ay'ın haddası | Yok; hadda kaleminde tam puan almazlar | — | Bekliyor |
+| 25 | Drekkana lordları (T6, otuz altı hücre) | Tajika sırası (Mars, Güneş, Venüs, Merkür, Ay, Satürn, Jüpiter) | Burcun kendisinin, 5. ve 9. burcunun lordu (uygulamanın D3 bölümü) | Bekliyor |
+| 26 | Navamsha | Uygulamanın D9 bölümü | — | Bekliyor |
+| 27 | Beş görevin tanımı | 20. kural | Gün-gece lordu yerine gün lordu (vara) ya da saat lordu | Bekliyor |
+| 28 | Üçlülük tablosu (T7, yirmi dört hücre) | T7 | Elementin üçüncü burcunda gündüz ve gece için ayrı lord | Bekliyor |
+| 29 | Lagnaya bakış | Burçtan burca; orb aranmaz | Lagnanın derecesine orb içinde bakış | Bekliyor |
+| 30 | Seçim | Lagnaya bakan adayların en güçlüsü | Bakışa bakmadan en güçlü aday | Bekliyor |
+| 31 | Eşitlik sırası | Daha çok görev; sonra görev sırası (muntha, doğum lagnası, yıl lagnası, üçlülük, gün-gece) | Eşitlikte muntha lordu; eşitlikte yıl lagnasının lordu | Bekliyor |
+| 32 | Hiçbir aday bakmıyorsa | Muntha lordu | Balası en yüksek aday; gün-gece lordu | Bekliyor |
+| 33 | Ay'ın yıl lordu olması | Özel kural yok: Ay seçilebilir | Ay yıl lordu olmaz; yerine Ay'ın burcunun lordu ya da Ay'ın bağ kurduğu graha alınır | Bekliyor |
+| 34 | Balanın alt sınırı | Aranmaz | Balası belli bir eşiğin altındaki aday seçilmez | Bekliyor |
+| 35 | Saham listesi | On iki saham (T8) | Daha geniş liste (yol haritasının önerisi on altı; klasik liste elliyi aşar) | Bekliyor |
+| 36 | Saham formülleri (T8, on iki satır) | T8, gündüz biçimi | — | Bekliyor |
+| 37 | Gece değişimi (T8, on iki satır) | Bhratri, Putra, Vivaha ve Roga değişmez; ötekilerde eksilen ile çıkan yer değiştirir | Hiçbir sahamda değişim yapılmaması; yalnızca Punya ve Vidya'da değişim | Bekliyor |
+| 38 | 30° kuralı | Lagna, çıkandan eksilene ileri giden yayın üstünde değilse 30° eklenir; uçlar yayın üstündedir | Kuralın hiç uygulanmaması; yayın ters yönde okunması | Bekliyor |
+| 39 | Punya'yı kullanan sahamlar | 30° kuralı uygulanmış Punya ile | 30° eklenmemiş Punya ile | Bekliyor |
+| 40 | Sahamın çerçevesi ve evi | Rasi çerçevesi; ev yıl lagnasından sayılan burç evi | Her kipte sidereal; ev başlangıçlarına göre ev | Bekliyor |
+
+Denetleyen (sahibi), tarih ve kullanılan basılı kaynak (Plan 28 bölümü):
+
+| Denetleyen | Tarih | Kaynak | Sonuç |
+|---|---|---|---|
+| — | — | — | Bekliyor |
````

````diff
diff --git a/tests/golden/modules/README.md b/tests/golden/modules/README.md
index c692c2d..07fd4d0 100644
--- a/tests/golden/modules/README.md
+++ b/tests/golden/modules/README.md
@@ -58,6 +58,7 @@ doğum anı ve 365,25 günlük yıl kullanır, tarihleri el yıllarının biriki
 | `prashna` | `lagna` (`sign`, `deg_in_sign`, `kind`, `rising`, `lord`, dört `kendras`; lagna yoksa `null`), `focus` (`house`, `sign`, `lord`, `same_graha`, `links`, iki ev sayısı, `occupants`; odak evi ya da lagna yoksa `null`), `moon` (`sign`, `house`, `nakshatra`, `pada`, `tithi`, `paksha`, `aspected_by`) | 14 |
 | `avastha` (alt klasörler: `lajjitadi`, `shayanadi`) | `lajjitadi/`: `baladi`, `jagradadi`, `lajjitadi` (yedi graha; durum ve kuralı sağlayan grahalar), `absent`; `shayanadi/`: `basis` (`birth_nakshatra`, `ghatis`, `lagna_sign_number`), `grahas` (yedi graha: `state`, `nakshatra`, `navamsa`, `total`); Shayanadi hesaplanmıyorsa `expected` `null` | 7 + 6 |
 | `varsha` (alt klasörler: `muntha`, `mudda`) | `muntha/`: `sign`, `lord`, `natal_house`, `annual_house`, `lagna_sign`, `lagna_lord`, `natal_lagna_sign`, `natal_lagna_lord`; `mudda/`: `birth_nakshatra`, `remainder`, `first_lord`, `periods` (dokuz dönem: lord ve bitiş günü), `first_sub_periods` (ilk dönemin dokuz alt dönemi ya da `null`) | 5 + 9 |
+| `varsha` (Plan 28 alt klasörleri: `panchavargiya`, `year_lord`, `saham`) | `panchavargiya/`: `kshetra`, `hadda`, `drekkana`, `navamsha` (her biri `lord`, `standing`, `points`), `uccha`, `total`, `bala`; `year_lord/`: `day`, `holders` (beş görevin grahası), `candidates` (`graha`, `offices`, `bala`, `lagna_house`, `lagna_aspect`), `lord`, `rule`; `saham/`: `day`, `sahams` (on iki satır: `id`, `swapped`, `shifted`, `lon`, `sign`, `lord`, `house`) | 8 + 5 + 4 |
 
 Shadbala örnekleri çalışma kâğıdıdır (tasarım belgesi §7 "Test"): `shadbala/WORKSHEET.md` her
 kalemin aritmetiğini adım adım yazar, JSON dosyaları aynı girdiyi ve sonuçları taşır. Tolerans
@@ -125,6 +126,18 @@ dönüşe yılın, alt dönemlerin, doğum yılının, tam on iki yılın ve Bal
 `app/src-tauri/tests/varsha.rs`'te denetlenir. Okuma kuralları, tablolar, sahibin onayını bekleyen
 varyant noktaları ve gözden geçirme kaydı `varsha/REVIEW.md`'dedir.
 
+Varshaphala II örnekleri (yol haritası §4.14, Plan 28) de ayrı bir test dosyasıyla yüklenir
+(`crates/jyotish-core/tests/tajika_golden.rs`) ve `varsha/` altında üç alt klasörde durur.
+Girdiler sidereal sayılan boylamlardır: `panchavargiya/` yedi grahayı ve puanı sorulan grahayı
+(`lons`, `graha`), `year_lord/` iki lagnayı, tamamlanan yılı ve yedi grahayı (`natal_lagna_lon`,
+`annual_lagna_lon`, `age`, `lons`), `saham/` yıl lagnasını ve yedi grahayı (`lagna_lon`, `lons`)
+alır. İki ayrı test dört durumun (kendi dilimi, dost, nötr, düşman), derin yücelmenin ve derin
+düşüşün, gündüz ve gece yılının, lagnaya bakmayan güçlü adayın, muntha lorduna düşen seçimin, gece
+biçiminin ve 30° kuralının iki yönünün örneklerde bulunduğunu sabitler. Eşitlik kuralları gerçek
+konumlarla kurulamaz ve `year_lord.rs`'in birim testlerindedir. Gerçek motorla çapraz denetim
+`app/src-tauri/tests/tajika.rs`'tedir. Tabloların her hücresi ve sahibin onayını bekleyen noktalar
+`varsha/REVIEW.md`'nin Plan 28 bölümündedir.
+
 Doğum anı ekleri (yol haritası §4.1–§4.3, Plan 23) ile bhava tablosu ve Sudarshana chakra
 (§4.5–§4.6, Plan 25) bu dizinde JSON örneği taşımaz: `natal_extras/` ve `bhava/` klasörlerinde
 yalnızca `REVIEW.md` vardır ve hiçbir test bu iki klasörü yüklemez. El örnekleri modüllerin birim
````

- [ ] **Step 5: Testler ve kapılar**

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings 2>&1 | tail -1
cargo test -p jyotish-core --test tajika_golden 2>&1 | grep -E "^test result"
cargo test -p jyotish-desk --test tajika -- --nocapture 2>&1 | grep -E "^tajika:|^test result"
cargo test --workspace 2>&1 | grep -E "^test result" | grep -vc "ok\."
pnpm --dir app test 2>&1 | grep -E "Test Files|Tests "
pnpm --dir app build 2>&1 | grep "✓ built"
grep -c 'Bekliyor |$' tests/golden/modules/varsha/REVIEW.md
grep -inE 'k(a|ā|aa)la|\bcala\b' tests/golden/modules/varsha/REVIEW.md tests/golden/modules/README.md
grep -rinE 'k(a|ā|aa)la|\bcala\b' tests/golden/modules/varsha/saham
```
Expected: fmt çıktısız; clippy `Finished`; `5 passed`; `tajika: 205 reports, 73 day, 132 night, 9 near the horizon, 7 muntha-lord fallbacks` ve `1 passed`; sayaç `0`; Vitest `110 passed (110)`, `1092 passed (1092)`; `✓ built`; `89` (Plan 27'nin on iki noktası; T5–T8'in kırk sekiz satırı, yirmi sekiz nokta ve denetleyen satırı); son iki komut çıktısız. Dört saham dosyası (48 saham) motorla ilk koşuda uyuşmalıdır.

- [ ] **Step 6: Commit**

```bash
git add app/src-tauri/tests/tajika.rs crates/jyotish-core/tests/tajika_golden.rs tests/golden/modules
git diff --cached --stat
git diff --cached -U0 -- . ':!app/ui/test/fixtures/delhi.json' | grep '^+' | grep -v '^+++' | grep -inE 'k(a|ā|aa)la|\bcala\b'
git commit -m "test(varsha): saham hand examples, real-engine cross-checks and the review tables for the Tajika section" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
git status --short
```
Expected: sekiz dosya; yasaklı ad taraması çıktısız; `git status --short` boş.

---

### Task 7: Arayüz: yıl lordu dökümü, saham tablosu, "doğrulanmamış tablo" notu ve üç dilde metinler; uçtan uca akış

Yol haritası §5 görev (7); D22–D26. Bölüm aynı raporun alanını çizer: yeni istek, yeni kanca ve yeni panel türü yoktur.

**Files:**
- Create: `app/ui/varsha/TajikaSections.tsx`, `app/ui/varsha/TajikaSections.test.tsx`, `app/e2e/tajika.desk.spec.ts`
- Modify: `app/ui/panels/VarshaPanel.tsx`, `app/ui/panels/VarshaPanel.test.tsx` (tek satır), `app/ui/i18n/tr.ts`, `en.ts`, `fr.ts`
- Test: `TajikaSections.test.tsx` (7); e2e bir akış

**Interfaces:**
- Consumes: bağlamalardan `TajikaReport`, `YearLord`, `PanchaPart`, `Saham`, `SahamPoint`; `panels/bala` (`BalaScroll`, `formatFixed`); `panels/format` (`formatDegree`); `chart/adapter` (`signIndex`); fikstürde `varsha.current.report.tajika`, `varsha.next.report.tajika`; var olan i18n anahtarları `grahaName.*`, `sign.*`, `varsha.method`.
- Produces: `TajikaSections({ tajika })`, `PANCHA_PARTS`; i18n `tajika.*`; satır öznitelikleri `data-candidate`, `data-chosen`, `data-saham`, `data-year-lord` (e2e ve testler bunlarla seçer).

- [ ] **Step 1: Testler: not ve yıl lordu satırı, aday tablosu, çok görevli aday, saham tablosu, gece yılı, panelde bölüm ve "saat bilinmiyor" notu, üç dil**

Beklenen satırlar fikstürün süren yılından (Task 5 Step 5'te yazdırılan değerler) elle biçimlenmiştir: puan iki ondalıkla, derece yay dakikasına aşağı yuvarlanarak (ör. 20,5411° → `20°32′`).

**Yeni dosya: `app/ui/varsha/TajikaSections.test.tsx`**

````tsx
import { screen, within } from "@testing-library/react";
import { beforeEach, expect, test, vi } from "vitest";

vi.mock("../api", () => ({ api: { computeVarsha: vi.fn(), saveVarshaChart: vi.fn(), setAppPrefs: vi.fn(), searchPlaces: vi.fn() } }));

import { api } from "../api";
import type { TajikaReport } from "../bindings";
import { en } from "../i18n/en";
import { fr } from "../i18n/fr";
import { tr } from "../i18n/tr";
import type { Panel } from "../layout/model";
import { VarshaPanel } from "../panels/VarshaPanel";
import { fixture, unknownTimeOpened } from "../test/fixture";
import { renderWithStores } from "../test/render";
import { PANCHA_PARTS, TajikaSections } from "./TajikaSections";
import { resetVarshaAge } from "./yearStore";

/** Delhi fikstürünün süren yılı (27. yıl): gündüz; beş ayrı aday; yıl lordu Satürn. */
const current = (): TajikaReport => {
  const tajika = fixture().varsha.current.report.tajika;
  if (tajika === null) throw new Error("the fixture carries the tajika section");
  return tajika;
};
const cells = (row: HTMLElement) => [...row.querySelectorAll("th, td")].map((c) => c.textContent);
const rows = (table: HTMLElement) => within(table).getAllByRole("row").slice(1).map(cells);
const candidates = () => screen.getByRole("table", { name: "Yıl lordu adayları: panchavargiya bala" });
const sahams = () => screen.getByRole("table", { name: "Sahamlar" });
const PANEL: Panel = { id: "vp", kind: "varsha", x: 0, y: 0, w: 7, h: 24, settings: {} };

beforeEach(() => {
  resetVarshaAge();
  for (const f of Object.values(api)) vi.mocked(f).mockReset();
});

test("names day or night, the year lord and the rule that chose it, under the unverified note", () => {
  renderWithStores(<TajikaSections tajika={current()} />);
  expect(screen.getByRole("note")).toHaveTextContent(/^Doğrulanmamış tablo: hadda tablosu, panchavargiya puanları/);
  expect(screen.getByText("Gündüz yılı: dönüş anında Güneş ufkun üstünde.")).toBeInTheDocument();
  const lord = screen.getByText("Yıl lordu: Satürn. Yıl lagnasına bakan adayların balası en yüksek olanı.");
  expect(lord).toHaveAttribute("data-year-lord", "Saturn");
  expect(screen.getByText("Yöntem: varsha.tajika_v1")).toBeInTheDocument();
  expect(screen.getByText(/^Bala yirmi üzerindendir/)).toBeInTheDocument();
});

test("lists every candidate with its offices, the five parts, the bala and the aspect on the lagna", () => {
  renderWithStores(<TajikaSections tajika={current()} />);
  const table = candidates();
  expect(within(table).getAllByRole("columnheader").map((h) => h.textContent)).toEqual(["Aday", "Görevler", "Kshetra", "Uccha", "Hadda", "Drekkana", "Navamsha", "Toplam", "Bala", "Yıl lagnasına bakış"]);
  const body = rows(table);
  expect(body.map((r) => r[0])).toEqual(["Güneş", "Merkür", "Satürn (yıl lordu)", "Mars", "Jüpiter"]);
  // Güneş Yay'da (lordu Jüpiter, Güneş'ten 7. burçta: düşman → 7,5); yıl lagnası Oğlak'tan
  // 12. burç: bakış yok. Kalemler: 7,5 + 7,39 + 3,75 + 5 + 5 = 28,64; bala 7,16.
  expect(body[0]).toEqual(["Güneş", "muntha lordu", "7.50 · Jüpiter, düşman", "7.39", "3.75 · Venüs, düşman", "5.00 · Ay, nötr", "5.00 · Güneş, kendi dilimi", "28.64", "7.16", "12. burç · bakış yok"]);
  // Satürn Balık'ta, Oğlak'tan 3. burç: gizli dost bakış; lagnaya bakan tek adaydır.
  expect(body[2]).toEqual([
    "Satürn (yıl lordu)",
    "yıl lagnasının lordu",
    "7.50 · Jüpiter, düşman",
    "5.34",
    "3.75 · Venüs, düşman",
    "10.00 · Satürn, kendi dilimi",
    "3.75 · Ay, dost",
    "30.34",
    "7.58",
    "3. burç · gizli dost bakış",
  ]);
  expect(body.map((r) => r[1])).toEqual(["muntha lordu", "doğum lagnasının lordu", "yıl lagnasının lordu", "üçlülük lordu", "gün-gece lordu"]);
  // Seçilen aday sözcükle ve satır özniteliğiyle işaretlidir; renk anlam taşımaz (C9).
  expect(table.querySelectorAll("tr[data-chosen]")).toHaveLength(1);
  expect(table.querySelector('tr[data-candidate="Saturn"]')).toHaveAttribute("data-chosen", "true");
  expect(screen.getByRole("group", { name: "Yıl lordu adayları: panchavargiya bala" })).toHaveAttribute("tabindex", "0");
});

test("a candidate with several offices lists them in the office order", () => {
  // 28. yıl (fikstürün `next` raporu): Merkür iki, Venüs iki görev tutar; yıl lordu Jüpiter.
  const next = fixture().varsha.next.report.tajika!;
  renderWithStores(<TajikaSections tajika={next} />);
  const body = rows(candidates());
  expect(body.map((r) => [r[0], r[1]])).toEqual([
    ["Merkür", "muntha lordu, doğum lagnasının lordu"],
    ["Venüs", "yıl lagnasının lordu, üçlülük lordu"],
    ["Jüpiter (yıl lordu)", "gün-gece lordu"],
  ]);
  expect(body[2][9]).toBe("4. burç · gizli düşman bakış");
});

test("lists the twelve sahams with sign, degree, lord, house, the formula used and the 30° rule", () => {
  renderWithStores(<TajikaSections tajika={current()} />);
  const table = sahams();
  expect(within(table).getAllByRole("columnheader").map((h) => h.textContent)).toEqual(["Saham", "Burç", "Derece", "Lord", "Ev", "Formül", "30° kuralı"]);
  const body = rows(table);
  // Saham adları transliterasyondur ve çevrilmez (K11).
  expect(body.map((r) => r[0])).toEqual(["Punya", "Vidya", "Yashas", "Mahatmya", "Bhratri", "Pitri", "Matri", "Putra", "Vivaha", "Karma", "Roga", "Shatru"]);
  // Punya 80,54° → İkizler 20°32′; Oğlak lagnasından 6. ev.
  expect(body[0]).toEqual(["Punya", "İki", "20°32′", "Merkür", "6", "Ay − Güneş + lagna", "eklenmedi"]);
  // Yashas, Punya'yı terim olarak kullanır; 328,65° → Kova 28°38′; 30° eklenmiş.
  expect(body[2]).toEqual(["Yashas", "Kov", "28°38′", "Satürn", "2", "Jüpiter − Punya + lagna", "30° eklendi"]);
  // Roga'nın eksileni lagnadır.
  expect(body[10]).toEqual(["Roga", "Baş", "29°10′", "Merkür", "9", "lagna − Ay + lagna", "eklenmedi"]);
  expect(screen.getByRole("group", { name: "Sahamlar" })).toHaveAttribute("tabindex", "0");
});

test("a night year says so and marks the sahams that use the night form", () => {
  const base = current();
  const night: TajikaReport = {
    ...base,
    day: false,
    year_lord: { ...base.year_lord, lord: "Sun", rule: "MunthaLord" },
    sahams: base.sahams.map((s) => (s.id === "Punya" ? { ...s, swapped: true, minuend: s.subtrahend, subtrahend: s.minuend } : s)),
  };
  renderWithStores(<TajikaSections tajika={night} />);
  expect(screen.getByText("Gece yılı: dönüş anında Güneş ufkun altında.")).toBeInTheDocument();
  expect(screen.getByText("Yıl lordu: Güneş. Hiçbir aday yıl lagnasına bakmıyor: muntha lordu.")).toBeInTheDocument();
  expect(rows(sahams())[0][5]).toBe("Güneş − Ay + lagna (gece biçimi)");
  expect(rows(sahams())[1][5]).toBe("Güneş − Ay + lagna");
  expect(rows(candidates())[0][0]).toBe("Güneş (yıl lordu)");
});

test("the Varshaphala panel shows the section under the annual chart, and a note when the birth time is unknown", async () => {
  vi.mocked(api.computeVarsha).mockResolvedValue({ status: "ok", data: fixture().varsha.current });
  const known = renderWithStores(<VarshaPanel panel={PANEL} />);
  await screen.findByRole("table", { name: "Varshaphala: yılın olguları" });
  expect(screen.getAllByRole("table").map((t) => t.querySelector("caption")?.textContent)).toEqual(["Varshaphala: yılın olguları", "Yıllık harita konumları", "Yıl lordu adayları: panchavargiya bala", "Sahamlar"]);
  expect(screen.queryByText("Yıl lordu ve sahamlar da lagna ister: hesaplanmadı.")).toBeNull();
  // Bölüm yeni bir istek yapmaz: aynı raporun alanıdır.
  expect(api.computeVarsha).toHaveBeenCalledTimes(1);
  known.unmount();

  vi.mocked(api.computeVarsha).mockResolvedValue({ status: "ok", data: fixture().varsha.time_unknown });
  renderWithStores(<VarshaPanel panel={PANEL} />, { opened: unknownTimeOpened() });
  await screen.findByRole("table", { name: "Varshaphala: yılın olguları" });
  expect(screen.getByText("Yıl lordu ve sahamlar da lagna ister: hesaplanmadı.")).toBeInTheDocument();
  expect(screen.queryByRole("table", { name: "Sahamlar" })).toBeNull();
  expect(screen.queryByText(/^Doğrulanmamış tablo: hadda/)).toBeNull();
});

test("the texts exist in three languages; classical names are not translated", () => {
  expect(PANCHA_PARTS).toEqual(["Kshetra", "Uccha", "Hadda", "Drekkana", "Navamsha"]);
  for (const lang of [tr, en, fr]) {
    expect(Object.keys(lang.tajika.rule)).toEqual(["Strongest", "MoreOffices", "OfficeOrder", "MunthaLord"]);
    expect(Object.keys(lang.tajika.office)).toEqual(["MunthaLord", "NatalLagnaLord", "AnnualLagnaLord", "TrirashiLord", "DayNightLord"]);
    expect(Object.keys(lang.tajika.standing)).toEqual(["Own", "Friend", "Neutral", "Enemy"]);
    expect(Object.keys(lang.tajika.aspect)).toEqual(["OpenFriend", "SecretFriend", "SecretEnemy", "OpenEnemy", "none"]);
    expect(lang.tajika.sahamCol.saham).toBe("Saham");
    expect(lang.tajika.col.bala).toBe("Bala");
    expect(lang.tajika.lagna).toBe("lagna");
  }
  expect([tr.tajika.unverified, en.tajika.unverified, fr.tajika.unverified].map((s) => s.split(":")[0].trim())).toEqual(["Doğrulanmamış tablo", "Unverified table", "Table non vérifiée"]);
  // Fransızca metinler tipografik kesme işareti kullanır (C12).
  expect(JSON.stringify(fr.tajika)).not.toContain("'");
});
````

````diff
diff --git a/app/ui/panels/VarshaPanel.test.tsx b/app/ui/panels/VarshaPanel.test.tsx
index 8b356cd..4d44708 100644
--- a/app/ui/panels/VarshaPanel.test.tsx
+++ b/app/ui/panels/VarshaPanel.test.tsx
@@ -314,7 +314,8 @@ test("loading: nothing under a second, then a skeleton, then the tables", async
     expect(container.querySelector(".panel-skeleton")).toHaveAttribute("aria-busy", "true");
     await act(async () => resolve(ok()));
     expect(container.querySelector(".panel-skeleton")).toBeNull();
-    expect(screen.getAllByRole("table")).toHaveLength(2);
+    // Yılın olguları, konumlar, yıl lordu adayları ve sahamlar.
+    expect(screen.getAllByRole("table")).toHaveLength(4);
   } finally {
     vi.useRealTimers();
   }
````

- [ ] **Step 2: Testlerin düştüğünü gör**

```bash
pnpm --dir app exec vitest run ui/varsha/TajikaSections.test.tsx 2>&1 | grep -E "Error|FAIL" | head -3
```
Expected: `FAIL` ve çözülemeyen içe aktarım hatası (`./TajikaSections` yok).

- [ ] **Step 3: Bileşen, panele bağlama ve üç dilde metinler**

**Yeni dosya: `app/ui/varsha/TajikaSections.tsx`**

````tsx
// Varshaphala panelinin Tajika bölümü (yol haritası §4.14, Plan 28): gündüz-gece okuması, yıl
// lordu adaylarının panchavargiya dökümü ve saham tablosu. Bütün değerler `compute_varsha`
// raporunun `tajika` alanından gelir; burada hesap yoktur (C4): sayı biçimlenir, kimlik adına
// çevrilir. Tablolar bellekten aktarılmıştır: bölüm "doğrulanmamış tablo" notunu taşır (Y4).
// Puan bir hüküm değildir; renk anlam taşımaz (C9): seçilen aday sözcükle işaretlenir.
import { useId } from "react";
import { useTranslation } from "react-i18next";
import type { PanchaPart, Saham, SahamPoint, TajikaReport, YearLord } from "../bindings";
import { signIndex } from "../chart/adapter";
import { BalaScroll, formatFixed } from "../panels/bala";
import { formatDegree } from "../panels/format";

/** Panchavargiya kalemleri: transliterasyon, üç dilde aynı (K11). */
export const PANCHA_PARTS = ["Kshetra", "Uccha", "Hadda", "Drekkana", "Navamsha"] as const;

export function TajikaSections({ tajika }: { tajika: TajikaReport }) {
  const { t } = useTranslation();
  return (
    <>
      <p className="panel-notice" role="note">
        {t("tajika.unverified")}
      </p>
      <p className="panel-message">{t(tajika.day ? "tajika.day" : "tajika.night")}</p>
      <YearLordTable yearLord={tajika.year_lord} />
      <SahamTable sahams={tajika.sahams} />
      <p className="panel-message">{t("tajika.reading")}</p>
      <p className="panel-message">{t("varsha.method", { method: tajika.method })}</p>
    </>
  );
}

function YearLordTable({ yearLord }: { yearLord: YearLord }) {
  const { t } = useTranslation();
  const captionId = useId();
  const part = (p: PanchaPart) => t("tajika.part", { points: formatFixed(p.points, 2), lord: t(`grahaName.${p.lord}`), standing: t(`tajika.standing.${p.standing}`) });
  return (
    <>
      <p className="panel-message" data-year-lord={yearLord.lord}>
        {t("tajika.lord", { graha: t(`grahaName.${yearLord.lord}`), rule: t(`tajika.rule.${yearLord.rule}`) })}
      </p>
      <BalaScroll labelledBy={captionId}>
        <table className="module-table">
          <caption id={captionId} className="visually-hidden">
            {t("tajika.candidates")}
          </caption>
          <thead>
            <tr>
              <th scope="col">{t("tajika.col.candidate")}</th>
              <th scope="col">{t("tajika.col.offices")}</th>
              {PANCHA_PARTS.map((name) => (
                <th key={name} scope="col">
                  {name}
                </th>
              ))}
              <th scope="col" className="num">
                {t("tajika.col.total")}
              </th>
              <th scope="col" className="num">
                {t("tajika.col.bala")}
              </th>
              <th scope="col">{t("tajika.col.aspect")}</th>
            </tr>
          </thead>
          <tbody>
            {yearLord.candidates.map((c) => (
              <tr key={c.graha} data-candidate={c.graha} data-chosen={c.graha === yearLord.lord || undefined}>
                <th scope="row">
                  {t(`grahaName.${c.graha}`)}
                  {c.graha === yearLord.lord && ` (${t("tajika.chosen")})`}
                </th>
                <td>{c.offices.map((o) => t(`tajika.office.${o}`)).join(", ")}</td>
                <td>{part(c.bala.kshetra)}</td>
                <td>{formatFixed(c.bala.uccha, 2)}</td>
                <td>{part(c.bala.hadda)}</td>
                <td>{part(c.bala.drekkana)}</td>
                <td>{part(c.bala.navamsha)}</td>
                <td className="num">{formatFixed(c.bala.total, 2)}</td>
                <td className="num">{formatFixed(c.bala.bala, 2)}</td>
                <td>{t("tajika.aspectValue", { house: c.lagna_house, kind: t(`tajika.aspect.${c.lagna_aspect ?? "none"}`) })}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </BalaScroll>
    </>
  );
}

function SahamTable({ sahams }: { sahams: Saham[] }) {
  const { t } = useTranslation();
  const captionId = useId();
  // Terimin adı: graha dilin adıyla, lagna sözcükle, saham transliterasyonla (K11).
  const term = (p: SahamPoint) => (p === "Lagna" ? t("tajika.lagna") : "Graha" in p && p.Graha !== undefined ? t(`grahaName.${p.Graha}`) : (p.Saham ?? ""));
  return (
    <BalaScroll labelledBy={captionId}>
      <table className="module-table">
        <caption id={captionId} className="visually-hidden">
          {t("tajika.sahams")}
        </caption>
        <thead>
          <tr>
            <th scope="col">{t("tajika.sahamCol.saham")}</th>
            <th scope="col">{t("tajika.sahamCol.sign")}</th>
            <th scope="col" className="num">
              {t("tajika.sahamCol.degree")}
            </th>
            <th scope="col">{t("tajika.sahamCol.lord")}</th>
            <th scope="col" className="num">
              {t("tajika.sahamCol.house")}
            </th>
            <th scope="col">{t("tajika.sahamCol.formula")}</th>
            <th scope="col">{t("tajika.sahamCol.shift")}</th>
          </tr>
        </thead>
        <tbody>
          {sahams.map((s) => (
            <tr key={s.id} data-saham={s.id}>
              <th scope="row">{s.id}</th>
              <td>{t(`sign.${signIndex(s.sign)}`)}</td>
              <td className="num">{s.deg_in_sign === null ? "—" : formatDegree(s.deg_in_sign)}</td>
              <td>{t(`grahaName.${s.lord}`)}</td>
              <td className="num">{s.house}</td>
              <td>{t(s.swapped ? "tajika.formulaNight" : "tajika.formula", { minuend: term(s.minuend), subtrahend: term(s.subtrahend) })}</td>
              <td>{t(s.shifted ? "tajika.shifted" : "tajika.notShifted")}</td>
            </tr>
          ))}
        </tbody>
      </table>
    </BalaScroll>
  );
}
````

````diff
diff --git a/app/ui/panels/VarshaPanel.tsx b/app/ui/panels/VarshaPanel.tsx
index 677821d..31e3fff 100644
--- a/app/ui/panels/VarshaPanel.tsx
+++ b/app/ui/panels/VarshaPanel.tsx
@@ -20,6 +20,7 @@ import { useLastData } from "../modules/useModule";
 import { useVarsha, VARSHA_PLACES, varshaPlace, varshaPlaceChoice, type VarshaPlaceChoice } from "../modules/useVarsha";
 import { useSession } from "../session/store";
 import { usePrefs } from "../settings/prefs";
+import { TajikaSections } from "../varsha/TajikaSections";
 import { VarshaYearControls } from "../varsha/YearControls";
 import { useVarshaAge } from "../varsha/yearStore";
 import { zoneLabel } from "../varsha/zone";
@@ -160,6 +161,12 @@ function Report({ panel, opened, view, choice, placeName }: { panel: Panel; open
           <SaveAsEvent opened={opened} age={report.age} home={choice === "home"} />
         </>
       )}
+      {report.tajika !== null && <TajikaSections tajika={report.tajika} />}
+      {!report.time_known && (
+        <p className="panel-notice" role="note">
+          {t("tajika.timeUnknown")}
+        </p>
+      )}
       <p className="panel-message">{t("varsha.reading")}</p>
       <p className="panel-message">{t("varsha.method", { method: report.method })}</p>
     </>
````

````diff
diff --git a/app/ui/i18n/tr.ts b/app/ui/i18n/tr.ts
index 8d9df14..17960cd 100644
--- a/app/ui/i18n/tr.ts
+++ b/app/ui/i18n/tr.ts
@@ -1213,6 +1213,35 @@ export const tr = {
       approx: "Doğum saati bilinmiyor: dönüş anı, dönem tarihleri ve ilk lord yaklaşıktır (≈).",
     },
   },
+  tajika: {
+    unverified: "Doğrulanmamış tablo: hadda tablosu, panchavargiya puanları, Tajika bakışları, üçlülük lordları, yıl lordu seçimi ve saham formülleri basılı kaynakla karşılaştırılmayı bekliyor.",
+    timeUnknown: "Yıl lordu ve sahamlar da lagna ister: hesaplanmadı.",
+    day: "Gündüz yılı: dönüş anında Güneş ufkun üstünde.",
+    night: "Gece yılı: dönüş anında Güneş ufkun altında.",
+    lord: "Yıl lordu: {{graha}}. {{rule}}",
+    rule: {
+      Strongest: "Yıl lagnasına bakan adayların balası en yüksek olanı.",
+      MoreOffices: "Bala eşit: daha çok görev tutan aday.",
+      OfficeOrder: "Bala ve görev sayısı eşit: görev sırasında önce gelen aday.",
+      MunthaLord: "Hiçbir aday yıl lagnasına bakmıyor: muntha lordu.",
+    },
+    candidates: "Yıl lordu adayları: panchavargiya bala",
+    col: { candidate: "Aday", offices: "Görevler", total: "Toplam", bala: "Bala", aspect: "Yıl lagnasına bakış" },
+    chosen: "yıl lordu",
+    office: { MunthaLord: "muntha lordu", NatalLagnaLord: "doğum lagnasının lordu", AnnualLagnaLord: "yıl lagnasının lordu", TrirashiLord: "üçlülük lordu", DayNightLord: "gün-gece lordu" },
+    part: "{{points}} · {{lord}}, {{standing}}",
+    standing: { Own: "kendi dilimi", Friend: "dost", Neutral: "nötr", Enemy: "düşman" },
+    aspectValue: "{{house}}. burç · {{kind}}",
+    aspect: { OpenFriend: "açık dost bakış", SecretFriend: "gizli dost bakış", SecretEnemy: "gizli düşman bakış", OpenEnemy: "açık düşman bakış", none: "bakış yok" },
+    sahams: "Sahamlar",
+    sahamCol: { saham: "Saham", sign: "Burç", degree: "Derece", lord: "Lord", house: "Ev", formula: "Formül", shift: "30° kuralı" },
+    formula: "{{minuend}} − {{subtrahend}} + lagna",
+    formulaNight: "{{minuend}} − {{subtrahend}} + lagna (gece biçimi)",
+    lagna: "lagna",
+    shifted: "30° eklendi",
+    notShifted: "eklenmedi",
+    reading: "Bala yirmi üzerindendir (beş kalemin toplamı ÷ 4). Dostluk ve yıl lagnasına bakış yıllık haritada burçtan burca sayılır; burçlar rasi çerçevesindedir. Sahamın evi yıl lagnasından sayılan burç evidir.",
+  },
   shortcuts: {
     title: "Klavye kısayolları",
     open: "Kısayollar",
````

````diff
diff --git a/app/ui/i18n/en.ts b/app/ui/i18n/en.ts
index c6bee4a..774504b 100644
--- a/app/ui/i18n/en.ts
+++ b/app/ui/i18n/en.ts
@@ -1214,6 +1214,35 @@ export const en: Messages = {
       approx: "Birth time unknown: the return moment, the period dates and the first lord are approximate (≈).",
     },
   },
+  tajika: {
+    unverified: "Unverified table: the hadda table, the panchavargiya points, the Tajika aspects, the trirashi lords, the choice of the year lord and the saham formulas await comparison with a printed source.",
+    timeUnknown: "The year lord and the sahams need the lagna too: not computed.",
+    day: "Day year: the Sun is above the horizon at the return.",
+    night: "Night year: the Sun is below the horizon at the return.",
+    lord: "Year lord: {{graha}}. {{rule}}",
+    rule: {
+      Strongest: "The highest bala among the candidates that aspect the lagna of the year.",
+      MoreOffices: "Equal bala: the candidate holding more offices.",
+      OfficeOrder: "Equal bala and equal offices: the candidate that comes first in the order of offices.",
+      MunthaLord: "No candidate aspects the lagna of the year: the muntha lord.",
+    },
+    candidates: "Year lord candidates: panchavargiya bala",
+    col: { candidate: "Candidate", offices: "Offices", total: "Total", bala: "Bala", aspect: "Aspect on the lagna of the year" },
+    chosen: "year lord",
+    office: { MunthaLord: "muntha lord", NatalLagnaLord: "lord of the birth lagna", AnnualLagnaLord: "lord of the lagna of the year", TrirashiLord: "trirashi lord", DayNightLord: "day-night lord" },
+    part: "{{points}} · {{lord}}, {{standing}}",
+    standing: { Own: "own division", Friend: "friend", Neutral: "neutral", Enemy: "enemy" },
+    aspectValue: "sign {{house}} · {{kind}}",
+    aspect: { OpenFriend: "open friendly aspect", SecretFriend: "secret friendly aspect", SecretEnemy: "secret inimical aspect", OpenEnemy: "open inimical aspect", none: "no aspect" },
+    sahams: "Sahams",
+    sahamCol: { saham: "Saham", sign: "Sign", degree: "Degree", lord: "Lord", house: "House", formula: "Formula", shift: "30° rule" },
+    formula: "{{minuend}} − {{subtrahend}} + lagna",
+    formulaNight: "{{minuend}} − {{subtrahend}} + lagna (night form)",
+    lagna: "lagna",
+    shifted: "30° added",
+    notShifted: "not added",
+    reading: "The bala is out of twenty (the sum of five parts ÷ 4). Friendship and the aspect on the lagna of the year are counted sign to sign in the annual chart; signs are in the rasi frame. The house of a saham is the sign house counted from the lagna of the year.",
+  },
   shortcuts: {
     title: "Keyboard shortcuts",
     open: "Shortcuts",
````

````diff
diff --git a/app/ui/i18n/fr.ts b/app/ui/i18n/fr.ts
index 8abbf1c..9e3da02 100644
--- a/app/ui/i18n/fr.ts
+++ b/app/ui/i18n/fr.ts
@@ -1214,6 +1214,35 @@ export const fr: Messages = {
       approx: "Heure de naissance inconnue : le moment du retour, les dates des périodes et le premier maître sont approximatifs (≈).",
     },
   },
+  tajika: {
+    unverified: "Table non vérifiée : la table des hadda, les points du panchavargiya, les aspects Tajika, les maîtres trirashi, le choix du maître de l’année et les formules des sahams attendent la comparaison avec une source imprimée.",
+    timeUnknown: "Le maître de l’année et les sahams demandent aussi le lagna : non déterminés.",
+    day: "Année de jour : le Soleil est au-dessus de l’horizon au moment du retour.",
+    night: "Année de nuit : le Soleil est sous l’horizon au moment du retour.",
+    lord: "Maître de l’année : {{graha}}. {{rule}}",
+    rule: {
+      Strongest: "Le bala le plus élevé parmi les candidats qui aspectent le lagna de l’année.",
+      MoreOffices: "Bala égal : le candidat qui tient le plus de charges.",
+      OfficeOrder: "Bala et nombre de charges égaux : le candidat qui vient en premier dans l’ordre des charges.",
+      MunthaLord: "Aucun candidat n’aspecte le lagna de l’année : le maître du muntha.",
+    },
+    candidates: "Candidats au maître de l’année : panchavargiya bala",
+    col: { candidate: "Candidat", offices: "Charges", total: "Total", bala: "Bala", aspect: "Aspect sur le lagna de l’année" },
+    chosen: "maître de l’année",
+    office: { MunthaLord: "maître du muntha", NatalLagnaLord: "maître du lagna natal", AnnualLagnaLord: "maître du lagna de l’année", TrirashiLord: "maître trirashi", DayNightLord: "maître du jour ou de la nuit" },
+    part: "{{points}} · {{lord}}, {{standing}}",
+    standing: { Own: "sa propre division", Friend: "ami", Neutral: "neutre", Enemy: "ennemi" },
+    aspectValue: "signe {{house}} · {{kind}}",
+    aspect: { OpenFriend: "aspect amical ouvert", SecretFriend: "aspect amical secret", SecretEnemy: "aspect hostile secret", OpenEnemy: "aspect hostile ouvert", none: "pas d’aspect" },
+    sahams: "Sahams",
+    sahamCol: { saham: "Saham", sign: "Signe", degree: "Degré", lord: "Maître", house: "Maison", formula: "Formule", shift: "Règle des 30°" },
+    formula: "{{minuend}} − {{subtrahend}} + lagna",
+    formulaNight: "{{minuend}} − {{subtrahend}} + lagna (forme de nuit)",
+    lagna: "lagna",
+    shifted: "30° ajoutés",
+    notShifted: "non ajoutés",
+    reading: "Le bala est sur vingt (somme des cinq parts ÷ 4). L’amitié et l’aspect sur le lagna de l’année se comptent de signe à signe dans le thème annuel ; les signes sont dans le repère rasi. La maison d’un saham est la maison de signe comptée depuis le lagna de l’année.",
+  },
   shortcuts: {
     title: "Raccourcis clavier",
     open: "Raccourcis",
````

- [ ] **Step 4: Uçtan uca akış**

**Yeni dosya: `app/e2e/tajika.desk.spec.ts`**

````ts
// Varshaphala II akışı (Plan 28): yıl lordu dökümü ve saham tablosu. Ayrı dosyadır:
// `desk.spec.ts` ve `varsha.desk.spec.ts` değişmez; "e2e" projesi adı `desk.spec.ts` ile biten
// her dosyayı koşar.
import { expect, test } from "@playwright/test";
import { ipcCalls, mockIpc } from "./ipc";

test("varshaphala: the year lord with its candidates and the saham table follow the selected year", async ({ page }) => {
  await mockIpc(page, { session: true });
  await page.goto("/");
  await expect(page.getByRole("heading", { level: 1, name: "Örnek Danışan" })).toBeVisible();
  await page.keyboard.press("Meta+k");
  const palette = page.getByRole("dialog", { name: "Komut paleti" });
  await palette.getByRole("combobox").fill("varshaphala");
  await palette.getByRole("option", { name: /Varshaphala panelini aç\/kapat/ }).click();
  const panel = page.getByRole("region", { name: "Varshaphala" });
  await expect(panel.getByRole("table", { name: "Varshaphala: yılın olguları" })).toBeVisible();

  // Delhi fikstürünün 27. yılı: gündüz yılı; lagnaya bakan tek aday Satürn.
  await expect(panel.getByText(/^Doğrulanmamış tablo: hadda tablosu/)).toBeVisible();
  await expect(panel.getByText("Gündüz yılı: dönüş anında Güneş ufkun üstünde.")).toBeVisible();
  await expect(panel.getByText("Yıl lordu: Satürn. Yıl lagnasına bakan adayların balası en yüksek olanı.")).toBeVisible();
  const candidates = panel.getByRole("table", { name: "Yıl lordu adayları: panchavargiya bala" });
  await expect(candidates.locator("tbody tr")).toHaveCount(5);
  await expect(candidates.locator("tbody tr[data-chosen] th")).toHaveText("Satürn (yıl lordu)");
  await expect(candidates.locator('tbody tr[data-candidate="Saturn"] td').last()).toHaveText("3. burç · gizli dost bakış");
  await expect(candidates.locator('tbody tr[data-candidate="Sun"]').locator("th, td")).toHaveText([
    "Güneş",
    "muntha lordu",
    "7.50 · Jüpiter, düşman",
    "7.39",
    "3.75 · Venüs, düşman",
    "5.00 · Ay, nötr",
    "5.00 · Güneş, kendi dilimi",
    "28.64",
    "7.16",
    "12. burç · bakış yok",
  ]);
  const sahams = panel.getByRole("table", { name: "Sahamlar" });
  await expect(sahams.locator("tbody tr")).toHaveCount(12);
  await expect(sahams.locator('tbody tr[data-saham="Punya"]').locator("th, td")).toHaveText(["Punya", "İki", "20°32′", "Merkür", "6", "Ay − Güneş + lagna", "eklenmedi"]);
  await expect(sahams.locator('tbody tr[data-saham="Yashas"]').locator("th, td")).toHaveText(["Yashas", "Kov", "28°38′", "Satürn", "2", "Jüpiter − Punya + lagna", "30° eklendi"]);
  await expect(panel.getByText("Yöntem: varsha.tajika_v1")).toBeVisible();
  // Geniş tablo klavyeyle kaydırılır.
  const scroll = panel.getByRole("group", { name: "Yıl lordu adayları: panchavargiya bala" });
  await scroll.focus();
  await expect(scroll).toBeFocused();

  // Sonraki yıl: aynı istek yeni yılın bölümünü de getirir (ayrı komut yoktur).
  await panel.getByRole("button", { name: "Sonraki yıl" }).click();
  await expect(panel.getByText("Yıl lordu: Jüpiter. Yıl lagnasına bakan adayların balası en yüksek olanı.")).toBeVisible();
  await expect(candidates.locator("tbody tr")).toHaveCount(3);
  await expect(candidates.locator("tbody tr").first().locator("td").first()).toHaveText("muntha lordu, doğum lagnasının lordu");
  await expect(sahams.locator('tbody tr[data-saham="Punya"] td').first()).toHaveText("Bal");
  expect(((await ipcCalls(page, "compute_varsha")) as { age: number | null }[]).map((c) => c.age)).toEqual([null, 27]);
});
````

- [ ] **Step 5: Testler, akış ve kapılar**

```bash
cargo fmt --all --check
cargo test --workspace 2>&1 | grep -E "^test result" | grep -vc "ok\."
pnpm --dir app exec vitest run ui/varsha ui/panels/VarshaPanel.test.tsx ui/i18n 2>&1 | grep -E "Test Files|Tests "
pnpm --dir app test 2>&1 | grep -E "Test Files|Tests "
pnpm --dir app build 2>&1 | grep "✓ built"
lsof -i :14328
pnpm --dir app exec playwright test --project=e2e --config playwright.port.config.ts 2>&1 | tail -1
pnpm --dir app exec playwright test --project=visual --config playwright.port.config.ts 2>&1 | tail -1
rm -rf app/test-results app/playwright-report
lsof -i :14328
grep -inE 'k(a|ā|aa)la|\bcala\b' app/ui/i18n/tr.ts app/ui/i18n/en.ts app/ui/i18n/fr.ts app/ui/varsha/TajikaSections.tsx
```
Expected: fmt çıktısız; sayaç `0`; odaklı Vitest koşusu yeşil; tam koşu `Test Files  111 passed (111)`, `Tests  1099 passed (1099)`; `✓ built`; iki `lsof` çıktısız; e2e `43 passed` (Plan 27'nin iki Varshaphala akışı değişmeden geçer); görsel `20 passed` (temeller değişmedi: D26); son komut çıktısız.

- [ ] **Step 6: Commit**

```bash
git add app/ui/varsha/TajikaSections.tsx app/ui/varsha/TajikaSections.test.tsx app/ui/panels/VarshaPanel.tsx app/ui/panels/VarshaPanel.test.tsx app/ui/i18n/tr.ts app/ui/i18n/en.ts app/ui/i18n/fr.ts app/e2e/tajika.desk.spec.ts
git diff --cached --stat
git diff --cached -U0 -- . ':!app/ui/test/fixtures/delhi.json' | grep '^+' | grep -v '^+++' | grep -inE 'k(a|ā|aa)la|\bcala\b'
git commit -m "feat(ui): year lord breakdown and saham table in the Varshaphala panel, with the unverified-table note" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
git status --short
```
Expected: sekiz dosya; yasaklı ad taraması çıktısız; `git status --short` boş (port dosyası dışlama listesindedir).

---

### Task 8: Kapılar, REVIEW.md'nin elle denetim kaydı ve sahibine devir

Yol haritası §5 görev (8) ve "Sahibin denetimi" paragrafı; Y2–Y4. Kod değişmez; bulunan bir hata kendi düzeltme commit'iyle çözülür ve bu görev baştan koşulur. Bu görevin tek dosyası belgedir. Gerçek uygulama çalıştırılmaz: **[insan]** maddeleri ve tablo onayları sahibine devredilir ve sonraki planı engellemez (Y3). `BASE`, Task 1 Step 1'de okunan commit'tir (bu plan yazılırken `698203a`).

**Files:**
- Modify: `tests/golden/modules/varsha/REVIEW.md`

**Interfaces:**
- Consumes: Task 1–7'nin tamamı.
- Produces: yeşil kapılar, kural ve gizlilik taramaları, `REVIEW.md`'de "Elle denetim kaydı (Plan 28)" ve "Gözden geçirme kaydı (Plan 28)".

- [ ] **Step 1: Rust kapıları ve dokunulmayan dosyalar**

```bash
export PATH="$HOME/.rustup/toolchains/stable-aarch64-apple-darwin/bin:$HOME/.cargo/bin:/opt/homebrew/bin:$PATH"
BASE=698203a
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings 2>&1 | tail -1
cargo test --workspace 2>&1 | grep -E "^test result|Running"
cargo test --workspace 2>&1 | grep -E "^test result" | grep -vc "ok\."
cargo test -p jyotish-desk --test varsha --test tajika -- --nocapture 2>&1 | grep -E "^compute_varsha|^tajika:"
cargo deny check 2>&1 | tail -1
PATH="$HOME/.rustup/toolchains/1.93-aarch64-apple-darwin/bin:$PATH" cargo check -p jyotish-core -p atlas -p store -p jyotish-desk --all-targets 2>&1 | tail -1
git diff $BASE..HEAD --stat -- deny.toml Cargo.toml Cargo.lock app/package.json app/pnpm-lock.yaml app/vite.config.ts app/playwright.config.ts app/src-tauri/capabilities app/src-tauri/tauri.conf.json app/src-tauri/Cargo.toml app/src-tauri/src crates/store crates/atlas crates/ephemeris crates/jyotish-core/Cargo.toml crates/jyotish-core/src/lib.rs crates/jyotish-core/src/search crates/jyotish-core/src/varsha/solar_return.rs crates/jyotish-core/src/varsha/mudda.rs crates/jyotish-core/src/varsha/muntha.rs crates/jyotish-core/tests/varsha_golden.rs crates/jyotish-core/tests/modules_golden.rs app/src-tauri/tests/varsha.rs app/src-tauri/tests/ui_fixture.rs app/src-tauri/tests/modules.rs app/ui/api.ts app/ui/layout app/ui/panels/registry.ts app/ui/test/fixture.ts app/ui/test/render.tsx app/e2e/ipc.ts app/e2e/desk.spec.ts app/e2e/varsha.desk.spec.ts app/e2e/visual.spec.ts app/e2e/visual.spec.ts-snapshots app/e2e/varsha.visual.spec.ts-snapshots app/e2e/calendar.visual.spec.ts-snapshots
```
Expected: fmt çıktısız; clippy `Finished`; testler: `jyotish-core` lib `544 passed`, `avastha_golden` 5, golden 8, `modules_golden` 17, `tajika_golden` 5, `varsha_golden` 3; `atlas` 6 / 11 / 13 / 8 / 3; `ephemeris` 1 / 7 / 1 / 1 / 1 / 7 / 5 / 15; `store` lib `122 passed; 0 failed; 1 ignored`; `jyotish-desk` lib `68 passed`, `avastha` 1, `bhava` 1, `bindings` 1, `calendar` 1, `compute_chart` 1, `ephemeris_table` 1, `modules` 1, `natal_extras` 1, `open_client` 1, `sankranti` 1, `tajika` 1, `ui_fixture` 2, `varsha` 1; sayaç `0`; `compute_varsha median` satırı 20 ms'nin altında (ölçüm: 4,0 ms; yük altında düşen bütçe testi makine sakinken yeniden koşulur, bütçe gevşetilmez) ve `tajika: 205 reports, …` satırı; deny `advisories ok, bans ok, licenses ok, sources ok`; MSRV `Finished`; `git diff --stat` çıktısız (bağımlılıklar, uygulama katmanının kaynağı, `ephemeris` crate'i, olay araması, Plan 27'nin hesapları ve testleri, katalog, fikstür üreticisi, e2e taklidi ve görsel temeller değişmedi).

- [ ] **Step 2: Arayüz kapıları**

```bash
lsof -i :14328
pnpm --dir app test 2>&1 | grep -E "Test Files|Tests "
pnpm --dir app build 2>&1 | grep "✓ built"
pnpm --dir app exec playwright test --project=e2e --config playwright.port.config.ts 2>&1 | tail -1
pnpm --dir app exec playwright test --project=visual --config playwright.port.config.ts 2>&1 | tail -1
rm -rf app/test-results app/playwright-report
lsof -i :14328
node --test "scripts/release/*.test.mjs" 2>&1 | grep -E "ℹ (pass|fail)"
git status --short
```
Expected: iki `lsof` çıktısız; `Test Files  111 passed (111)`, `Tests  1099 passed (1099)`; `✓ built`; e2e `43 passed`; görsel `20 passed`; betik testleri `pass 14`, `fail 0`; `git status --short` boş.

- [ ] **Step 3: Kural, gizlilik ve "yalnızca ek" taramaları (tabandan bu yana)**

```bash
BASE=698203a
git diff $BASE..HEAD -U0 -- . ':!app/ui/test/fixtures/delhi.json' | grep '^+' | grep -v '^+++' | grep -inE 'k(a|ā|aa)la|\bcala\b'
git log $BASE..HEAD --format=%B | grep -inE 'k(a|ā|aa)la|\bcala\b'
git diff $BASE..HEAD --name-only | grep -inE 'k(a|ā|aa)la|\bcala\b'
grep -ciE 'k(a|ā|aa)la' app/ui/test/fixtures/delhi.json
git diff $BASE..HEAD --name-only | grep -vE '^(app|crates|tests)/'
git ls-files | grep -E 'playwright\.port\.config|^\.superpowers'
echo "trailers: $(git log $BASE..HEAD --format=%B | grep -c '^Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>$') commits: $(git rev-list --count $BASE..HEAD)"
git diff $BASE..HEAD -U0 -- app/ui | grep '^+' | grep -E 'console\.(log|info|warn|error|debug)'
git diff $BASE..HEAD -U0 -- crates app/src-tauri/src | grep '^+' | grep -E 'println!|eprintln!|dbg!|log::|tracing::'
git diff $BASE..HEAD -U0 -- app/ui | grep '^+' | grep -E '\b(alert|confirm|prompt)\(|window\.(print|open)\('
grep -rnE 'XMLHttpRequest|WebSocket|\bfetch\(|localStorage|sessionStorage|Date\.now|new Date' app/ui/varsha/TajikaSections.tsx
grep -rnE '#\[serde\(default' crates/jyotish-core/src/varsha
echo "removed: $(git diff $BASE..HEAD -U0 -- crates/jyotish-core/src/varsha/mod.rs app/ui/i18n/tr.ts app/ui/i18n/en.ts app/ui/i18n/fr.ts app/ui/panels/VarshaPanel.tsx app/ui/bindings.ts tests/golden/modules/README.md tests/golden/modules/varsha/REVIEW.md | grep -c '^-[^-]')"
echo "collect: $(git diff $BASE..HEAD -U0 -- crates/jyotish-core/src/varsha/collect.rs | grep -c '^-[^-]') panel test: $(git diff $BASE..HEAD -U0 -- app/ui/panels/VarshaPanel.test.tsx | grep -c '^-[^-]')"
git tag --points-at HEAD
```
Expected: fikstür sayacı `0`; `trailers: 7 commits: 7` (iki sayı eşit); `removed: 0` (sekiz dosyada tabana göre silinen ya da yeniden sarılan satır yok); `collect: 3 panel test: 1` (toplayıcının üç satırı üçlü demete genişler; panel testinde tablo sayısı). Bunların dışındaki her komut çıktısızdır (çıktısız `grep` 1 ile çıkar; beklenen budur): yasaklı ad yok; `app/`, `crates/` ve `tests/` dışında dosya yok; port dosyası ve `.superpowers/` izlenmiyor; arayüzde `console`, Rust kaynağında log çağrısı yok (`eprintln!` yalnızca `app/src-tauri/tests/` altındadır); yasak çağrı yok; yeni bileşen ağ, depolama ve sistem saati kullanmaz; IPC tiplerinde `serde(default)` yok; etiket yok.

- [ ] **Step 4: REVIEW.md: elle denetim kaydı ve gözden geçirme kaydı**

Kayıt `REVIEW.md`'nin sonuna eklenir. Aşağıdaki blokta yedi **[otomatik]** madde işaretli gelir: blok **yalnızca Step 1 ve Step 2 bu oturumda yeşil görüldüyse** uygulanır; düşen bir test varsa uygulanmaz, düzeltme commit'i atılır ve bu görev baştan koşulur. Sekiz **[insan]** maddesi, 13–40. noktaların "Durum" sütunu ve T5–T8'in "Onay" sütunları **işaretlenmez**: yalnızca sahibi işaretler. Yürüten ajan tabloları başka bir yazılımla ya da çevrimiçi kaynakla karşılaştırmaz; gerçek uygulamayı çalıştırmaz. Yürüten ajan örnekleri yazan oturumdan ayrı biriyse, "Gözden geçirme kaydı (Plan 28)" tablosuna kendi satırını ekleyebilir: on yedi örnekte yalnızca `input`'tan ve bu dosyanın kural ve tablolarından başlayarak, motoru çalıştırmadan yeniden hesap yapar ve sonucu yazar (yol haritası §8: yeniden türetme).

````diff
diff --git a/tests/golden/modules/varsha/REVIEW.md b/tests/golden/modules/varsha/REVIEW.md
index cf998df..0bad06a 100644
--- a/tests/golden/modules/varsha/REVIEW.md
+++ b/tests/golden/modules/varsha/REVIEW.md
@@ -327,3 +327,56 @@ Denetleyen (sahibi), tarih ve kullanılan basılı kaynak (Plan 28 bölümü):
 | Denetleyen | Tarih | Kaynak | Sonuç |
 |---|---|---|---|
 | — | — | — | Bekliyor |
+
+## Elle denetim kaydı (Plan 28)
+
+**[otomatik]** maddeler, adı geçen testler yeşil görüldükten sonra işaretlenir. **[insan]**
+maddelerini ve yukarıdaki 13–40. noktalar ile T1–T8'in "Onay" sütunlarını yalnızca sahibi
+işaretler; bunlar sonraki planı engellemez (yol haritası Y3).
+
+- [x] **[otomatik]** Bakış türü, tam açı, dostluk, deeptamsha, orb ve gündüz-gece okuması:
+  `crates/jyotish-core/src/varsha/tajika.rs` (6 test; sayımın iki yönden aynı sonucu verdiği
+  ikinci yazımla).
+- [x] **[otomatik]** Hadda tablosu (dilim genişlikleriyle ikinci yazım; her burçta beş lord; lord
+  toplamları), Tajika drekkana (yedili sıranın yinelenmesiyle ikinci yazım), kalem payları, uccha
+  ve bir grahanın elle türetilmiş balası: `varsha/panchavargiya.rs` (7 test).
+- [x] **[otomatik]** Üçlülük tablosu (element kuralıyla ikinci yazım), gün-gece lordu, adayların
+  toplanması, seçim ve eşitlik kuralları: `varsha/year_lord.rs` (5 test).
+- [x] **[otomatik]** Saham tablosunun biçimi, 30° kuralı (iki yayın toplamıyla ikinci yazım),
+  gündüz ve gece biçimleri: `varsha/saham.rs` (6 test); raporun bölümü, doğum saati bilinmeyen
+  harita ve tropikal-rasi kipi: `varsha/tajika_report.rs` (3 test).
+- [x] **[otomatik]** El örnekleri: sekiz bala, beş yıl lordu ve dört saham dosyası (48 saham
+  satırı) motorla uyuşur; kapsam testleri durumları sabitler:
+  `crates/jyotish-core/tests/tajika_golden.rs` (5 test).
+- [x] **[otomatik]** Gerçek motor: beş doğum anı × 41 yaş; gündüz-gece okuması gün doğumu ve
+  batımıyla (ufka on dakikadan yakın dönüşler dışında) uyuşur; seçim dökümden, sahamlar haritanın
+  boylamlarından yeniden kurulur: `app/src-tauri/tests/tajika.rs` (1 test).
+- [x] **[otomatik]** Panel: not, gündüz-gece satırı, yıl lordu ve kuralı, aday tablosu, saham
+  tablosu, gece biçimi, doğum saati bilinmeyen harita ve üç dil:
+  `app/ui/varsha/TajikaSections.test.tsx` (7 test); akış: `app/e2e/tajika.desk.spec.ts`.
+- [ ] **[insan]** T5 hadda tablosunun altmış hücresi basılı kaynakla karşılaştırıldı (özellikle
+  İkizler'in 2. ve 3., Yay'ın 4. ve 5. dilimi: 22. nokta).
+- [ ] **[insan]** T6 Tajika drekkana lordları (otuz altı hücre) ve 25. noktadaki seçim onaylandı.
+- [ ] **[insan]** T7 üçlülük tablosu (yirmi dört hücre) ve beş görevin tanımı (27. nokta)
+  onaylandı.
+- [ ] **[insan]** T1 bakış türleri, T2 deeptamsha ve orb okuması (14–17. noktalar) onaylandı.
+- [ ] **[insan]** T3 kalem puanları, bölme kuralı ve kalemlerde kullanılan dostluk (18–21.
+  noktalar) onaylandı.
+- [ ] **[insan]** Seçim ve eşitlik kuralları ile Ay'ın yıl lordu olması (29–34. noktalar)
+  onaylandı.
+- [ ] **[insan]** T8'in on iki formülü, gece biçimleri ve 30° kuralı (35–40. noktalar) onaylandı;
+  ilk sürümün saham listesi yeterli bulundu ya da eklenecek sahamlar formülleriyle yazıldı.
+- [ ] **[insan]** Gerçek uygulamada bilinen bir haritanın bir yılı açıldı: yıl lordu dökümü ve en
+  az üç saham elle yapılan hesapla karşılaştırıldı; "doğrulanmamış tablo" notu görüldü.
+
+## Gözden geçirme kaydı (Plan 28)
+
+Gözden geçiren (örnekleri yazan dışında biri) her örnekte yalnızca `input`'tan başlar, motoru
+çalıştırmadan ve Rust kaynağını okumadan, bu bölümün okuma kurallarından ve tablolarından balayı
+(`panchavargiya/`), görevleri, adayları ve seçimi (`year_lord/`) ya da on iki sahamı (`saham/`)
+yeniden hesaplar; sonucunu `expected` ile karşılaştırır ve aşağıya adını, tarihini ve bulduğu
+farkları yazar.
+
+| Gözden geçiren | Tarih | Sonuç |
+|---|---|---|
+| Plan 28'i yazan oturum (örneklerin yazarı) | 2026-11-28 | Örnekler, motorun kaynağından ayrı yazılmış bir türetmeyle (kesirli aritmetik; hadda genişliklerle, drekkana yedili sırayla, navamsha element kuralıyla, 30° kuralı iki yayın toplamıyla) kural metninden üretildi ve motorla karşılaştırıldı: sekiz bala örneği, beş yıl lordu örneği, dört saham örneğinde 48 saham; fark yok. Sınır: türetmeyi ve motoru aynı yazar yazdı ve tablolar aynı bellekten geldi; bir hücredeki ortak yanlış ikisinde de aynıdır. Basılı kaynak onayı sahibinindir. |
````

```bash
grep -c '^- \[x\] \*\*\[otomatik\]\*\*' tests/golden/modules/varsha/REVIEW.md
grep -c '^- \[ \] \*\*\[insan\]\*\*' tests/golden/modules/varsha/REVIEW.md
grep -c 'Bekliyor |$' tests/golden/modules/varsha/REVIEW.md
grep -inE 'k(a|ā|aa)la|\bcala\b' tests/golden/modules/varsha/REVIEW.md
```
Expected: `7`; `8`; `89`; son komut çıktısız.

- [ ] **Step 5: Commit, port dosyasının silinmesi ve ilerleme notu**

```bash
git add tests/golden/modules/varsha/REVIEW.md
git diff --cached --stat
git diff --cached -U0 -- . ':!app/ui/test/fixtures/delhi.json' | grep '^+' | grep -v '^+++' | grep -inE 'k(a|ā|aa)la|\bcala\b'
git commit -m "docs(review): manual check record for the Tajika section; table approval handed to the owner" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
rm -f app/playwright.port.config.ts
rm -rf app/test-results app/playwright-report
lsof -i :14328
git status --short
```
Expected: bir dosya; yasaklı ad taraması çıktısız; `lsof` çıktısız; `git status --short` boş.

İlerleme notlarına (depo dışında; `git add` edilmez) `Plan 28 Task 8: kapılar geçti; otomatik maddeler işaretli, insan maddeleri ve tablo onayları sahibine devredildi (<tarih>)` yazılır. **Sahibine devredilenler** (yol haritasının "Sahibin denetimi" paragrafı; ayrıntı `REVIEW.md`'nin Plan 28 bölümünde):

1. **T5 hadda tablosu, altmış hücre.** Özellikle İkizler'in 2. ve 3., Yay'ın 4. ve 5. dilimi (22. nokta) ve dilim sınırının hangi dilime ait olduğu (23. nokta).
2. **T6 Tajika drekkana lordları, otuz altı hücre** ve D3 bölümü yerine bu tablonun kullanılması (25. nokta).
3. **T3 kalem puanları (on altı hücre), bölme kuralı ve kalemlerde kullanılan dostluk** (18–21. noktalar); T4 derin noktalar.
4. **T1 bakış türleri ve T2 deeptamsha** (on iki ve yedi hücre); orbun ortalama olarak okunması; bakışa güç puanı verilmemesi (14–17. noktalar).
5. **Beş görevin tanımı ve T7 üçlülük tablosu, yirmi dört hücre**; gün-gece lordunun burç lordu olarak okunması (27, 28. noktalar); gündüz-gece tanımı (13. nokta).
6. **Seçim ve eşitlik sırası:** lagnaya bakışın orbsuz okunması, eşitlikte görev sayısı ve görev sırası, hiçbir aday bakmıyorsa muntha lordu, Ay için özel kural olmaması (29–34. noktalar).
7. **Saham listesi (on iki) ve T8'in on iki satırı:** her formül, gece biçimi, 30° kuralı ve Punya'yı kullanan sahamlar (35–40. noktalar).
8. **[insan]** Gerçek uygulamada bilinen bir haritanın bir yılında yıl lordu dökümünün ve en az üç sahamın elle hesapla karşılaştırılması.

Bir hücre ya da okuma değişirse önce `REVIEW.md` ve el örnekleri, sonra çekirdekteki sabit ve ikinci yazımı değişir ve `TAJIKA_METHOD` `varsha.tajika_v2` olur. Bütün onaylar gelince `tajika.unverified` notu ayrı bir commit'le çıkarılır (D23).

---

## Sonraki işlere verilen API

Bu planın ürettiği ve sonraki işlerin tüketeceği adlar. Rust adları `jyotish_core::varsha` yolundadır (D1).

| API | Tüketen | Not |
|---|---|---|
| `tajika_aspect`, `tajika_aspects`, `tajika_aspect_kind`, `tajika_aspect_angle`, `deeptamsha`, `DEEPTAMSHA_DEG`, `TajikaAspect`, `TajikaAspectKind` | Tajika yogaları (planlanmadı); bakış tablosunun panelde gösterimi | Saf; yaklaşan-uzaklaşan ayrımı yoktur (hız girdisi eklenmelidir) |
| `tajika_relation`, `TajikaRelation`, `is_day_chart`, `TAJIKA_GRAHAS` | Ay dönüşü gibi öteki Tajika haritaları | Saf |
| `panchavargiya_bala`, `PanchavargiyaBala`, `PanchaPart`, `PanchaStanding`, `hadda_lord`, `tajika_drekkana_lord`, `uccha_points`, `HADDA`, `TAJIKA_DREKKANA`, `PANCHAVARGIYA_MAX`, `PANCHAVARGIYA_DIVISOR` | Yedi grahanın tam bala tablosu (panelde yalnızca adaylar gösterilir); AI paneli | Yedi grahanın hepsini döner |
| `year_lord`, `YearLord`, `YearLordCandidate`, `YearLordRule`, `YearOffice`, `trirashi_lord`, `day_night_lord`, `TRIRASHI_LORDS` | AI paneli; yıl lordunun dasa ağacında işaretlenmesi | Kural raporda yazılıdır |
| `sahams`, `saham_lon`, `Saham`, `SahamId`, `SahamPoint`, `SahamFormula`, `SAHAM_FORMULAS` | Saham listesinin genişletilmesi: tabloya satır ve `SahamId`'ye kol eklenir; ev başlangıcı isteyen sahamlar için `SahamPoint`'e yeni kol gerekir | Doğum haritasının sahamları aynı fonksiyonla hesaplanabilir (panelde yok) |
| `tajika_report`, `TajikaReport`, `TAJIKA_METHOD`, `VarshaReport.tajika` | Arayüz, AI paneli | `method` taşır; saat bilinmiyorsa `None` |
| Arayüz: `varsha/TajikaSections.tsx`, `PANCHA_PARTS`; i18n `tajika.*` | Notun çıkarılması (D23); bakış tablosu | Fikstürde `varsha.*.report.tajika` |

## Başarı ölçütleri

- `compute_varsha` raporu, doğum saati bilinen her haritada `tajika` bölümünü taşır: gündüz-gece okuması, beş görevin adayları (her biri beş kalem, toplam, bala ve yıl lagnasına bakışla), seçilen yıl lordu ve kuralı, on iki saham. Doğum saati bilinmiyorsa bölüm Rust'ta boştur.
- Plan 27'nin hiçbir hesabı, testi, komutu ve arayüz dosyası (panelin yedi satırlık eki ve bir test satırı dışında) değişmemiştir; `ephemeris` crate'ine, olay aramasına ve uygulama katmanının kaynağına dokunulmamıştır.
- Tabloların her biri çekirdekte bir sabit, testte bir ikinci yazım ve `REVIEW.md`'de hücre hücre bir tablodur (T1–T8); on yedi el örneği motorla uyuşur; gerçek motorda gündüz-gece okuması gün doğumu ve batımıyla, seçim dökümle, sahamlar haritanın boylamlarıyla uyuşur.
- Varshaphala paneli yıl lordu dökümünü ve saham tablosunu "doğrulanmamış tablo" notuyla gösterir; seçilen yıl değişince bölüm de değişir; metinler üç dildedir ve klasik adlar çevrilmez.
- Kapılar yeşildir: `jyotish-core` lib 544, `tajika_golden` 5, `jyotish-desk` `tajika` 1, Vitest 111 / 1099, e2e 43, görsel 20; `cargo deny` ve MSRV temizdir; yasaklı ad taraması boştur.
- `REVIEW.md`'de yedi **[otomatik]** madde işaretli; sekiz **[insan]** maddesi, yirmi sekiz nokta (13–40) ve T5–T8'in kırk sekiz satırı sahibine devredilmiştir.

## Bu planın kapsamadıkları

- Tajika yogaları (on altı yoga), yaklaşan ve uzaklaşan bakış ayrımı, bakışın güç puanı, tri-pataki chakra ve yıllık yorum (yol haritası §4.14, §7).
- İki graha arası bakış tablosunun panelde gösterimi; yedi grahanın tam panchavargiya tablosu (panel yalnızca adayları gösterir); balaya göre sınıf adları.
- Daha geniş saham listesi; ev başlangıcı ya da ev lordu isteyen sahamlar; doğum haritasının sahamları; sahamların çizimde işaretlenmesi.
- Ay'ın yıl lordu olamayacağı okuması, bala alt sınırı, yıl lagnasına orb'lu bakış (REVIEW 29–34).
- Gün ya da saat lordunu görev sayan okuma; gün doğumuna göre gündüz-gece (REVIEW 13, 27).
- Yıl lordunun dasa ağacında ya da yıllık harita çiziminde işaretlenmesi; bölümün ayrı bir panel olması.
- Tabloların sahibince onaylanması ve notun çıkarılması (Task 8'de devredildi).
- Tutulmalar ve mundane haritalar (Plan 30), Sarvatobhadra chakra (Plan 31), ilerletmeler (Plan 32).

## Yol haritasına geri bildirim (farklar ve boşluklar)

1. **§4.14 "Bağımlılık: … `hora_lord` (Plan 17), gün doğumu."** Bu plan ikisini de kullanmaz. Gündüz-gece okuması yıllık haritanın lagnasından ve Güneş'inden yapılır (D3); gün-gece lordu burç lordu olarak okunur (D11). Neden: okuma saf kalır ve kutup gününde de tanımlıdır; gün doğumu yalnızca gerçek motor testinde ikinci tanımdır (205 dönüşün 196'sında aynı; öteki dokuzu ufka on dakikadan yakındır ve karşılaştırılmaz). Sahibi gün doğumuna göre okumayı isterse `is_day_chart` yerine panchangın anları kullanılır ve kimlik `v2` olur.
2. **§4.14 "ilk sürüm … (öneri: on altı saham)".** İlk sürüm on iki sahamdır (D15). Neden: sahibin isteği dar ve bilinen bir küme; seçilenlerin terimleri yalnızca graha, lagna ve Punya'dır. On altıya çıkarmak ev başlangıcı ya da ev lordu isteyen sahamları getirir ve hangi ev sisteminin okunacağı ayrı bir karardır.
3. **§4.14 "adayın lagnaya Tajika bakışı (açı ve orb tablosu)".** Lagnaya bakış burçtan burca sayılır; orb aranmaz (D12). Açı ve orb tablosu çekirdekte vardır ve iki graha arası bakışta kullanılır, ama bu planın gösterdiği hiçbir sonuç orba bağlı değildir. Neden: lagnanın deeptamshası yoktur; orb'lu okuma ek bir kural isterdi.
4. **Boşluk: bakışın güç puanı.** Yol haritası tabloyu "açı, orb, dost-düşman türü" diye tanımlar; güç puanı tablosu sayılmamıştır ve bu plan da eklemez (D4). Tajika yogaları planlanırsa o planın tablosudur; klasik birim adı Ek A'ya satır ister.
5. **Boşluk: tabloların sahibinden gelmemesi.** Yol haritası planın yazılmasından önce tabloların sağlanmasını önermişti; sağlanmadı ve plan Y4 yoluyla ilerledi. Sonuç: bu plan tek başına sekiz tablo ve yirmi sekiz nokta devreder (§8 "denetim birikimi"). Öneri: Plan 31 yazılmadan önce en azından T5 (hadda) ve T8 (sahamlar) kapatılsın; ikisi panelde en çok görünen tablolardır.
6. **§5 görev taslağı (5) ve (6).** Rapora bağlama, bağlamalar ve fikstür (5). görevde, gerçek motor testi (6). görevdedir (D27); taslakta ikisi de yazılı değildi.

## Self-Review

1. **Kapsam:** yol haritası §4.14'ün ikinci yarısının her cümlesi "Kapsam" tablosunda bir göreve ve karara bağlıdır; kapsam dışı bırakılanlar "Bu planın kapsamadıkları"nda ve `REVIEW.md`'de yazılıdır.
2. **Yer tutucu yok:** her adım tam kod ya da tam `diff` taşır. Üretilen iki dosya komutla üretilir. On yedi el örneği tam içerikle verilmiştir.
3. **Ad tutarlılığı:** `TajikaAspectKind`, `tajika_relation`, `is_day_chart`, `HADDA`, `TAJIKA_DREKKANA`, `PanchaPart`, `PanchavargiyaBala`, `YearOffice`, `TRIRASHI_LORDS`, `YearLordRule`, `year_lord`, `SahamId`, `SahamPoint`, `SAHAM_FORMULAS`, `sahams`, `TajikaReport`, `TAJIKA_METHOD`, `TajikaSections`, `PANCHA_PARTS` adları Interfaces bölümlerinde, kodda, testlerde ve "Sonraki işlere verilen API" tablosunda aynıdır.
4. **Eşzamanlılık:** paylaşılan dosyalar çapalarıyla listelidir; Task 8 Step 1 dokunulmayan dosyaların farkını, Step 3 "yalnızca ek" sayacını denetler. `ephemeris` crate'ine, olay aramasına ve `SkyEventKind`'a dokunulmaz.
5. **Deneme uygulaması:** bu belgenin kod ve `diff` blokları, deponun `698203a` kopyasında her görev ayrı commit olarak uygulanmış denemenin commit'lerinden bayt bayt alınmıştır; sayaçlar ve beklenen çıktılar o koşulardan okunmuştur. E2e ve görsel testler 14328 portunda koşulmuştur. Belge yazıldıktan sonra blokları (22 yeni dosya, 5 test modülü ve üstüne 5 uygulama, 14 `diff`) tabanın düz bir kopyasına belgedeki sırayla uygulanmış ve ağaç deneme commit'iyle karşılaştırılmıştır: üretilen iki dosya dışında fark boştur. Kapılar bu ikinci kopyada yeniden koşulmamıştır.
6. **Tabloların kaynağı:** hiçbir tablo sahibinden ya da basılı bir kaynaktan gelmedi; hepsi bellekten aktarıldı ve hiçbiri başka bir yazılımla karşılaştırılmadı. İkinci yazımlar ve bağımsız türetme tabloların **iç tutarlılığını ve uygulanışını** doğrular; bir hücrenin klasik kaynakla uyuşup uyuşmadığını doğrulamaz. En zayıf yerler: hadda tablosunun dört hücresi (D8), drekkana tablosunun seçimi (D9), Ay'ın yıl lordu olması (D13) ve gece değişimi olmayan dört sahamın listesi (D16).
7. **Yasaklı ad:** bu belge `grep -inE 'k(a|ā|aa)la|\bcala\b'` ile taranmıştır ve çıktı boştur.
