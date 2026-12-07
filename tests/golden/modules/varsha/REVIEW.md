# Varshaphala el örnekleri: okuma kuralları, tablolar, onay bekleyen noktalar ve gözden geçirme kaydı

Kaynak: eksikler yol haritası §4.14 (ilk yarı) ve Plan 27'nin kararları; klasik dayanak Tajika
geleneğinin yıllık harita (varshaphala) bölümleridir (genel gönderme; alıntı yapılmaz). Bu
dizinde iki dizi durur:

- `muntha/`: iki lagna boylamı (doğum haritasının ve yıllık haritanın lagnası; sidereal sayılır)
  ve tamamlanan yıl. Her dosya munthanın burcunu, lordunu, iki haritadaki evini ve iki lagnanın
  lordunu yazar.
- `mudda/`: Ay'ın sidereal boylamı, tamamlanan yıl ve yılın gün olarak uzunluğu. Her dosya doğum
  nakshatrasını, ilk lord kuralının bölümden artanını, ilk lordu ve dokuz dönemin bitişini (yılın
  başından gün sayısı) yazar; üç dosya ilk dönemin dokuz alt dönemini de yazar.

Dönüş anı bir tablo değildir ve burada örneği yoktur: gerçek motorla
`app/src-tauri/tests/varsha.rs`'te denetlenir (yıllık haritanın Güneş'i doğumdaki sidereal
boylamından bir yay saniyesinden az ayrışır; aynı dönüşü olay araması da bir saniye içinde bulur).

Ephemeris yoktur. Değerler kuraldan türetilmiştir ve `derivation` alanında adım adım yazılıdır;
motor çıktısı buraya kopyalanmaz (K9). Bir değer motorla uyuşmazsa önce kural yeniden okunur.
Testler: `crates/jyotish-core/tests/varsha_golden.rs`.

## Okuma kuralları

1. **Tamamlanan yıl.** Yıllar doğumdan sayılır: tamamlanan yıl 0 doğum yılıdır (doğumdan ilk
   dönüşe), 1 ilk dönüşle başlayan yıldır. "N. yıl" diye yazılan sayı tamamlanan yılın bir
   fazlasıdır. En büyük tamamlanan yıl 120'dir.
2. **Dönüş anı.** Yıl, Güneş'in doğumdaki boylamına döndüğü anda başlar. Boylam her zodyak kipinde
   sidereal boylamdır (haritanın seçili ayanamsasıyla). Yılın sonu sonraki dönüştür; yılın
   uzunluğu iki dönüşün arasıdır (yaklaşık 365,2564 gün).
3. **Yıllık harita.** Dönüş anının haritasıdır: doğum haritasının ayarlarıyla (ayanamsa, düğüm, ev
   sistemi, zodyak kipi) ve seçilen yerde hesaplanır. Yer doğum yeridir; astrolog isterse bulunulan
   yeri seçer. Yer dönüş anını değiştirmez, yalnızca lagnayı ve evleri değiştirir.
4. **Muntha.** Doğumda lagnanın burcundadır ve tamamlanan her yılda bir burç ilerler: burcu, doğum
   lagnasının burcundan tamamlanan yıl kadar burç ötesidir (on ikide bir başa döner). Lordu o
   burcun lordudur. Evi burç evidir: doğum lagnasından ve yıllık lagnadan ayrı ayrı sayılır.
   Burçlar rasi çerçevesindedir. Munthanın yıl içindeki derece ilerleyişi hesaplanmaz.
5. **Lagna lordları.** Yıllık lagnanın ve doğum lagnasının lordu, burçlarının lordudur (aşağıdaki
   tablo). Yıl lordu seçilmez (Plan 28).
6. **Mudda dasanın ilk lordu.** Doğum nakshatrasının sırası (Ay'ın sidereal boylamından; Ashwini 1,
   Revati 27) ile tamamlanan yıl toplanır, 2 çıkarılır ve 9'a bölünür. Bölümden artan sayı mudda
   sırasındaki lordu verir: 1 Güneş, 2 Ay, 3 Mars, 4 Rahu, 5 Jüpiter, 6 Satürn, 7 Merkür, 8 Ketu,
   0 Venüs. Toplam eksiye düşerse (Ashwini ve doğum yılı: −1) artan yine 0–8 arasında okunur
   (−1 = −1 × 9 + 8).
7. **Dönemler.** Dokuz dönem ilk lorddan başlar ve mudda sırasını çevrimsel izler. İlk dönem yılın
   başında (dönüş anında) başlar ve tamdır: Ay'ın nakshatrada geçtiği yay için kesinti yapılmaz.
   Her dönem yılın `gün(lord) / 360` kadarını alır; yıl dönüşten dönüşe sayıldığı için dokuz dönem
   yılı boşluksuz doldurur ve son dönem sonraki dönüşte biter.
8. **Alt dönemler.** Her dönemin dokuz alt dönemi o dönemin lordundan başlar, aynı sırayı izler ve
   dönemi aynı paylarla böler.
9. **Doğum saati bilinmiyorsa** yıllık harita, muntha ve lagna lordları verilmez (hepsi lagna
   ister). Dönüş anı ve mudda dasa öğle konumlarından hesaplanır ve yaklaşık sayılır.
10. **Sayı prashnası.** Doğum lagnası sayıdan gelir ve muntha o lagnadan sayılır; yıllık harita
    dönüş anının kendi lagnasıyla hesaplanır.

## Tablolar

Burç lordları (uygulamanın ortak tablosu; düğümler burç lordu değildir):

| Burç | Koç | Boğa | İkizler | Yengeç | Aslan | Başak | Terazi | Akrep | Yay | Oğlak | Kova | Balık |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Lord | Mars | Venüs | Merkür | Ay | Güneş | Merkür | Venüs | Mars | Jüpiter | Satürn | Satürn | Jüpiter |

Mudda dasa: sıra, 360 günlük yıldaki gün ve ilk lord kuralının artanı. Günler Vimshottari
yıllarının üç katıdır (120 yıl → 360 gün).

| Sıra | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 |
|---|---|---|---|---|---|---|---|---|---|
| Lord | Güneş | Ay | Mars | Rahu | Jüpiter | Satürn | Merkür | Ketu | Venüs |
| Gün | 18 | 30 | 21 | 54 | 48 | 57 | 51 | 21 | 60 |
| Artan | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 0 |

Nakshatra bölümü: her nakshatra 13°20′'dır; sıra `tam kısım(boylam ÷ 13°20′) + 1`. Sınır sonraki
nakshatraya aittir (120° tam Magha'nın, 10. nakshatranın başıdır).

## Sahibin onayını bekleyen kurallar ve bilinen varyant noktaları

Kurallar bellekten aktarılmıştır (yol haritası Y4). Her satır basılı bir Tajika kaynağıyla
karşılaştırılmayı bekler; onaya dek dasa ağacının mudda görünümü "doğrulanmamış tablo" notunu
taşır. Yürüten ajan bu noktaları başka bir yazılımla ya da çevrimiçi bir kaynakla karşılaştırmaz.

| No | Nokta | Bu plandaki okuma | Bilinen öteki okuma | Durum |
|---|---|---|---|---|
| 1 | Dönüşün çerçevesi | Sidereal boylama dönüş, seçili ayanamsayla; her zodyak kipinde | Tropikal boylama dönüş (her yıl yaklaşık yirmi dakika erken gelir; lagnayı değiştirir) | Bekliyor |
| 2 | Yıllık haritanın yeri | Doğum yeri; astrolog bulunulan yeri seçebilir | Yalnızca doğum yeri; yalnızca o yıl yaşanan yer | Bekliyor |
| 3 | Munthanın sayımı | Doğum lagnasının burcu + tamamlanan yıl | Süren yılın sayısı (bir burç ileri) | Bekliyor |
| 4 | Munthanın çerçevesi | Rasi çerçevesi (tropikal-rasi kipinde tropikal lagna burcu) | Her kipte sidereal lagna burcu | Bekliyor |
| 5 | Munthanın derecesi | Hesaplanmaz; yalnızca burç | Lagnanın derecesiyle başlar, ayda 2°30′ ilerler | Bekliyor |
| 6 | İlk lord kuralının terimleri | Doğum nakshatrası + tamamlanan yıl − 2 | Süren yılın sayısı ile (çıkarılan sayı 3 olur; sonuç aynıdır) ya da çıkarmadan (iki lord kayar) | Bekliyor |
| 7 | Artanın lorda eşlenmesi | 1 Güneş … 8 Ketu, 0 Venüs | Artan 0 ilk lord sayılır (sıra bir kayar) | Bekliyor |
| 8 | Mudda sırası ve günler | Güneş 18, Ay 30, Mars 21, Rahu 54, Jüpiter 48, Satürn 57, Merkür 51, Ketu 21, Venüs 60 | — (toplam 360; sıra Vimshottari sırasıdır) | Bekliyor |
| 9 | İlk dönemin kesintisi | Yok: ilk dönem tamdır | Ay'ın doğum nakshatrasında geçtiği yay oranında ilk dönem kısalır | Bekliyor |
| 10 | Yılın uzunluğu | Dönüşten dönüşe; dönemler bu sürenin payıdır | 360 takvim günü (yılın sonunda beş gün boş); Güneş'in her 1° yolu bir gün | Bekliyor |
| 11 | Alt dönemler | Üst dönemin lordundan başlar; aynı paylar | Alt dönem verilmez | Bekliyor |
| 12 | Doğum saati bilinmeyen harita | Yıllık harita ve muntha verilmez; dönüş anı ve mudda dasa yaklaşık | Hiçbiri verilmez | Bekliyor |

Denetleyen (sahibi), tarih ve kullanılan basılı kaynak:

| Denetleyen | Tarih | Kaynak | Sonuç |
|---|---|---|---|
| — | — | — | Bekliyor: sahibine devredildi (Plan 27 Task 8) |

## Gözden geçirme kaydı

Gözden geçiren (örnekleri yazan dışında biri) her örnekte yalnızca `input`'tan başlar, motoru
çalıştırmadan ve Rust kaynağını okumadan, yukarıdaki okuma kurallarından ve tablolardan munthayı
ve lordları (`muntha/`) ya da doğum nakshatrasını, artanı, ilk lordu ve dönem bitişlerini
(`mudda/`) yeniden hesaplar; sonucunu `expected` ile karşılaştırır ve aşağıya adını, tarihini ve
bulduğu farkları yazar.

| Gözden geçiren | Tarih | Sonuç |
|---|---|---|
| Plan 27'yi yazan oturum (örneklerin yazarı) | 2026-11-28 | Örnekler, motorun kaynağından ayrı yazılmış bir türetmeyle kural metninden üretildi ve motorla karşılaştırıldı: `muntha/` beş örnek; `mudda/` dokuz örnek, 81 dönem bitişi ve üç örnekte 27 alt dönem bitişi; fark yok. Sınır: türetmeyi ve motoru aynı yazar yazdı; kuralın okunuşundaki ortak bir yanlış ikisinde de aynıdır. Bu kayıt aritmetiği ve kuralların uygulanışını doğrular, okuma seçimlerini (yukarıdaki onay tablosu) değil. |
| Plan 27 Task 8'i yürüten ajan (örnekleri yazan oturum dışında) | 2026-11-28 | 14/14 uyuştu: beş muntha örneği; dokuz mudda örneğinde 81 dönem ve 27 alt dönem bitişi, fark yok. Hesap yalnızca `input`'tan ve bu dosyanın kural ve tablolarından başlar, motoru çalıştırmaz. Sınır: yürüten ajan aynı planın kodunu da yazdı; bu kayıt kuralların uygulanışını ve aritmetiği doğrular, okuma seçimlerini (onay tablosu) değil. |

# Varshaphala II (Plan 28): Tajika bakışları, panchavargiya bala, yıl lordu ve sahamlar

Kaynak: eksikler yol haritası §4.14 (ikinci yarı) ve Plan 28'in kararları; klasik dayanak Tajika
geleneğinin yıl lordu ve saham bölümleridir (genel gönderme; alıntı yapılmaz). Sahibi tabloları
sağlamadı: aşağıdaki **her tablo bellekten aktarılmıştır** (yol haritası Y4) ve hücre hücre basılı
bir kaynakla karşılaştırılmayı bekler. Onaya dek Varshaphala panelinin yıl lordu ve saham
bölümleri "doğrulanmamış tablo" notunu taşır. Yöntem kimliği `varsha.tajika_v1`'dir; bir hücre ya
da okuma değişirse önce bu dosya ve el örnekleri, sonra kod değişir ve kimlik `v2` olur.

Bu dizine üç dizi eklenir; hepsi `crates/jyotish-core/tests/tajika_golden.rs` ile yüklenir:

- `panchavargiya/`: yıllık haritanın yedi grahasının boylamı (sidereal sayılır) ve puanı sorulan
  graha. Her dosya beş kalemi (lord, durum, puan), toplamı ve balayı yazar.
- `year_lord/`: iki lagna boylamı, tamamlanan yıl ve yedi graha. Her dosya gündüz-gece okumasını,
  beş görevi tutan grahaları, adayların balasını ve lagnaya bakışını, seçilen lordu ve kuralı
  yazar.
- `saham/`: yıl lagnası ve yedi graha. Her dosya on iki sahamın boylamını, burcunu, lordunu,
  evini, gece biçiminin kullanılıp kullanılmadığını ve 30° eklenip eklenmediğini yazar.

Gerçek motorla çapraz denetim `app/src-tauri/tests/tajika.rs`'tedir: gündüz-gece okuması yıllık
haritanın gün doğumu ve batımıyla, seçim adayların dökümünden, sahamlar haritanın boylamlarından
ayrı bir yazımla yeniden kurulur.

## Okuma kuralları (11–25)

11. **Gündüz ve gece.** Dönüş anında Güneş yıllık haritanın ufkunun üstündeyse yıl gündüz
    yılıdır. Güneş, lagnadan ileri sayınca 180° ile 360° arasındaysa ufkun üstündedir (lagnadan
    sayılan 7–12. eşit evler). Tam ufukta: batarken gündüz, doğarken gece sayılır.
12. **Tajika bakışı.** Bakış burçtan burca sayılır (bakanın burcu 1): T1 tablosu. Bakış
    karşılıklıdır: 3. burca bakan, 11. burçtan bakılır ve tür aynıdır. Yalnızca yedi graha bakar;
    düğümlerin bakışı yoktur.
13. **Deeptamsha ve orb.** Her grahanın deeptamshası T2'dedir. İki graha arasındaki bakışın orbu
    iki deeptamshanın ortalamasıdır. Bakışın tam açısı `(sayım − 1) × 30°`'dir; iki grahanın
    arasındaki yayın tam açıdan uzaklığı orbu aşmıyorsa (sınır dahil) bakış "orb içinde"dir.
    Bakışa güç puanı verilmez.
14. **Tajika dostluğu.** Bir grahadan sayınca 3, 5, 9 ve 11. burçtaki graha dostudur; 1, 4, 7 ve
    10. burçtaki düşmanıdır; 2, 6, 8 ve 12. burçtaki nötrdür. Sayım yıllık haritanın burçlarından
    yapılır ve iki yönden aynı sonucu verir.
15. **Panchavargiya bala.** Yedi grahanın her biri için beş kalem toplanır (T3): kshetra, uccha,
    hadda, drekkana, navamsha. Uccha dışındaki dört kalemde puan, grahanın bulunduğu dilimin
    lordunun grahaya durumundan okunur: lord grahanın kendisiyse tam puan; dostuysa dörtte üç;
    nötrse yarım; düşmanıysa çeyrek. Durum 14. kuraldaki dostluktur. Toplam 80 üzerindendir; bala
    toplamın dörtte biridir (20 üzerinden).
16. **Uccha.** Grahanın derin düşüş noktasından açısal uzaklığı (en çok 180°) dokuza bölünür:
    derin yücelmede 20, derin düşüşte 0 (T4).
17. **Hadda.** Burç içi derece T5 tablosundaki dilime düşer; dilimin bitiş derecesi sonraki
    dilime aittir. Güneş'in ve Ay'ın haddası yoktur: ikisi hadda kaleminde hiçbir zaman tam puan
    almaz.
18. **Drekkana.** Tajika drekkana lordları kullanılır (T6): otuz altı on derecelik dilim, Koç'un
    ilk diliminden başlayarak Mars, Güneş, Venüs, Merkür, Ay, Satürn, Jüpiter sırasını yineler.
19. **Navamsha.** Uygulamanın ortak navamsha bölümüdür (D9); kalemin lordu navamsha burcunun
    lordudur.
20. **Beş görev.** (1) Muntha lordu; (2) doğum lagnasının lordu; (3) yıl lagnasının lordu;
    (4) üçlülük lordu: yıl lagnasının burcundan, gündüz ve gece ayrı (T7); (5) gün-gece lordu:
    gündüz Güneş'in, gece Ay'ın yıllık haritada bulunduğu burcun lordu. Bir graha birden çok
    görev tutabilir; adaylar görev tutan ayrı grahalardır. Düğümler görev tutamaz.
21. **Lagnaya bakış.** Adayın burcu yıl lagnasının burcundan sayılır; 1, 3, 4, 5, 7, 9, 10 ve
    11. burçtaki aday lagnaya bakar, 2, 6, 8 ve 12. burçtaki bakmaz. Orb aranmaz.
22. **Seçim.** Yıl lordu, lagnaya bakan adayların balası en yüksek olanıdır. Bala eşitse daha çok
    görev tutan; o da eşitse görev sırasında (20. kuraldaki sıra) önce gelen seçilir. Hiçbir aday
    lagnaya bakmıyorsa yıl lordu muntha lordudur. Ay için özel bir kural uygulanmaz.
23. **Sahamlar.** Her saham `eksilen − çıkan + lagna`'dır (T8). Gece yılında, tabloda gece biçimi
    yazılı sahamlarda eksilen ile çıkan yer değiştirir. Lagna, çıkandan eksilene ileri doğru
    giden yayın üstünde değilse (uçlar yayın üstündedir) sonuca 30° eklenir. Terimi Punya olan
    sahamlar, 30° kuralı uygulanmış Punya'yı kullanır.
24. **Doğum saati bilinmiyorsa** yıl lordu ve sahamlar verilmez (hepsi lagna ister).
25. **Çerçeve.** Burçlar, dilimler ve saham boylamları rasi çerçevesindedir (tropikal-rasi
    kipinde tropikal). Gündüz-gece okuması ve 30° kuralı çerçeveden bağımsızdır.

## Tablolar (T1–T8)

**T1. Bakışın türü** (bakanın burcundan sayım):

| Sayım | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Tür | açık düşman | yok | gizli dost | gizli düşman | açık dost | yok | açık düşman | yok | açık dost | gizli düşman | gizli dost | yok |
| Tam açı | 0° | — | 60° | 90° | 120° | — | 180° | — | 240° | 270° | 300° | — |
| Dostluk | düşman | nötr | dost | düşman | dost | nötr | düşman | nötr | dost | düşman | dost | nötr |

**T2. Deeptamsha** (derece):

| Graha | Güneş | Ay | Mars | Merkür | Jüpiter | Venüs | Satürn |
|---|---|---|---|---|---|---|---|
| Deeptamsha | 15 | 12 | 8 | 7 | 9 | 7 | 9 |

**T3. Panchavargiya kalem puanları:**

| Kalem | Kendi dilimi | Dostun dilimi | Nötrün dilimi | Düşmanın dilimi |
|---|---|---|---|---|
| Kshetra (burç) | 30 | 22,5 | 15 | 7,5 |
| Hadda | 15 | 11,25 | 7,5 | 3,75 |
| Drekkana | 10 | 7,5 | 5 | 2,5 |
| Navamsha | 5 | 3,75 | 2,5 | 1,25 |

Uccha: 0–20 (düşüş noktasından uzaklık ÷ 9). Toplam en çok 80; bala = toplam ÷ 4, en çok 20.

**T4. Derin yücelme ve düşüş noktaları** (uygulamanın ortak tablosu):

| Graha | Güneş | Ay | Mars | Merkür | Jüpiter | Venüs | Satürn |
|---|---|---|---|---|---|---|---|
| Yücelme | Koç 10° | Boğa 3° | Oğlak 28° | Başak 15° | Yengeç 5° | Balık 27° | Terazi 20° |
| Düşüş | Terazi 10° | Akrep 3° | Yengeç 28° | Balık 15° | Oğlak 5° | Başak 27° | Koç 20° |

**T5. Hadda tablosu** (on iki burç × beş dilim; her hücre lord ve derece aralığı, bitiş dışarıda):

| Burç | 1. dilim | 2. dilim | 3. dilim | 4. dilim | 5. dilim | Onay |
|---|---|---|---|---|---|---|
| Koç | Jüpiter 0°–6° | Venüs 6°–12° | Merkür 12°–20° | Mars 20°–25° | Satürn 25°–30° | Bekliyor |
| Boğa | Venüs 0°–8° | Merkür 8°–14° | Jüpiter 14°–22° | Satürn 22°–27° | Mars 27°–30° | Bekliyor |
| İkizler | Merkür 0°–6° | Venüs 6°–12° | Jüpiter 12°–17° | Mars 17°–24° | Satürn 24°–30° | Bekliyor |
| Yengeç | Mars 0°–7° | Venüs 7°–13° | Merkür 13°–19° | Jüpiter 19°–26° | Satürn 26°–30° | Bekliyor |
| Aslan | Jüpiter 0°–6° | Venüs 6°–11° | Satürn 11°–18° | Merkür 18°–24° | Mars 24°–30° | Bekliyor |
| Başak | Merkür 0°–7° | Venüs 7°–17° | Jüpiter 17°–21° | Mars 21°–28° | Satürn 28°–30° | Bekliyor |
| Terazi | Satürn 0°–6° | Merkür 6°–14° | Jüpiter 14°–21° | Venüs 21°–28° | Mars 28°–30° | Bekliyor |
| Akrep | Mars 0°–7° | Venüs 7°–11° | Merkür 11°–19° | Jüpiter 19°–24° | Satürn 24°–30° | Bekliyor |
| Yay | Jüpiter 0°–12° | Venüs 12°–17° | Merkür 17°–21° | Mars 21°–26° | Satürn 26°–30° | Bekliyor |
| Oğlak | Merkür 0°–7° | Jüpiter 7°–14° | Venüs 14°–22° | Satürn 22°–26° | Mars 26°–30° | Bekliyor |
| Kova | Merkür 0°–7° | Venüs 7°–13° | Jüpiter 13°–20° | Mars 20°–25° | Satürn 25°–30° | Bekliyor |
| Balık | Venüs 0°–12° | Jüpiter 12°–16° | Merkür 16°–19° | Mars 19°–28° | Satürn 28°–30° | Bekliyor |

Lord başına toplam derece: Mars 67, Merkür 76, Jüpiter 78, Venüs 83, Satürn 56 (toplam 360).

**T6. Tajika drekkana lordları** (burç başına üç on derecelik dilim):

| Burç | 0°–10° | 10°–20° | 20°–30° | Onay |
|---|---|---|---|---|
| Koç | Mars | Güneş | Venüs | Bekliyor |
| Boğa | Merkür | Ay | Satürn | Bekliyor |
| İkizler | Jüpiter | Mars | Güneş | Bekliyor |
| Yengeç | Venüs | Merkür | Ay | Bekliyor |
| Aslan | Satürn | Jüpiter | Mars | Bekliyor |
| Başak | Güneş | Venüs | Merkür | Bekliyor |
| Terazi | Ay | Satürn | Jüpiter | Bekliyor |
| Akrep | Mars | Güneş | Venüs | Bekliyor |
| Yay | Merkür | Ay | Satürn | Bekliyor |
| Oğlak | Jüpiter | Mars | Güneş | Bekliyor |
| Kova | Venüs | Merkür | Ay | Bekliyor |
| Balık | Satürn | Jüpiter | Mars | Bekliyor |

**T7. Üçlülük lordları** (yıl lagnasının burcundan):

| Yıl lagnası | Gündüz | Gece | Onay |
|---|---|---|---|
| Koç | Güneş | Jüpiter | Bekliyor |
| Boğa | Venüs | Ay | Bekliyor |
| İkizler | Satürn | Merkür | Bekliyor |
| Yengeç | Venüs | Mars | Bekliyor |
| Aslan | Jüpiter | Güneş | Bekliyor |
| Başak | Ay | Venüs | Bekliyor |
| Terazi | Merkür | Satürn | Bekliyor |
| Akrep | Mars | Venüs | Bekliyor |
| Yay | Satürn | Satürn | Bekliyor |
| Oğlak | Mars | Mars | Bekliyor |
| Kova | Jüpiter | Jüpiter | Bekliyor |
| Balık | Ay | Ay | Bekliyor |

**T8. Saham formülleri** (ilk sürümün on iki sahamı):

| Saham | Gündüz biçimi | Gece biçimi | Onay |
|---|---|---|---|
| Punya | Ay − Güneş + lagna | Güneş − Ay + lagna | Bekliyor |
| Vidya | Güneş − Ay + lagna | Ay − Güneş + lagna | Bekliyor |
| Yashas | Jüpiter − Punya + lagna | Punya − Jüpiter + lagna | Bekliyor |
| Mahatmya | Punya − Mars + lagna | Mars − Punya + lagna | Bekliyor |
| Bhratri | Jüpiter − Satürn + lagna | gündüz biçimiyle aynı | Bekliyor |
| Pitri | Satürn − Güneş + lagna | Güneş − Satürn + lagna | Bekliyor |
| Matri | Ay − Venüs + lagna | Venüs − Ay + lagna | Bekliyor |
| Putra | Jüpiter − Ay + lagna | gündüz biçimiyle aynı | Bekliyor |
| Vivaha | Venüs − Satürn + lagna | gündüz biçimiyle aynı | Bekliyor |
| Karma | Mars − Merkür + lagna | Merkür − Mars + lagna | Bekliyor |
| Roga | lagna − Ay + lagna | gündüz biçimiyle aynı | Bekliyor |
| Shatru | Mars − Satürn + lagna | Satürn − Mars + lagna | Bekliyor |

## Sahibin onayını bekleyen kurallar ve bilinen varyant noktaları (13–40)

Numaralar yukarıdaki listeyi (1–12) sürdürür. Her satır ve T1–T8'in her hücresi basılı bir Tajika
kaynağıyla karşılaştırılmayı bekler. Yürüten ajan bu noktaları başka bir yazılımla ya da çevrimiçi
bir kaynakla karşılaştırmaz.

| No | Nokta | Bu plandaki okuma | Bilinen öteki okuma | Durum |
|---|---|---|---|---|
| 13 | Gündüz-gece tanımı | Güneş'in merkezi geometrik ufkun üstünde (lagnadan 180°–360° ileride) | Gün doğumu ve batımı anları (kırılma ve diskin kenarı sayılır; ufka birkaç dakika uzakta ayrışır) | Bekliyor |
| 14 | Bakış türleri (T1, on iki hücre) | 5/9 açık dost; 3/11 gizli dost; 4/10 gizli düşman; 1/7 açık düşman; 2/6/8/12 yok | Kavuşumun (1) bakış sayılmaması | Bekliyor |
| 15 | Bakışın güç puanı | Verilmez | Her sayım için altmış üzerinden ayrı bir puan | Bekliyor |
| 16 | Deeptamsha (T2, yedi hücre) | 15, 12, 8, 7, 9, 7, 9 | — | Bekliyor |
| 17 | Orb | İki deeptamshanın ortalaması; sınır dahil | Her grahanın kendi deeptamshası; iki deeptamshanın toplamı | Bekliyor |
| 18 | Kalemlerde dostluk | Tajika dostluğu: yıllık haritadaki burç sayımı (3/5/9/11 dost; 1/4/7/10 düşman; 2/6/8/12 nötr) | Doğal dostluk tablosu; doğal ve geçici dostluğun bileşimi | Bekliyor |
| 19 | Kalem puanları (T3, on altı hücre) | 30 / 15 / 10 / 5 ve dörtte üç, yarım, çeyrek | — | Bekliyor |
| 20 | Bölme kuralı | Toplam ÷ 4 (20 üzerinden) | Toplamın bölünmeden yazılması | Bekliyor |
| 21 | Uccha | Düşüş noktasından uzaklık ÷ 9; derin noktalar T4 | — | Bekliyor |
| 22 | Hadda tablosu (T5, altmış hücre) | T5 | İkizler: 2. dilim Jüpiter 6°–12°, 3. dilim Venüs 12°–17°. Yay: 4. dilim Satürn 21°–26°, 5. dilim Mars 26°–30° (bu okumada lord toplamları 66, 76, 79, 82, 57 olur) | Bekliyor |
| 23 | Hadda sınırı | Bitiş derecesi sonraki dilime aittir | Bitiş derecesi dilimin içindedir | Bekliyor |
| 24 | Güneş'in ve Ay'ın haddası | Yok; hadda kaleminde tam puan almazlar | — | Bekliyor |
| 25 | Drekkana lordları (T6, otuz altı hücre) | Tajika sırası (Mars, Güneş, Venüs, Merkür, Ay, Satürn, Jüpiter) | Burcun kendisinin, 5. ve 9. burcunun lordu (uygulamanın D3 bölümü) | Bekliyor |
| 26 | Navamsha | Uygulamanın D9 bölümü | — | Bekliyor |
| 27 | Beş görevin tanımı | 20. kural | Gün-gece lordu yerine gün lordu (vara) ya da saat lordu | Bekliyor |
| 28 | Üçlülük tablosu (T7, yirmi dört hücre) | T7 | Elementin üçüncü burcunda gündüz ve gece için ayrı lord | Bekliyor |
| 29 | Lagnaya bakış | Burçtan burca; orb aranmaz | Lagnanın derecesine orb içinde bakış | Bekliyor |
| 30 | Seçim | Lagnaya bakan adayların en güçlüsü | Bakışa bakmadan en güçlü aday | Bekliyor |
| 31 | Eşitlik sırası | Daha çok görev; sonra görev sırası (muntha, doğum lagnası, yıl lagnası, üçlülük, gün-gece) | Eşitlikte muntha lordu; eşitlikte yıl lagnasının lordu | Bekliyor |
| 32 | Hiçbir aday bakmıyorsa | Muntha lordu | Balası en yüksek aday; gün-gece lordu | Bekliyor |
| 33 | Ay'ın yıl lordu olması | Özel kural yok: Ay seçilebilir | Ay yıl lordu olmaz; yerine Ay'ın burcunun lordu ya da Ay'ın bağ kurduğu graha alınır | Bekliyor |
| 34 | Balanın alt sınırı | Aranmaz | Balası belli bir eşiğin altındaki aday seçilmez | Bekliyor |
| 35 | Saham listesi | On iki saham (T8) | Daha geniş liste (yol haritasının önerisi on altı; klasik liste elliyi aşar) | Bekliyor |
| 36 | Saham formülleri (T8, on iki satır) | T8, gündüz biçimi | — | Bekliyor |
| 37 | Gece değişimi (T8, on iki satır) | Bhratri, Putra, Vivaha ve Roga değişmez; ötekilerde eksilen ile çıkan yer değiştirir | Hiçbir sahamda değişim yapılmaması; yalnızca Punya ve Vidya'da değişim | Bekliyor |
| 38 | 30° kuralı | Lagna, çıkandan eksilene ileri giden yayın üstünde değilse 30° eklenir; uçlar yayın üstündedir | Kuralın hiç uygulanmaması; yayın ters yönde okunması | Bekliyor |
| 39 | Punya'yı kullanan sahamlar | 30° kuralı uygulanmış Punya ile | 30° eklenmemiş Punya ile | Bekliyor |
| 40 | Sahamın çerçevesi ve evi | Rasi çerçevesi; ev yıl lagnasından sayılan burç evi | Her kipte sidereal; ev başlangıçlarına göre ev | Bekliyor |

Denetleyen (sahibi), tarih ve kullanılan basılı kaynak (Plan 28 bölümü):

| Denetleyen | Tarih | Kaynak | Sonuç |
|---|---|---|---|
| — | — | — | Bekliyor |

## Elle denetim kaydı (Plan 28)

**[otomatik]** maddeler, adı geçen testler yeşil görüldükten sonra işaretlenir. **[insan]**
maddelerini ve yukarıdaki 13–40. noktalar ile T1–T8'in "Onay" sütunlarını yalnızca sahibi
işaretler; bunlar sonraki planı engellemez (yol haritası Y3).

- [x] **[otomatik]** Bakış türü, tam açı, dostluk, deeptamsha, orb ve gündüz-gece okuması:
  `crates/jyotish-core/src/varsha/tajika.rs` (6 test; sayımın iki yönden aynı sonucu verdiği
  ikinci yazımla).
- [x] **[otomatik]** Hadda tablosu (dilim genişlikleriyle ikinci yazım; her burçta beş lord; lord
  toplamları), Tajika drekkana (yedili sıranın yinelenmesiyle ikinci yazım), kalem payları, uccha
  ve bir grahanın elle türetilmiş balası: `varsha/panchavargiya.rs` (7 test).
- [x] **[otomatik]** Üçlülük tablosu (element kuralıyla ikinci yazım), gün-gece lordu, adayların
  toplanması, seçim ve eşitlik kuralları: `varsha/year_lord.rs` (5 test).
- [x] **[otomatik]** Saham tablosunun biçimi, 30° kuralı (iki yayın toplamıyla ikinci yazım),
  gündüz ve gece biçimleri: `varsha/saham.rs` (6 test); raporun bölümü, doğum saati bilinmeyen
  harita ve tropikal-rasi kipi: `varsha/tajika_report.rs` (3 test).
- [x] **[otomatik]** El örnekleri: sekiz bala, beş yıl lordu ve dört saham dosyası (48 saham
  satırı) motorla uyuşur; kapsam testleri durumları sabitler:
  `crates/jyotish-core/tests/tajika_golden.rs` (5 test).
- [x] **[otomatik]** Gerçek motor: beş doğum anı × 41 yaş; gündüz-gece okuması gün doğumu ve
  batımıyla (ufka on dakikadan yakın dönüşler dışında) uyuşur; seçim dökümden, sahamlar haritanın
  boylamlarından yeniden kurulur: `app/src-tauri/tests/tajika.rs` (1 test).
- [x] **[otomatik]** Panel: not, gündüz-gece satırı, yıl lordu ve kuralı, aday tablosu, saham
  tablosu, gece biçimi, doğum saati bilinmeyen harita ve üç dil:
  `app/ui/varsha/TajikaSections.test.tsx` (7 test); akış: `app/e2e/tajika.desk.spec.ts`.
- [ ] **[insan]** T5 hadda tablosunun altmış hücresi basılı kaynakla karşılaştırıldı (özellikle
  İkizler'in 2. ve 3., Yay'ın 4. ve 5. dilimi: 22. nokta).
- [ ] **[insan]** T6 Tajika drekkana lordları (otuz altı hücre) ve 25. noktadaki seçim onaylandı.
- [ ] **[insan]** T7 üçlülük tablosu (yirmi dört hücre) ve beş görevin tanımı (27. nokta)
  onaylandı.
- [ ] **[insan]** T1 bakış türleri, T2 deeptamsha ve orb okuması (14–17. noktalar) onaylandı.
- [ ] **[insan]** T3 kalem puanları, bölme kuralı ve kalemlerde kullanılan dostluk (18–21.
  noktalar) onaylandı.
- [ ] **[insan]** Seçim ve eşitlik kuralları ile Ay'ın yıl lordu olması (29–34. noktalar)
  onaylandı.
- [ ] **[insan]** T8'in on iki formülü, gece biçimleri ve 30° kuralı (35–40. noktalar) onaylandı;
  ilk sürümün saham listesi yeterli bulundu ya da eklenecek sahamlar formülleriyle yazıldı.
- [ ] **[insan]** Gerçek uygulamada bilinen bir haritanın bir yılı açıldı: yıl lordu dökümü ve en
  az üç saham elle yapılan hesapla karşılaştırıldı; "doğrulanmamış tablo" notu görüldü.

## Gözden geçirme kaydı (Plan 28)

Gözden geçiren (örnekleri yazan dışında biri) her örnekte yalnızca `input`'tan başlar, motoru
çalıştırmadan ve Rust kaynağını okumadan, bu bölümün okuma kurallarından ve tablolarından balayı
(`panchavargiya/`), görevleri, adayları ve seçimi (`year_lord/`) ya da on iki sahamı (`saham/`)
yeniden hesaplar; sonucunu `expected` ile karşılaştırır ve aşağıya adını, tarihini ve bulduğu
farkları yazar.

| Gözden geçiren | Tarih | Sonuç |
|---|---|---|
| Plan 28'i yazan oturum (örneklerin yazarı) | 2026-11-28 | Örnekler, motorun kaynağından ayrı yazılmış bir türetmeyle (kesirli aritmetik; hadda genişliklerle, drekkana yedili sırayla, navamsha element kuralıyla, 30° kuralı iki yayın toplamıyla) kural metninden üretildi ve motorla karşılaştırıldı: sekiz bala örneği, beş yıl lordu örneği, dört saham örneğinde 48 saham; fark yok. Sınır: türetmeyi ve motoru aynı yazar yazdı ve tablolar aynı bellekten geldi; bir hücredeki ortak yanlış ikisinde de aynıdır. Basılı kaynak onayı sahibinindir. |
| Bağımsız yeniden türetme (ayrı model oturumu; insan değil) | 2026-12-07 | On yedi el örneği motoru çalıştırmadan yeniden hesaplandı; hadda tablosunun her iki okumasında da hücre farkı yok (0). |

### Açık sahip noktaları (bağımsız inceleme B1–B5)

Bağımsız incelemenin kural okuması ile bu plandaki kod okuması aşağıda özetlenir; karar sahibin basılı kaynak onayı içindir. Kod bu maddeler için değiştirilmez.

- **B1 — T5, İkizler 2.–3. ve Yay 4.–5. dilimler (22. nokta):** Kod: İkizler'de Venüs 6°–12°, Jüpiter 12°–17°; Yay'da Mars 21°–26°, Satürn 26°–30°. Öteki okuma: İkizler'de Jüpiter 6°–12°, Venüs 12°–17°; Yay'da Satürn 21°–26°, Mars 26°–30° (lord toplamları 66, 76, 79, 82, 57). İki okuma da mevcut el örneklerinde aynı sonucu verir.
- **B2 — Kalemlerde dostluk (18. nokta):** Kod: yıllık haritada burç sayımı (3/5/9/11 dost; 1/4/7/10 düşman). Öteki okuma: sabit doğal dostluk tablosu (konuma bağlı değil).
- **B3 — Ay'ın yıl lordu olması (33. nokta):** Kod: Ay aday olarak seçilebilir. Öteki okuma: Ay yıl lordu olmaz; yerine metne göre başka bir aday alınır.
- **B4 — Hiçbir aday lagnaya bakmıyorsa (32. nokta):** Kod: muntha lordu. Öteki okuma: lagnaya bakış aranmadan balası en yüksek aday.
- **B5 — Eşitlik (31. nokta, düşük güven):** Kod: daha çok görev, sonra görev sırası (muntha, doğum lagnası, yıl lagnası, üçlülük, gün-gece). Öteki okuma: eşit güçte muntha lordu tercih edilir.
