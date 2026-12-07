# jyotish-desk (kod adı)

Profesyonel astrologlar için açık kaynak Jyotish (Vedik astroloji) masaüstü yazılımı.
Lisans: AGPL-3.0-or-later. Ayrıntılar: `docs/superpowers/specs/`.

## Geliştirme

    cargo test --workspace

Vendor edilmiş Swiss Ephemeris kaynakları ve veri dosyaları depoda commit'lidir;
`crates/ephemeris/vendor/swisseph/swecl.c`, özgün kaynak dosyasının değiştirilmiş bir kopyasıdır.
`./scripts/vendor-swisseph.sh` doğrulanmış kaynakları yeniler ve tutulma araması yamasını
`scripts/patches/swisseph-eclipse-search.patch` dosyasından uygular. CI, yalnızca vendor girdileri değiştiğinde
`scripts/check-vendor-swisseph.sh` betiğini çalıştırır. Yerelde
`bash scripts/check-vendor-swisseph.sh` yenilemeyi geçici bir dizinde çalıştırır, çıktı eşitliğini
ve derlenen simgeyi denetler (ağ gerekir).

### Atlas

`data/atlas/atlas.sqlite` GeoNames `cities1000` dökümünden üretilir ve commit'lidir.
Yeniden üretmek için (ağ gerekir):

```bash
./scripts/fetch-geonames.sh
```

### Uygulama

    cd app
    pnpm install
    pnpm tauri dev      # geliştirme penceresi
    pnpm test           # arayüz testleri

Rust komut imzaları değişince TS bağlamalarını yeniden üretin:

    UPDATE_BINDINGS=1 cargo test -p jyotish-desk --test bindings

`app/ui/bindings.ts` elle düzenlenmez.

## Yayın ve beta

- Yayın akışı ve yalnızca sahibin yapabileceği adımlar (sertifika, notarizasyon anahtarı,
  güncelleme anahtarı, GitHub sırları): `docs/release/RELEASING.md`.
- İmzasız deneme paketi (sır gerekmez):

      sh scripts/release/build.sh unsigned
      sh scripts/release/verify-bundle.sh unsigned

- Kapalı beta katılımcıları için: `docs/beta/beta-guide.md`.
