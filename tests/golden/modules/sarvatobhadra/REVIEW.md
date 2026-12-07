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
5. **Üçüncü kuşak (16).** On altı ünlü, saat yönünde: a, ā, i, ī, u, ū, ṛ, ṝ, ḷ, ḹ, e, ai, o, au,
   aṃ, aḥ.
6. **Dördüncü kuşak (8).** Sekiz ses sınıfı, saat yönünde: a (on altı ünlü), ka, ca, ṭa, ta, pa,
   ya, śa. Sınıfların harfleri: ka kha ga gha ṅa; ca cha ja jha ña; ṭa ṭha ḍa ḍha ṇa;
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
- [ ] Harflerin IAST yazımı ve üç dilde aynı yazılması.

## 3. Vedha

Bu bölüm Task 3'te doldurulur.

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

- [ ] **[insan]** §1.2'nin üç yayı basılı bir kaynakla karşılaştırılır.
- [ ] **[insan]** §2.2'nin dokuz satırı basılı bir kaynakla hücre hücre karşılaştırılır.
- [ ] **[insan]** Denetim boyunca terminalde (Rust ve Vite çıktısı) danışan adı, doğum verisi,
  koordinat, yer ya da dosya yolu görünmez.

## 5. Gözden geçirme kaydı

| Tarih | Gözden geçiren | Kapsam | Sonuç |
|---|---|---|---|
| | | Bellekten yazılan üç tablonun basılı kaynakla karşılaştırılması (§1.2, §2.2, §3) | |
| | | Sahibinin okuma seçimleri onayı (§1.3, §2.3, §3) | |
