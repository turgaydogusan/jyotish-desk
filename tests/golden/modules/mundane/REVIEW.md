# Mundane haritalar: okuma kuralları, sahibin kararları ve gözden geçirme kaydı

Kaynak: yol haritası (`docs/superpowers/specs/2026-11-27-eksikler-yol-haritasi.md`) §4.13,
§5 (Plan 30) ve Y3–Y6; olay kaynakları §4.8 (Sankranti) ve §4.12 (tutulmalar). Bu dizinde
yalnızca gözden geçirme kaydı vardır; JSON örneği yoktur ve testler bu dizini yüklemez.
Bellekten yazılmış klasik tablo yoktur; arayüzde “doğrulanmamış tablo” işareti gerekmez.

Hesap ve kayıt komutları `app/src-tauri/src/mundane_commands.rs` içindedir; mevcut harita
hesabını ve `crates/store/src/charts.rs` içindeki olay haritası kayıt yolunu kullanır. Seçici
ile olay durumu `app/ui/mundane/{OpenAsChart.tsx,store.ts}`, istek yönetimi
`app/ui/modules/useMundane.ts`, gösterim `app/ui/panels/MundanePanel.tsx`, ortak yer seçimi
`app/ui/panels/MuhurtaPlace.tsx` içindedir. Gerçek motor ve bellek içi kayıt testleri
`app/src-tauri/tests/mundane.rs` dosyasındadır; arayüz, tarayıcı ve görsel denetimler aşağıdadır.

## Okuma kuralları ve sınırlar

1. **Olayın seçimi.** “Harita olarak aç” seçicisi Sankranti listesinden Güneş girişlerini,
   Olay aramasından yeni ayı, dolunayı ve Güneş/Ay tutulmasını alır. Seçilen satırın anı
   yeniden aranmaz; tutulmada bu an küresel en büyük evredir, yerel en büyük evre değildir.
   Tutulmanın seçicideki tarih ve dakikası satırla aynıdır; ikisi de arama yerinin saatini gösterir.
   Seçim oturumluktur ve açık haritanın UUID'sine bağlıdır; aynı sayısal kimlikle açılan
   başka bir haritaya geçmez. Olay seçilmezse Rust, seçilen yerin takvim yılına ait Mesha
   Sankrantisi'ni (Güneş'in sidereal Koç'a girişi) bulur; bu an tropikal-rasi kipinde
   de sidereal giriş anıdır.
2. **Yer ve çerçeve.** Varsayılan **bulunulan yer**dir; **açık haritanın doğum yeri** ve
   **atlastan seçilen özel yer** de kullanılabilir. Gerekli yer henüz belirlenmemişse hesap
   istenmez. Olay anı sabit kalır; seçilen yer lagna ve yerel saati belirler. Var olan
   harita hesabı açık haritanın hesap ayarlarıyla çalışır. Panel D1 çizimini, konum
   tablosunu ve seçilen yerin duvar saatini dakika düzeyinde gösterir.
3. **Kaydetme.** Hesap kendiliğinden kayıt oluşturmaz. Açıkça kaydedildiğinde gösterilen
   olay anı, yer ve hesap ayarlarıyla aynı danışana bir `ChartKind::Event` eklenir; açık
   harita değiştirilmez ve şema değişmez. Kayıt anı dakika göstergesine yuvarlanmaz;
   yaz saati örtüşmesinde doğru saat dilimi farkı korunur. Yeni bir hesap beklerken
   ekranda görünen önceki harita kaydedilemez. Önizleme ve kayıt durumu kaynak UUID'sine
   bağlıdır. Kaynak haritanın sayısal kimliği ve UUID'si kayıt kilidi altında doğrulanır;
   aynı kimliğe gelen farklı bir harita eski isteğin danışanını değiştiremez. Aynı olayın
   kayıt kimliği kırpılmış etiket, kanonik doğum/yeri/anı, olay haritası türü ve güncel
   hesap ayarlarından oluşur; ilk eşleşen olay haritası değiştirilmeden döner. Etiket,
   ayarlar, yer veya JD değişirse ayrı harita oluşur. Silinen kayıt yeniden kaydedildiğinde
   yeni bir harita oluşur; aynı doğum bilgisine sahip natal harita hiçbir zaman yeniden
   kullanılmaz.
4. **Kapsam.** Ülke ve başkent listesi, kuruluş haritası, mundane yorum kuralı ve siyasi
   veri yoktur. Yeri kullanıcı seçer; harita bir hüküm ya da öngörü değildir.

## Denetim maddeleri

Otomatik denetim, sahibin varsayılan yer seçimini veya gerçek uygulama denetimini onaylamaz.

- [x] **[otomatik]** Varsayılan Koç girişi Sankranti satırıyla aynı andadır; olay aramasındaki
  tutulma, yeni ay ve dolunay kendi anlarında açılır. Aynı tutulmanın yeri değişince örnekte
  lagna değişir; geçersiz girdi hatası yalnızca alan adını taşır.
  (`app/src-tauri/tests/mundane.rs`: `mundane_charts_open_at_the_event_moment`)
- [x] **[otomatik]** Bellek içi kayıt olay türündedir; anı, yeri ve ayarları korur, açık kaydı
  değiştirmez. Yaz saati örtüşmesi ve kesirli yerel ortalama saat anı değiştirmez; geçersiz
  ayarlar yeni kayıt bırakmaz. Kaynağın sayısal kimliği başka danışanın haritasına yeniden
  verildiğinde sıradaki eski istek reddedilir. (`app/src-tauri/tests/mundane.rs`:
  `saving_preserves_the_displayed_event_place_and_settings`,
  `a_queued_save_cannot_write_to_a_replacement_charts_client`)
- [x] **[otomatik]** Aynı olay kayıt isteği ilk eşleşen kaydı yeniden kullanır; değişen etiket,
  ayar, yer veya JD ayrı kayıt oluşturur. Silme sonrası kayıt yeniden oluşturulur, aynı
  doğum bilgisine sahip natal kayıt kullanılmaz ve yaz saati örtüşmesindeki yineleme tek
  olay haritası bırakır. (`app/src-tauri/tests/mundane.rs`:
  `repeated_event_save_reuses_the_record_and_distinguishes_changed_inputs`,
  `a_deleted_event_save_is_created_again`,
  `a_natal_chart_with_identical_birth_is_not_reused`,
  `repeated_chicago_overlap_save_leaves_one_event_chart`)
- [x] **[otomatik]** Olay araması yeni ayı, dolunayı ve tutulmayı; Sankranti listesi on iki
  girişi seçicide sunar. Seçilen olay açık haritanın oturum durumuna yazılır ve panel bir
  kez eklenir. (`app/ui/panels/OpenAsChartRows.test.tsx`:
  `the event search offers its new moons, full moons and eclipses as charts`,
  `the Sankranti list offers its twelve ingresses as charts`,
  `%s does not offer a previous chart's rows after source ID reuse`;
  `app/ui/mundane/OpenAsChart.test.tsx`: `the chosen event is written to the store of the open chart and the panel is added once`)
- [x] **[otomatik]** Tutulmanın kesirli yerel ortalama saatle bulunan dakikası seçicide
  satırla aynı yazılır; yerel görünürlük bilinmese de gösterilir.
  (`app/ui/panels/EventSearchEclipses.test.tsx`: `the row, transit button and chart chooser use the exact global minute (%s)`)
- [x] **[otomatik]** Bulunulan yer varsayılandır; yer yokken hesap istenmez, yeni istek
  beklerken önceki harita kalır ve eski yanıt düşer. Panel metinleri üç dilde vardır.
  (`app/ui/panels/MundanePanel.test.tsx`: `the place choice and the chart style are panel settings; the home place is the default`,
  `without a place nothing is asked and the panel says how to pick one`,
  `while another event is read the last chart stays; a late answer for an earlier event is dropped`,
  `the panel is in the catalog and its texts exist in the three languages`)
- [x] **[otomatik]** Sayısal kaynak kimliği yeniden kullanılırsa seçili olay, önizleme
  ve süren kayıt durumu yeni haritaya geçmez. (`app/ui/panels/MundanePanel.test.tsx`:
  `the selected event belongs to the source UUID even when the numeric chart ID is reused`,
  `a replacement source with identical preview inputs waits for its own preview`,
  `a queued save on the old source does not lock the replacement source's save action`)
- [x] **[otomatik]** Kayıt hatasından sonra aynı harita yeniden denenebilir, yeni yer
  hesaplanırken eski harita kaydedilemez; aynı sayısal kimlik yeniden kullanılsa bile
  UUID'si farklı olan kayıt, silinen haritanın yeniden kaydını engellemez.
  (`app/ui/panels/MundanePanel.test.tsx`: `a failed save leaves the chart in place and the save action can retry without duplicating writes`,
  `the old chart cannot be saved while a new place is computing, and its status does not carry over`,
  `a reused chart ID protects its new snapshot but not the deleted one`)
- [x] **[otomatik]** Taklit IPC ile tutulma haritası açılır, atlastan özel yer seçilir, olay
  haritası kaydedilir ve açık harita değişmeden komut paletinde bulunur.
  (`app/e2e/mundane.desk.spec.ts`: `opens an eclipse as a mundane chart, picks a custom place, and saves the event chart`)
- [x] **[otomatik]** Tarayıcıda açık temalı panelin olay ayrıntıları, D1 çizimi, konum tablosu
  ve kayıt düğmesi mevcut ekran görüntüsüyle eşleşir.
  (`app/e2e/mundane.visual.spec.ts`: `mundane chart with the event details, chart, positions and save action`)
- [ ] **[insan]** Sahibi varsayılanın bulunulan yer olmasını, doğum yeri ve özel yerin seçim
  olarak kalmasını onaylar veya istediği değişikliği kayda yazar.
- [ ] **[insan]** Sahibi gerçek uygulamada açık/koyu temada ve dar/geniş panelde olay adı,
  yerel tarih/saat, yer, çizim ve konum tablosunun okunurluğunu ve görünümünü inceler.
- [ ] **[insan]** Sahibi gerçek uygulamada klavyeyle olay seçiciyi, atlas aramasını, paneli
  açmayı ve kaydetmeyi dener; odağın geçişlerde kaybolmadığını denetler.
- [ ] **[insan]** Sahibi gerçek uygulamada VoiceOver ile yer ve olay seçimlerinin, çizim ve
  tablonun, kayıt durumu ve hata iletilerinin bağlamıyla duyurulduğunu denetler.
- [ ] **[insan]** Sahibi gerçek uygulamada bir deneme danışanında olay haritasını kaydedip
  yeniden açar; doğru yer, saat ve hesap ayarlarının korunduğunu denetler.
- [ ] **[insan]** Sahibi gerçek uygulamada aynı olayı iki kez kaydedip tek olay haritası
  oluştuğunu denetler.

## Gözden geçirme kaydı

| Tarih | Gözden geçiren | Kapsam | Sonuç |
|---|---|---|---|
| | Sahibi | Varsayılan yer ve doğum/özel yer seçenekleri | |
| | Sahibi | Gerçek uygulama: okunurluk, görünüm, klavye, ekran okuyucu, deneme kaydı ve aynı olayı iki kez kaydedince tek harita | |
