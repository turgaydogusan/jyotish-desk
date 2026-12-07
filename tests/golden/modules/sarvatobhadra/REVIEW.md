# Sarvatobhadra chakra: okuma kuralları, doğrulanmamış tablolar ve gözden geçirme kaydı

Kaynak: yol haritası (`docs/superpowers/specs/2026-11-27-eksikler-yol-haritasi.md`) §4.15 ve
Plan 31'in kararları. Çekirdek: `crates/jyotish-core/src/sarvatobhadra/`; komut:
`app/src-tauri/src/sarvatobhadra_commands.rs`; panel: `app/ui/panels/SarvatobhadraPanel.tsx`.

Bu dizinde JSON örnek yoktur. El örnekleri birim testleridir (`nakshatra28.rs`, `grid.rs`,
`vedha.rs`, `collect.rs` içindeki `mod tests`); her beklenen değerin türetmesi testin yorumunda
adım adım yazılıdır. Değerler kuraldan elle türetilmiştir; motor çıktısı ve başka bir yazılımın
çıktısı buraya ve testlere kopyalanmaz (K9). Bir değer motorla uyuşmazsa önce kural yeniden
okunur; beklenen değer motor çıktısına bakarak düzeltilmez.

**Bu planın üç tablosu basılı kaynakla denetlenmemiştir** (Y4). 28'li bölümün yayları (§1)
klasik tanımdan bellekten yazılmıştır. 81 hücrenin yerleşimi (§2) ile vedha hedefleri (§3)
grid v2'de sahibin yetki verdiği model oturumunun kararıdır (Fable kararı): çevrimiçi kaynaklardan
(ders notu, kitapçık taraması, dergi yazısı, ansiklopedi maddesi) derlenmiştir, sahibin baskısı
görülmemiştir. Sahibi basılı bir kaynakla hücre hücre onaylayana dek panel **"doğrulanmamış
tablo"** notu taşır. Onay kutuları her bölümün sonundadır; §4'ün dördüncü **[insan]**
maddesi baskıya bakılınca yapılacak en kısa denetimi listeler.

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
   İçerik sayımı 28 nakshatra + 16 ünlü + 20 ad harfi + 12 burç + 5 tithi grubu = 81'dir.
3. **Köşeler ünlüdür.** Her kuşağın dört köşesinde bir ünlü durur; köşenin ara yönü (kuzeydoğu
   Ishana, güneydoğu Agni, güneybatı Nairrita, kuzeybatı Vayu) hücrenin ikinci bilgisidir.
   Ünlüler kuşak kuşak ve her kuşakta Ishana'dan saat yönünde yürür: birinci kuşak a, ā, i, ī;
   ikinci u, ū, ṛ, ṝ; üçüncü ḷ, ḹ, e, ai; dördüncü o, au, aṃ, aḥ.
4. **Birinci kuşak (32).** Köşesiz 28 hücrede 28'li nakshatralar, sol üstten saat yönünde
   Krittika'dan başlayıp Bharani'de biter.
5. **İkinci kuşak (24).** Kenarlarda yirmi ad harfi (ünsüz), doğu kenarından saat yönünde:
   doğu a va ka ha ḍa; güney ma ṭa pa ra ta; batı na ya bha ja kha; kuzey ga sa da ca la.
   İkinci kuşağın "a" ünsüzü ile köşelerin "a" ünlüsü ayrı hücrelerdir.
6. **Üçüncü kuşak (16).** Kenarlarda on iki burç, her kenarda üç: doğu Boğa, İkizler, Yengeç;
   güney Aslan, Başak, Terazi; batı Akrep, Yay, Oğlak; kuzey Kova, Balık, Koç. Sabit burçlar
   (Boğa, Aslan, Akrep, Kova) kenarların başındadır.
7. **Dördüncü kuşak (8).** Kenarlarda dört tithi grubu, günleriyle birlikte: doğu Nanda (Pazar,
   Salı); güney Bhadra (Pazartesi, Çarşamba); batı Jaya (Perşembe); kuzey Rikta (Cuma).
8. **Orta hücre Purna'dır** (Cumartesi): beşinci tithi grubu. Tanrısal ad, yıldız ya da işaret
   yazılmaz.
9. **Harfler üç dilde aynıdır** (K11): Latin harfli IAST yazımı; arayüz harfleri çevirmez.
10. **Kapsam dışı.** Ad harfinden nakshatra çıkarımı (yol haritası §4.15 (d)); iyi-kötü sınıfı,
    puan ve yorum; Devanagari yazım.

### 2.2 Benimsenen tablo (hücre hücre onay)

`U` ünlü, `H` ad harfi (ünsüz), `R` burç, `T` tithi grubu (ayraçta günleri).

| | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 |
|---|---|---|---|---|---|---|---|---|---|
| **1** | U a | Krittika | Rohini | Mrigashira | Ardra | Punarvasu | Pushya | Ashlesha | U ā |
| **2** | Bharani | U u | H a | H va | H ka | H ha | H ḍa | U ū | Magha |
| **3** | Ashwini | H la | U ḷ | R Boğa | R İkizler | R Yengeç | U ḹ | H ma | Purva Phalguni |
| **4** | Revati | H ca | R Koç | U o | T Nanda (Paz, Sal) | U au | R Aslan | H ṭa | Uttara Phalguni |
| **5** | Uttara Bhadrapada | H da | R Balık | T Rikta (Cum) | T Purna (Cmt) | T Bhadra (Pzt, Çar) | R Başak | H pa | Hasta |
| **6** | Purva Bhadrapada | H sa | R Kova | U aḥ | T Jaya (Per) | U aṃ | R Terazi | H ra | Chitra |
| **7** | Shatabhisha | H ga | U ai | R Oğlak | R Yay | R Akrep | U e | H ta | Swati |
| **8** | Dhanishta | U ṝ | H kha | H ja | H bha | H ya | H na | U ṛ | Vishakha |
| **9** | U ī | Shravana | Abhijit | Uttara Ashadha | Purva Ashadha | Mula | Jyeshtha | Anuradha | U i |

Satır satır onay kutusu: [ ] 1 · [ ] 2 · [ ] 3 · [ ] 4 · [ ] 5 · [ ] 6 · [ ] 7 · [ ] 8 · [ ] 9

### 2.3 Onay bekleyen noktalar (sahibi)

Her kutunun yanında kararın kaynağı yazılıdır. **Fable kararı (web kaynakları, basılı kaynakla
denetlenmedi)** olan kutular sahibin yetki verdiği model oturumunda karara bağlanmıştır; basılı
kaynak onayı yine de beklenir.

- [ ] Yön yerleşimi: doğu yukarı, güney sağ (öteki okuma: kuzey yukarı). Fable kararı (web
      kaynakları, basılı kaynakla denetlenmedi): korunur; ders notu, kitapçık ve dergi yazısı
      birbirini tutar, kuzeyi yukarı çizen tek anlatımda içerik aynıdır, yalnızca çizim 90°
      dönüktür.
- [ ] Dış kuşağın Krittika'dan saat yönünde yürümesi (öteki okuma: Ashwini'den başlama). Fable
      kararı (web kaynakları, basılı kaynakla denetlenmedi): korunur; dört kaynak da Krittika
      der.
- [ ] Köşelerdeki dört ara yönün sırası (Ishana, Agni, Nairrita, Vayu). Fable kararı (web
      kaynakları, basılı kaynakla denetlenmedi): yön sırası korunur, ama köşe hücresi boş yön
      etiketi değil ünlü taşır; yön adı ikinci bilgidir.
- [ ] İkinci kuşağın yirmi ad harfi olması (öteki okuma: burç ile vara ve tithi grubunun
      dönüşümlü durması, yani v1'in yerleşimi). Fable kararı (web kaynakları, basılı kaynakla
      denetlenmedi): değişti; ders notunun varga tablosu ile dergi yazısı "a va ka ha ḍa" ile
      başlayan ünsüz kenarını verir ve v1'in dönüşümlü kuşağı hiçbir kaynakta yoktur.
- [ ] Üçüncü kuşağın on iki burç, dördüncü kuşağın tithi grupları ile günleri, orta hücrenin
      Purna olması (öteki okuma: ünlü halkası, ses sınıfı halkası ve boş orta). Fable kararı
      (web kaynakları, basılı kaynakla denetlenmedi): değişti; klasik hücre sayımı
      28 + 16 + 20 + 12 + 5 = 81'dir ve dört kaynak bu yerleşimi verir.
- [ ] Her kuşağın kendi kuzeydoğu köşesinden saat yönünde yürümesi. Fable kararı (web
      kaynakları, basılı kaynakla denetlenmedi): ilke korunur; yalnızca kuşakların içeriği
      değişir.
- [ ] **[insan]** Bütünüyle öteki klasik iç yerleşimin benimsenmesi (ünlüler kuşakların
      köşelerinde, ikinci kuşakta ünsüz harfler, üçüncü kuşakta on iki burç, dördüncü kuşakta
      tithi grupları ile varalar, ortada Purna). Fable kararı (web kaynakları, basılı kaynakla
      denetlenmedi): **bu yerleşim benimsendi** (grid v2); §2.2'nin dört köşesi ile iç 49
      hücresi, toplam 53 hücre değişti, 28 nakshatra hücresi yerinde durdu. Basılı kaynak
      doğrulaması sahibindedir.
- [ ] Harflerin IAST yazımı ve üç dilde aynı yazılması. Uygulama kararı; korunur.

## 3. Vedha (yöntem `sarvatobhadra.grid_v2`)

### 3.1 Okuma kuralları

1. **Nerede biter ve ne vurulur.** Karşı vedha yalnızca karşıdaki nakshatra hücresini vurur. Yan
   vedha köşegen boyunca geçtiği her iç hücreyi (harf, ünlü, burç, tithi grubu) ve uçtaki
   nakshatra hücresini vurur; çekirdek yol listesini `VedhaHit.path` olarak döner. Doğum
   grahaları yalnızca nakshatra hücrelerinde durduğu için `natal_hit` uç nakshatralardan
   hesaplanır. Ad harfi, tithi ve gün okumaları ilk sürümün kapsamı dışıdır.
2. **Karşı vedha.** Grahanın bakışı ızgaranın ortasından karşı kenara düşer; düştüğü hücre karşı
   (sammukha) vedhadır. Bağıntı bakışımlıdır: on dört çift. Bu sütun v1 ile aynıdır.
3. **Yan vedha.** Yan hedef, karşı hücrenin komşusu değil, grahanın kendi hücresinden başlayan
   45° köşegen yürüyüşünün ucudur. Bakış (dc, dr) ise sağ köşegenin adımı (dc − dr, dr + dc),
   solunki (dc + dr, dr − dc); yürüyüş dış kuşağa (satır ya da sütun 1 ya da 9) varınca durur.
   Sağ ile sol v1'deki yönü korur.
4. **Her nakshatranın iki yanı vardır.** Düşen yan yoktur. Kenarın ucundaki sekiz nakshatrada bir
   köşegen tek adımdır ve hiç iç hücreden geçmez: Bharani ↔ Krittika, Ashlesha ↔ Magha,
   Vishakha ↔ Anuradha, Shravana ↔ Dhanishta. Sağ ile sol karşılıklıdır: A'nın sağı B ise B'nin
   solu A'dır.
5. **Hareket kuralı.** Her graha karşı, sağ ve sol vedhayı verir. Retro (boylam hızının eksi
   olması) hangi vedhanın verildiğini değiştirmez ama rapordaki işaret durur, okuyan kendi
   ağırlığını koyabilsin diye. Durağanlık ayrı bir sınıf değildir.
6. **Güneş ile Ay.** Ayrı bir kuralları yoktur: öteki grahalar gibi üç vedhayı verirler.
7. **Düğümler.** Rahu ve Ketu de üç vedhayı verir; ortalama düğümün hızı eksi olduğu için
   işaretleri her zaman retrodur.
8. **Kim verir.** Vedhayı yalnızca geçiş grahaları verir; doğum grahaları ızgarada yerini alır,
   vedha çizmez.
9. **Kapsam dışı.** Vedhanın iyi-kötü sınıfı, puanı ve yorumu; vedhanın kırılması (bir başka
   grahanın engeli kaldırması); ad harfinden ya da tithiden vedha; kenarın ucundaki sekiz
   nakshatranın köşeye bitişik padasındaki grahanın köşe ünlüsünü de vurması (pada bilgisi ister).

### 3.2 Benimsenen tablo (satır satır onay)

"Yol" sütunları köşegenin geçtiği iç hücrelerdir, grahadan uzaklaşma sırasıyla; `U` ünlü,
`H` ad harfi, `R` burç, `T` tithi grubu.

| # | Nakshatra | Kenar | Karşı | Sağ | Sağın yolu | Sol | Solun yolu | Onay |
|---|---|---|---|---|---|---|---|---|
| 1 | Ashwini | kuzey | Purva Phalguni | Jyeshtha | H ca; R Balık; U aḥ; R Yay; H ya | Rohini | U u | [ ] |
| 2 | Bharani | kuzey | Magha | Anuradha | H la; R Koç; T Rikta (Cum); T Jaya (Per); R Akrep; H na | Krittika | — | [ ] |
| 3 | Krittika | doğu | Shravana | Bharani | — | Vishakha | H a; R Boğa; T Nanda (Paz, Sal); T Bhadra (Pzt, Çar); R Terazi; H ta | [ ] |
| 4 | Rohini | doğu | Abhijit | Ashwini | U u | Swati | H va; R İkizler; U au; R Başak; H ra | [ ] |
| 5 | Mrigashira | doğu | Uttara Ashadha | Revati | H a; H la | Chitra | H ka; R Yengeç; R Aslan; H pa | [ ] |
| 6 | Ardra | doğu | Purva Ashadha | Uttara Bhadrapada | H va; U ḷ; H ca | Hasta | H ha; U ḹ; H ṭa | [ ] |
| 7 | Punarvasu | doğu | Mula | Purva Bhadrapada | H ka; R Boğa; R Koç; H da | Uttara Phalguni | H ḍa; H ma | [ ] |
| 8 | Pushya | doğu | Jyeshtha | Shatabhisha | H ha; R İkizler; U o; R Balık; H sa | Purva Phalguni | U ū | [ ] |
| 9 | Ashlesha | doğu | Anuradha | Dhanishta | H ḍa; R Yengeç; T Nanda (Paz, Sal); T Rikta (Cum); R Kova; H ga | Magha | — | [ ] |
| 10 | Magha | güney | Bharani | Ashlesha | — | Shravana | H ma; R Aslan; T Bhadra (Pzt, Çar); T Jaya (Per); R Oğlak; H kha | [ ] |
| 11 | Purva Phalguni | güney | Ashwini | Pushya | U ū | Abhijit | H ṭa; R Başak; U aṃ; R Yay; H ja | [ ] |
| 12 | Uttara Phalguni | güney | Revati | Punarvasu | H ma; H ḍa | Uttara Ashadha | H pa; R Terazi; R Akrep; H bha | [ ] |
| 13 | Hasta | güney | Uttara Bhadrapada | Ardra | H ṭa; U ḹ; H ha | Purva Ashadha | H ra; U e; H ya | [ ] |
| 14 | Chitra | güney | Purva Bhadrapada | Mrigashira | H pa; R Aslan; R Yengeç; H ka | Mula | H ta; H na | [ ] |
| 15 | Swati | güney | Shatabhisha | Rohini | H ra; R Başak; U au; R İkizler; H va | Jyeshtha | U ṛ | [ ] |
| 16 | Vishakha | güney | Dhanishta | Krittika | H ta; R Terazi; T Bhadra (Pzt, Çar); T Nanda (Paz, Sal); R Boğa; H a | Anuradha | — | [ ] |
| 17 | Anuradha | batı | Ashlesha | Vishakha | — | Bharani | H na; R Akrep; T Jaya (Per); T Rikta (Cum); R Koç; H la | [ ] |
| 18 | Jyeshtha | batı | Pushya | Swati | U ṛ | Ashwini | H ya; R Yay; U aḥ; R Balık; H ca | [ ] |
| 19 | Mula | batı | Punarvasu | Chitra | H na; H ta | Revati | H bha; R Oğlak; R Kova; H da | [ ] |
| 20 | Purva Ashadha | batı | Ardra | Hasta | H ya; U e; H ra | Uttara Bhadrapada | H ja; U ai; H sa | [ ] |
| 21 | Uttara Ashadha | batı | Mrigashira | Uttara Phalguni | H bha; R Akrep; R Terazi; H pa | Purva Bhadrapada | H kha; H ga | [ ] |
| 22 | Abhijit | batı | Rohini | Purva Phalguni | H ja; R Yay; U aṃ; R Başak; H ṭa | Shatabhisha | U ṝ | [ ] |
| 23 | Shravana | batı | Krittika | Magha | H kha; R Oğlak; T Jaya (Per); T Bhadra (Pzt, Çar); R Aslan; H ma | Dhanishta | — | [ ] |
| 24 | Dhanishta | kuzey | Vishakha | Shravana | — | Ashlesha | H ga; R Kova; T Rikta (Cum); T Nanda (Paz, Sal); R Yengeç; H ḍa | [ ] |
| 25 | Shatabhisha | kuzey | Swati | Abhijit | U ṝ | Pushya | H sa; R Balık; U o; R İkizler; H ha | [ ] |
| 26 | Purva Bhadrapada | kuzey | Chitra | Uttara Ashadha | H ga; H kha | Punarvasu | H da; R Koç; R Boğa; H ka | [ ] |
| 27 | Uttara Bhadrapada | kuzey | Hasta | Purva Ashadha | H sa; U ai; H ja | Ardra | H ca; U ḷ; H va | [ ] |
| 28 | Revati | kuzey | Uttara Phalguni | Mula | H da; R Kova; R Oğlak; H bha | Mrigashira | H la; H a | [ ] |

### 3.3 Onay bekleyen noktalar (sahibi)

- [ ] Sağ ve solun bakışa göre tanımı (öteki okuma: izleyicinin sağı ve solu, yani tablonun yan
      sütunlarının yer değiştirmesi). Fable kararı (web kaynakları, basılı kaynakla
      denetlenmedi): korunur; dergi yazısı (K4) dakshina/vama'yı hedefleriyle bakışa göre verir,
      kuzeyi yukarı çizen anlatım aynı yönü başka sözle söyler; sağ/sol adını hedefleriyle yazan
      tek kaynak olduğu için güven orta–yüksek.
- [ ] **[insan]** Yan hedeflerin köşegen yürüyüşü olması (öteki okuma: karşı hücrenin iki
      komşusu, yani v1'in tablosu). Fable kararı (web kaynakları, basılı kaynakla denetlenmedi):
      **köşegen benimsendi** (D17); §3.2'nin elli altı yan hedefinin elli altısı da değişti,
      karşı sütunu 28 satırda aynı durdu ve yöntem kimliği `sarvatobhadra.grid_v2` oldu.
- [ ] **[insan]** Vedhanın yalnızca nakshatra hücrelerinde bitmesi (§3.1 #1, D10). Fable kararı
      (web kaynakları, basılı kaynakla denetlenmedi): **değişti**; yan vedha geçtiği her iç
      hücreyi ve uçtaki nakshatrayı vurur, karşı vedha yalnızca karşıdaki nakshatrayı vurur. Yol
      hücreleri raporda görünür; `natal_hit` uç nakshatralardan gelir; ad harfi ile tithi
      okumaları yine kapsam dışıdır.
- [ ] Her grahanın üçünü birden vermesi (öteki okuma: hareket dizesine göre tek yön — retroda
      sağ, hızlıda sol, orta hızda karşı). Fable kararı (web kaynakları, basılı kaynakla
      denetlenmedi): değişti; **bu maddenin güveni düşüktür.** Tek yönlü okuma graha başına
      hız eşiği ister, eşikler kaynaktan kaynağa değişir; üç yönlü okuma tek yönlünün üst
      kümesidir ve hiçbir çizgiyi gizlemez. Basılı kaynak tek yönü ve eşikleri veriyorsa bu
      ayrıca `grid_v3` olarak ele alınmalıdır.
- [ ] Durağanlığın ayrı bir sınıf olmaması. Fable kararı (web kaynakları, basılı kaynakla
      denetlenmedi): korunur; hiçbir kaynak onu ayırmaz.
- [ ] Güneş ile Ay'ın ayrı bir kuralının olmaması. Fable kararı (web kaynakları, basılı kaynakla
      denetlenmedi): korunur; üç yönlü okumada ayrı kural gerekmez.
- [ ] Düğümlerin de vedha vermesi (öteki okuma: v1'deki gibi hiç vermemesi). Fable kararı (web
      kaynakları, basılı kaynakla denetlenmedi): değişti; bütün kaynaklarda düğümler vedha
      verir, "her gün üç vedha" klasik okumanın kendisidir (D15 geri alındı).
- [ ] Kenarın ucundaki sekiz nakshatrada yan vedhanın düşmemesi. Fable kararı (web kaynakları,
      basılı kaynakla denetlenmedi): değişti; köşegen okumada düşen de saran da yoktur, o sekiz
      köşegen yalnızca tek adımdır.
- [ ] Vedhanın yalnızca geçiş grahalarından gelmesi. Uygulama kararı; korunur.

## 4. Elle denetim kaydı (Plan 31 Task 8)

Her maddenin başında, otomatik bir karşılığı olup olmadığı yazılıdır. **[otomatik]** maddelerin
karşılığı testlerdedir; yürüten ajan testin adını göstererek işaretler. **[insan]** maddeler
yalnızca gerçek uygulamaya (ya da basılı bir kaynağa) bakan bir insan tarafından doğrulanır ve
sahibine devredilir; devir sonraki planı engellemez (Y3). Gerçek uygulamada yalnızca deneme
danışanları kullanılır.

- [x] **[otomatik]** 28'li bölüm: yaylar boşluksuz ve toplamı 360°; Abhijit'in yayı Uttara
  Ashadha'nın son padası ile Shravana'nın on beşte biridir; 0,25° adımla bütün çemberde 27'li
  bölümle uyuşur; sınırlar ve çember dönüşü kesindir. (`nakshatra28.rs` dört test)
- [x] **[otomatik]** Izgara: 81 hücrenin her biri bir kez dolar (28 + 16 + 20 + 12 + 5);
  üretilen tablo elle yazılmış ikinci yazımla hücre hücre aynıdır; dış kuşak Krittika'dan saat
  yönündedir ve köşeleri ünlülere bırakır; her kuşak köşesi ünlüsünü taşır ve ara yönünü bilir;
  iç kuşaklar ad harflerini, burçları ve tithi gruplarını sırayla taşır; sabit burçlar
  kenarların başındadır; hücre aramaları birbirinin tersidir. (`grid.rs` altı test)
- [x] **[otomatik]** Vedha: hedefler ve köşegen yolları elle yazılmış 28 satırlık tabloyla
  aynıdır; karşı bağıntısı bakışımlıdır ve on dört çift verir, hedef her zaman karşı kenardadır;
  her nakshatranın iki yan hedefi vardır ve sağ ile sol karşılıklıdır; her graha karşı, sağ, sol
  sırasında üç vuruş verir ve yollar yalnızca iç hücrelerden geçer; aralık dışı numara kenarsız
  ve hedefsizdir. (`vedha.rs` beş test)
- [x] **[otomatik]** Toplayıcı: dokuz doğum grahası `Graha::ALL` sırasında hücrelerine oturur,
  padası 27'li bölümdendir ve Abhijit'te boştur; geçiş anı verilmezse geçiş ve vedha boştur;
  vedhayı yalnızca geçiş grahaları verir ve düğümler de verir; geçiş grahası iki köşegeni yürür,
  üç hücreyi vurur ve vurulan doğum grahalarını `Graha::ALL` sırasında yazar; geçiş anı haritadan önce
  denetlenir; doğum saati bilinmiyorsa yerleşim değişmez ve rapor `approximate` taşır;
  tropikal-rasi kipi yerleşimi değiştirmez. (`collect.rs` dört test)
- [x] **[otomatik]** Komut: `compute_sarvatobhadra` gerçek motorla golden anların hepsinde ve iki
  zodyak kipinde çalışır; yerleşim haritanın nakshatrasıyla, vedha `compute_transits`'in geçiş
  grahalarıyla uyuşur; hataları var olan kodlara eşler (`invalid_location`,
  `invalid_transit_input{field}`, `unsupported_schema_version`); ms bütçesinin altındadır.
  (`app/src-tauri/tests/sarvatobhadra.rs`, ölçülen ortanca 635 µs, bütçe 15 ms)
- [x] **[otomatik]** Izgara bileşeni: dokuz satır dokuz sütun, her hücre içeriğini sözle söyler,
  grahalar hücrelerinde ve tam adlarıyla okunur, vedha işareti ile köşegen yolunun işareti biçim
  ve sözdür, seçim değişince ızgara yeniden kurulmaz. (`SbcGrid.test.tsx` dokuz test)
- [x] **[otomatik]** Panel: doğum ve geçiş yerleşimi, varsayılan seçim Ay, seçim değişince
  işaretler değişir, düğüm de vedha verir, vurulan doğum grahaları sözle listelenir, geçiş anı
  değişince rapor yeniden istenir ve ızgara yerinde durur, hata `role="alert"` ve yeniden
  denenir, geçiş anı yokken seçici `aria-disabled` taşır ama odak sırasında durur, "doğrulanmamış
  tablo" notu üç dilde görünür ve harfler çevrilmez. (`SarvatobhadraPanel.test.tsx` on iki test;
  `app/e2e/sarvatobhadra.desk.spec.ts` iki akış)
- [x] **[otomatik]** Görsel temeller: açık tema, koyu tema ve bir grahanın iki köşegen yolu
  (`app/e2e/sarvatobhadra.visual.spec.ts`, üç PNG; yalnızca yerelde koşar).
- [x] **[otomatik]** Bütün kapılar yeşildir: `cargo fmt`, `clippy -D warnings`,
  `cargo test --workspace`, MSRV `cargo check`, `pnpm test` (1120 test), `pnpm build`, e2e ve
  görsel (68 test). `cargo deny check` yalnızca tabandan gelen `serde_json` (RUSTSEC-2026-0649,
  RUSTSEC-2026-0650) ve yanked `pin-project-lite` uyarılarını verir; bu plan bağımlılık
  eklemedi, `Cargo.lock` değişmedi.

- [ ] **[insan]** §1.2'nin üç yayı basılı bir kaynakla karşılaştırılır.
- [ ] **[insan]** §2.2'nin dokuz satırı basılı bir kaynakla hücre hücre karşılaştırılır.
- [ ] **[insan]** §3.2'nin yirmi sekiz satırı basılı bir kaynakla karşılaştırılır; sağ ile solun
  yönü (§3.3) karara bağlanır.
- [ ] **[insan]** Baskıya bakılınca yapılacak en kısa denetim (dördü de §2.2 ile §3.2'yi
  bağlar): (1) ikinci kuşağın doğu kenarı "a va ka ha ḍa" mı; (2) orta hücre Purna mı;
  (3) Krittika'nın üç vedhası Bharani, Shravana, Vishakha mı ve hangisi dakshina; (4) hareket
  dizesinin şerhi tek yön mü üç yön mü diyor (tek yön diyorsa §3.3'ün düşük güvenli maddesi
  `grid_v3` olarak yeniden açılır).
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
  Rust'taki elle yazılmış tabloyla hücre hücre aynı çıktı. Grid v2'de aynı türetim yenilendi:
  §2.2'nin 81 hücresi de karar kaydının tablosuyla eşleşti, 28 nakshatra hücresi yerinde durdu,
  4 köşe ile 49 iç hücre değişti.
- **Vedha.** Hedefler ve yollar, bakış yönünün (dc, dr) dönüşlerinden ızgaradan türetildi;
  28 satırın karşı, sağ, sol sütunları ile iki yol sütunu Rust'ın tablosuyla aynı çıktı. Karşı
  sütunu v1 ile 28/28 aynıdır, 56 yan hedefin 56'sı da değişmiştir; sekiz satırın bir yolu
  boştur (tek adımlık köşegen).
- **El örnekleri.** FakeEph gökyüzünün dokuz grahasının sidereal boylamı, 28'li numarası,
  hücresi, 27'li padası ve retro durumu; anın on gün sonrası; Anuradha'da duran Jüpiter'in üç
  hedefi ile sağ köşegeninin beş iç hücresi; Rohini'deki Jüpiter'in iki köşegeninin vardığı
  Ashwini ile Swati ve oradaki doğum grahaları; düz giden Satürn'ün de üç vedha vermesi;
  düğümlerin üç vedhası. Hepsi testlerdeki beklenen değerlerle aynıdır.
- **Kapsam dışı.** Grahaların astronomik doğruluğu bu kayıtta yeniden türetilmemiştir; o denetim
  motorun çapraz testlerine ve sahibine kalmıştır.

## 5. Gözden geçirme kaydı

| Tarih | Gözden geçiren | Kapsam | Sonuç |
|---|---|---|---|
| | | Üç tablonun basılı kaynakla karşılaştırılması (§1.2, §2.2, §3.2) | |
| | | Sahibinin okuma seçimleri onayı (§1.3, §2.3, §3) | |
