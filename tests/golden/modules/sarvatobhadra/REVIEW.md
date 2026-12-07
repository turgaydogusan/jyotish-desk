# Sarvatobhadra chakra: okuma kuralları, bellekten yazılan tablolar ve gözden geçirme kaydı

Kaynak: yol haritası (`docs/superpowers/specs/2026-11-27-eksikler-yol-haritasi.md`) §4.15 ve
Plan 31'in kararları. Çekirdek: `crates/jyotish-core/src/sarvatobhadra/`; komut:
`app/src-tauri/src/sarvatobhadra_commands.rs`; panel: `app/ui/panels/SarvatobhadraPanel.tsx`.

Bu dizinde JSON örnek yoktur. El örnekleri birim testleridir (`nakshatra28.rs`, `grid.rs`,
`vedha.rs`, `collect.rs` içindeki `mod tests`); her beklenen değerin türetmesi testin yorumunda
adım adım yazılıdır. Değerler kuraldan elle türetilmiştir; motor çıktısı ve başka bir yazılımın
çıktısı buraya ve testlere kopyalanmaz (K9). Bir değer motorla uyuşmazsa önce kural yeniden
okunur; beklenen değer motor çıktısına bakarak düzeltilmez.

**Bu planın üç tablosu klasik tanımdan bellekten yazılmıştır** (Y4): 28'li bölümün yayları (§1),
81 hücrenin yerleşimi (§2) ve vedha hedefleri (§3). Sahibi basılı bir kaynakla hücre hücre
onaylayana dek panel **"doğrulanmamış tablo"** notu taşır. Onay kutuları her bölümün sonundadır.

## 1. Yirmi sekizli nakshatra bölümü (Abhijit)

### 1.1 Okuma kuralları

1. **Abhijit'in yayı.** Abhijit, Uttara Ashadha'nın dördüncü (son) padası ile Shravana'nın ilk
   on beşte birinden derlenir: 276°40′00″ – 280°53′20″, genişliği 4°13′20″.
2. **Komşuların kısalması.** Uttara Ashadha 266°40′ – 276°40′ (10°00′00″), Shravana
   280°53′20″ – 293°20′ (12°26′40″). Öteki yirmi beş nakshatra 13°20′ genişliğinde durur.
   Üç yayın toplamı iki tam nakshatradır; çember boşluksuzdur.
3. **Numaralar.** 28'li sırada 1–20 27'liyle aynıdır; 21 Uttara Ashadha, 22 Abhijit, 23 Shravana;
   24–28 27'li 23–27'dir.
4. **27'li bölüm değişmez.** Motorun dasası, kutaları, taraları ve panchangı 27'li bölümü
   kullanmayı sürdürür (`zodiac::nakshatra_pada`); 28'li bölüm yalnızca bu ızgaranındır.
5. **Pada.** 28'li bölümün padası yoktur. Panelde yazılan pada 27'li bölümdendir; Abhijit'te
   pada boş bırakılır.
6. **Çerçeve.** Nakshatra her zaman sidereal boylamdan okunur; haritanın zodyak kipi tropikal-rasi
   olsa da ızgara sidereal nakshatradır (K5'ten bilinçli ayrılma, §2'deki burç hücresi de öyle).

### 1.2 Bellekten yazılan tablo (hücre hücre onay)

| # | Nakshatra | Başı | Sonu | Genişlik | Onay |
|---|---|---|---|---|---|
| 1–20 | Ashwini … Purva Ashadha | 0°00′00″ … 253°20′00″ | 13°20′00″ … 266°40′00″ | 13°20′00″ | [ ] |
| 21 | Uttara Ashadha | 266°40′00″ | 276°40′00″ | 10°00′00″ | [ ] |
| 22 | Abhijit | 276°40′00″ | 280°53′20″ | 4°13′20″ | [ ] |
| 23 | Shravana | 280°53′20″ | 293°20′00″ | 12°26′40″ | [ ] |
| 24–28 | Dhanishta … Revati | 293°20′00″ … 346°40′00″ | 306°40′00″ … 360°00′00″ | 13°20′00″ | [ ] |

### 1.3 Onay bekleyen noktalar (sahibi)

- [ ] Abhijit'in yayı (öteki okuma: Shravana'nın ilk dörtte biri, yani 276°40′ – 283°20′).
- [ ] 28'li bölümün yalnızca bu ızgarada kullanılması; dasa ve kutaların 27'li bölümde durması.
- [ ] Abhijit'te padanın boş bırakılması (öteki okuma: 27'li padanın yazılması).

## 2. Seksen bir hücre

### 2.1 Okuma kuralları

1. **Yön.** Satır 1 üstte doğu, sütun 9 sağda güney, satır 9 altta batı, sütun 1 solda kuzeydir.
2. **Beş kuşak.** 81 hücre iç içe dört kuşak ile ortadan oluşur: 32 + 24 + 16 + 8 + 1 = 81.
3. **Birinci kuşak (32).** Dört köşede ara yönler (sol üst Ishana, sağ üst Agni, sağ alt
   Nairrita, sol alt Vayu); köşesiz 28 hücrede 28'li nakshatralar, sol üstten saat yönünde
   Krittika'dan başlayıp Bharani'de biter.
4. **İkinci kuşak (24).** Burç ile ötekiler dönüşümlüdür: Koç, Pazar, Boğa, Pazartesi, İkizler,
   Salı, Yengeç, Çarşamba, Aslan, Perşembe, Başak, Cuma, Terazi, Cumartesi, Akrep, Nanda, Yay,
   Bhadra, Oğlak, Jaya, Kova, Rikta, Balık, Purna. Yedi vara ve beş tithi grubu kendi sıralarında
   yürür. Dört hareketli burç (Koç, Yengeç, Terazi, Oğlak) bu kuşağın dört köşesindedir.
5. **Üçüncü kuşak (16).** On altı ünlü, kuşağın sol üst (kuzeydoğu, Ishana yanı) hücresinden
   saat yönünde — ikinci kuşakla aynı başlangıç köşesi: a, ā, i, ī, u, ū, ṛ, ṝ, ḷ, ḹ, e, ai, o,
   au, aṃ, aḥ.
6. **Dördüncü kuşak (8).** Sekiz ses sınıfı, aynı köşeden saat yönünde: a (on altı ünlü), ka, ca,
   ṭa, ta, pa, ya, śa. Sınıfların harfleri: ka kha ga gha ṅa; ca cha ja jha ña; ṭa ṭha ḍa ḍha ṇa;
   ta tha da dha na; pa pha ba bha ma; ya ra la va; śa ṣa sa ha.
7. **Orta hücre boştur.** Tanrısal ad, yıldız ya da işaret yazılmaz.
8. **Harfler üç dilde aynıdır** (K11): Latin harfli IAST yazımı; arayüz harfleri çevirmez.
9. **Kapsam dışı.** Ad harfinden nakshatra çıkarımı (yol haritası §4.15 (d)); iyi-kötü sınıfı,
   puan ve yorum; Devanagari yazım.

### 2.2 Bellekten yazılan tablo (hücre hücre onay)

`K` köşe (ara yön), `R` burç, `V` vara, `T` tithi grubu, `U` ünlü, `S` ses sınıfı, `·` orta.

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

Satır satır onay kutusu: [ ] 1 · [ ] 2 · [ ] 3 · [ ] 4 · [ ] 5 · [ ] 6 · [ ] 7 · [ ] 8 · [ ] 9

### 2.3 Onay bekleyen noktalar (sahibi)

- [ ] Yön yerleşimi: doğu yukarı, güney sağ (öteki okuma: kuzey yukarı).
- [ ] Dış kuşağın Krittika'dan saat yönünde yürümesi (öteki okuma: Ashwini'den başlama).
- [ ] Köşelerdeki dört ara yönün sırası (Ishana, Agni, Nairrita, Vayu).
- [ ] İkinci kuşakta burç ile vara ve tithi grubunun dönüşümlü durması; varaların tithi
      gruplarından önce gelmesi.
- [ ] Üçüncü ve dördüncü kuşağın ünlüler ve ses sınıfları olması; orta hücrenin boş bırakılması.
- [ ] İkinci, üçüncü ve dördüncü kuşağın hepsinin kendi sol üst (kuzeydoğu) hücresinden saat
      yönünde yürümesi.
- [ ] **[insan]** Bütünüyle öteki bir klasik iç yerleşim: ünlüler kuşakların köşelerinde,
      ikinci kuşakta ünsüz harfler, üçüncü kuşakta on iki burç (her kenarda üç), dördüncü
      kuşakta tithi grupları ile varalar, ortada Purna. Basılı kaynak bu yerleşimi
      doğrularsa §2.2'nin iç hücrelerinin hemen hepsi değişir.
- [ ] Harflerin IAST yazımı ve üç dilde aynı yazılması.

## 3. Vedha (yöntem `sarvatobhadra.grid_v1`)

### 3.1 Okuma kuralları

1. **Nerede olur.** Vedha yalnızca dış kuşağın nakshatra hücreleri arasındadır. İçteki kuşağın
   hücreleri (burç, vara, tithi grubu, harf) ilk sürümde vedha almaz ve vermez.
2. **Karşı vedha.** Grahanın bakışı ızgaranın ortasından karşı kenara düşer; düştüğü hücre karşı
   (sammukha) vedhadır. Bağıntı bakışımlıdır: on dört çift.
3. **Yan vedha.** Karşı hücrenin iki komşusu grahanın sağ ve solundadır. Sağ ile sol, bakışın
   yönüne göredir: bakış yönü (dc, dr) ise sağ (−dr, dc) adımıdır.
4. **Kenarın ucu.** Komşunun yerinde köşe (ara yön) duruyorsa o yan vedha yoktur. Sekiz nakshatra
   böyledir: Bharani (sol), Krittika (sağ), Ashlesha (sol), Magha (sağ), Vishakha (sol),
   Anuradha (sağ), Shravana (sol), Dhanishta (sağ).
5. **Hareket kuralı.** Her graha karşı vedhayı verir; geri giden (retro) graha ayrıca sağ ve sol
   vedhayı verir. Retro, boylam hızının eksi olmasıdır. Durağanlık (hızın sıfıra yaklaşması) ayrı
   bir sınıf değildir.
6. **Güneş ile Ay.** Ayrı bir kuralları yoktur: ikisi de düz gider, ikisi de yalnızca karşı
   vedhayı verir.
7. **Düğümler.** Rahu ve Ketu ızgarada yerini alır ama vedha vermez: ortalama düğümün sürekli
   geri gidişi her gün üç vedha demek olurdu.
8. **Kim verir.** Vedhayı yalnızca geçiş grahaları verir; doğum grahaları ızgarada yerini alır,
   vedha çizmez.
9. **Kapsam dışı.** Vedhanın iyi-kötü sınıfı, puanı ve yorumu; vedhanın kırılması (bir başka
   grahanın engeli kaldırması); ad harfinden ya da tithiden vedha.

### 3.2 Bellekten yazılan tablo (satır satır onay)

| # | Nakshatra | Kenar | Karşı | Sağ | Sol | Onay |
|---|---|---|---|---|---|---|
| 1 | Ashwini | kuzey | Purva Phalguni | Uttara Phalguni | Magha | [ ] |
| 2 | Bharani | kuzey | Magha | Purva Phalguni | — | [ ] |
| 3 | Krittika | doğu | Shravana | — | Abhijit | [ ] |
| 4 | Rohini | doğu | Abhijit | Shravana | Uttara Ashadha | [ ] |
| 5 | Mrigashira | doğu | Uttara Ashadha | Abhijit | Purva Ashadha | [ ] |
| 6 | Ardra | doğu | Purva Ashadha | Uttara Ashadha | Mula | [ ] |
| 7 | Punarvasu | doğu | Mula | Purva Ashadha | Jyeshtha | [ ] |
| 8 | Pushya | doğu | Jyeshtha | Mula | Anuradha | [ ] |
| 9 | Ashlesha | doğu | Anuradha | Jyeshtha | — | [ ] |
| 10 | Magha | güney | Bharani | — | Ashwini | [ ] |
| 11 | Purva Phalguni | güney | Ashwini | Bharani | Revati | [ ] |
| 12 | Uttara Phalguni | güney | Revati | Ashwini | Uttara Bhadrapada | [ ] |
| 13 | Hasta | güney | Uttara Bhadrapada | Revati | Purva Bhadrapada | [ ] |
| 14 | Chitra | güney | Purva Bhadrapada | Uttara Bhadrapada | Shatabhisha | [ ] |
| 15 | Swati | güney | Shatabhisha | Purva Bhadrapada | Dhanishta | [ ] |
| 16 | Vishakha | güney | Dhanishta | Shatabhisha | — | [ ] |
| 17 | Anuradha | batı | Ashlesha | — | Pushya | [ ] |
| 18 | Jyeshtha | batı | Pushya | Ashlesha | Punarvasu | [ ] |
| 19 | Mula | batı | Punarvasu | Pushya | Ardra | [ ] |
| 20 | Purva Ashadha | batı | Ardra | Punarvasu | Mrigashira | [ ] |
| 21 | Uttara Ashadha | batı | Mrigashira | Ardra | Rohini | [ ] |
| 22 | Abhijit | batı | Rohini | Mrigashira | Krittika | [ ] |
| 23 | Shravana | batı | Krittika | Rohini | — | [ ] |
| 24 | Dhanishta | kuzey | Vishakha | — | Swati | [ ] |
| 25 | Shatabhisha | kuzey | Swati | Vishakha | Chitra | [ ] |
| 26 | Purva Bhadrapada | kuzey | Chitra | Swati | Hasta | [ ] |
| 27 | Uttara Bhadrapada | kuzey | Hasta | Chitra | Uttara Phalguni | [ ] |
| 28 | Revati | kuzey | Uttara Phalguni | Hasta | Purva Phalguni | [ ] |

### 3.3 Onay bekleyen noktalar (sahibi)

- [ ] Sağ ve solun bakışa göre tanımı (öteki okuma: izleyicinin sağı ve solu, yani tablonun yan
      sütunlarının yer değiştirmesi).
- [ ] **[insan]** Yan hedeflerin karşı hücrenin iki komşusu olması (öteki okuma: yan vedha
      ızgaranın iki köşegeni boyunca yürür; o zaman Krittika'nın yanları Bharani ile Vishakha,
      Rohini'nin yanları Ashwini ile Swati, Ashwini'nin yanları Rohini ile Jyeshtha olur).
      Bu seçim §3.2'nin elli altı yan hedefinin kırk sekizini değiştirir ve kabul edilirse
      yöntem kimliği `sarvatobhadra.grid_v2` olur (D17).
- [ ] **[insan]** Vedhanın yalnızca nakshatra hücrelerine düşmesi (§3.1 #1, D10). Öteki okuma:
      vedha çizgisi geçtiği her hücreyi vurur — harfler, ünlüler, burçlar, tithi grupları ve
      varalar da vedha alır; ad harfi, tithi ve gün okumaları o çizgiden okunur.
- [ ] Yalnızca retro grahanın yan vedha vermesi (öteki okuma: hızlı giden graha da verir;
      ya da her graha her zaman üçünü birden verir).
- [ ] Durağanlığın ayrı bir sınıf olmaması.
- [ ] Güneş ile Ay'ın ayrı bir kuralının olmaması.
- [ ] Düğümlerin vedha vermemesi (öteki okuma: ortalama düğüm retro sayılır ve üç vedha verir).
- [ ] Kenarın ucundaki sekiz nakshatrada yan vedhanın düşmesi (öteki okuma: köşeden sonraki
      nakshatraya sarması).
- [ ] Vedhanın yalnızca geçiş grahalarından gelmesi.

## 4. Elle denetim kaydı (Plan 31 Task 8)

Her maddenin başında, otomatik bir karşılığı olup olmadığı yazılıdır. **[otomatik]** maddelerin
karşılığı testlerdedir; yürüten ajan testin adını göstererek işaretler. **[insan]** maddeler
yalnızca gerçek uygulamaya (ya da basılı bir kaynağa) bakan bir insan tarafından doğrulanır ve
sahibine devredilir; devir sonraki planı engellemez (Y3). Gerçek uygulamada yalnızca deneme
danışanları kullanılır.

- [x] **[otomatik]** 28'li bölüm: yaylar boşluksuz ve toplamı 360°; Abhijit'in yayı Uttara
  Ashadha'nın son padası ile Shravana'nın on beşte biridir; 0,25° adımla bütün çemberde 27'li
  bölümle uyuşur; sınırlar ve çember dönüşü kesindir. (`nakshatra28.rs` dört test)
- [x] **[otomatik]** Izgara: 81 hücrenin her biri bir kez dolar (28 + 12 + 7 + 5 + 16 + 8 + 4 + 1);
  üretilen tablo elle yazılmış ikinci yazımla hücre hücre aynıdır; dış kuşak Krittika'dan saat
  yönündedir ve köşeleri ara yönlere bırakır; iç kuşaklar burçları, ünlüleri ve ses sınıflarını
  sırayla taşır; dört hareketli burç ikinci kuşağın köşelerindedir; hücre aramaları birbirinin
  tersidir. (`grid.rs` beş test)
- [x] **[otomatik]** Vedha: hedefler elle yazılmış 28 satırlık tabloyla aynıdır; karşı bağıntısı
  bakışımlıdır ve on dört çift verir, hedef her zaman karşı kenardadır; sağ ile sol karşılıklıdır
  ve yalnızca kenarların ucundaki sekiz nakshatrada düşer; düz giden graha bir, retro iki ya da
  üç vuruş verir ve sıra karşı, sağ, soldur; aralık dışı numara kenarsız ve hedefsizdir.
  (`vedha.rs` beş test)
- [x] **[otomatik]** Toplayıcı: dokuz doğum grahası `Graha::ALL` sırasında hücrelerine oturur,
  padası 27'li bölümdendir ve Abhijit'te boştur; geçiş anı verilmezse geçiş ve vedha boştur;
  vedhayı yalnızca geçiş grahaları verir ve düğümler vermez; retro geçiş grahası üç hücreyi
  vurur ve vurulan doğum grahalarını `Graha::ALL` sırasında yazar; geçiş anı haritadan önce
  denetlenir; doğum saati bilinmiyorsa yerleşim değişmez ve rapor `approximate` taşır;
  tropikal-rasi kipi yerleşimi değiştirmez. (`collect.rs` dört test)
- [x] **[otomatik]** Komut: `compute_sarvatobhadra` gerçek motorla golden anların hepsinde ve iki
  zodyak kipinde çalışır; yerleşim haritanın nakshatrasıyla, vedha `compute_transits`'in geçiş
  grahalarıyla uyuşur; hataları var olan kodlara eşler (`invalid_location`,
  `invalid_transit_input{field}`, `unsupported_schema_version`); ms bütçesinin altındadır.
  (`app/src-tauri/tests/sarvatobhadra.rs`, ölçülen ortanca 906 µs, bütçe 15 ms)
- [x] **[otomatik]** Izgara bileşeni: dokuz satır dokuz sütun, her hücre içeriğini sözle söyler,
  grahalar hücrelerinde ve tam adlarıyla okunur, vedha işareti biçim ve sözdür, seçim değişince
  ızgara yeniden kurulmaz. (`SbcGrid.test.tsx` yedi test)
- [x] **[otomatik]** Panel: doğum ve geçiş yerleşimi, varsayılan seçim Ay, seçim değişince
  işaretler değişir, düğüm vedha vermez, vurulan doğum grahaları sözle listelenir, geçiş anı
  değişince rapor yeniden istenir ve ızgara yerinde durur, hata `role="alert"` ve yeniden
  denenir, geçiş anı yokken seçici `aria-disabled` taşır ama odak sırasında durur, "doğrulanmamış
  tablo" notu üç dilde görünür ve harfler çevrilmez. (`SarvatobhadraPanel.test.tsx` on bir test;
  `app/e2e/sarvatobhadra.desk.spec.ts` iki akış)
- [x] **[otomatik]** Görsel temeller: açık tema, koyu tema ve retro grahanın üç işareti
  (`app/e2e/sarvatobhadra.visual.spec.ts`, üç PNG; yalnızca yerelde koşar).
- [x] **[otomatik]** Bütün kapılar yeşildir: `cargo fmt`, `clippy -D warnings`,
  `cargo test --workspace`, MSRV `cargo check`, `pnpm test` (1110 test), `pnpm build`, e2e ve
  görsel (67 test). `cargo deny check` yalnızca tabandan gelen `serde_json` (RUSTSEC-2026-0649,
  RUSTSEC-2026-0650) ve yanked `pin-project-lite` uyarılarını verir; bu plan bağımlılık
  eklemedi, `Cargo.lock` değişmedi.

- [ ] **[insan]** §1.2'nin üç yayı basılı bir kaynakla karşılaştırılır.
- [ ] **[insan]** §2.2'nin dokuz satırı basılı bir kaynakla hücre hücre karşılaştırılır.
- [ ] **[insan]** §3.2'nin yirmi sekiz satırı basılı bir kaynakla karşılaştırılır; sağ ile solun
  yönü (§3.3) karara bağlanır.
- [ ] **[insan]** Panel gerçek uygulamada bir deneme danışanıyla açılır: ızgara dar ve geniş
  panoda okunur durur, geçiş anı değişince yerleşim yerinde güncellenir, seçili grahanın vedha
  işaretleri doğru hücrelerdedir.
- [ ] **[insan]** Ekran okuyucuyla: ızgara kutusu başlığıyla duyurulur, hücreler içeriğini ve
  üzerindeki grahaları sözle söyler, vedha işareti renk görülmeden de anlaşılır.
- [ ] **[insan]** Denetim boyunca terminalde (Rust ve Vite çıktısı) danışan adı, doğum verisi,
  koordinat, yer ya da dosya yolu görünmez.

### 4.1 Yürütülen el denetiminin kaydı

Gözden geçiren bir insan değildir: görev gözden geçirmeleri, yazan oturumdan ayrı model
oturumlarıdır. Bu kayıt insan denetiminin yerine geçmez ve yukarıdaki **[insan]** maddeleri ile
onay noktaları açık durur. Aşağıdaki değerler `python3` ile kuraldan, motorun çıktısına
bakılmadan yeniden türetilmiştir; yürüten ajan gerçek uygulamayı çalıştırmamış ve sonuçları
başka bir yazılımla ya da çevrimiçi kaynakla karşılaştırmamıştır.

- **28'li bölüm.** Yaylar kesirli aritmetikle (tam sayı oranlarıyla) kuruldu; 0,25° adımla bütün
  çemberde 27'li bölümle eşleşme ve üç kısalan yayın toplamının iki tam nakshatra etmesi ayrıca
  denetlendi.
- **Izgara.** 81 hücre, halka kuralından (32 + 24 + 16 + 8 + 1) bağımsız olarak kuruldu;
  Rust'taki elle yazılmış tabloyla hücre hücre aynı çıktı.
- **Vedha.** Hedefler, bakış yönünün (dc, dr) → (−dr, dc) dönüşüyle ızgaradan türetildi;
  28 satırın üçü de (karşı, sağ, sol) Rust'ın tablosuyla aynı çıktı.
- **El örnekleri.** FakeEph gökyüzünün dokuz grahasının sidereal boylamı, 28'li numarası,
  hücresi, 27'li padası ve retro durumu; anın on gün sonrası; Rohini'de retro bir grahanın üç
  hedefi; Anuradha'da retro Jüpiter'in vurduğu doğum grahası. Hepsi testlerdeki beklenen
  değerlerle aynıdır.
- **Kapsam dışı.** Grahaların astronomik doğruluğu bu kayıtta yeniden türetilmemiştir; o denetim
  motorun çapraz testlerine ve sahibine kalmıştır.

## 5. Gözden geçirme kaydı

| Tarih | Gözden geçiren | Kapsam | Sonuç |
|---|---|---|---|
| | | Bellekten yazılan üç tablonun basılı kaynakla karşılaştırılması (§1.2, §2.2, §3) | |
| | | Sahibinin okuma seçimleri onayı (§1.3, §2.3, §3) | |
