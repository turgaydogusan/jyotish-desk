// Tutulma fikstürü (app/src-tauri/tests/eclipses.rs üretir): olay aramasının tutulma satırları
// ve olguları. Ayrı dosyadır: `delhi.json` ve `fixture.ts` eşzamanlı planlarla paylaşılır.
import type { EventSearchView, MuhurtaPlace } from "../bindings";
import raw from "./fixtures/eclipses.json?raw";

export interface EclipseFixture {
  /** `year` aramasının yeri: İstanbul, `Europe/Istanbul`. */
  place: MuhurtaPlace;
  /**
   * 2024'ün yeni ayları, dolunayları ve dört tutulması, İstanbul'dan, açık harita olmadan:
   * 25 Mart yarı gölge ay tutulması (görünmez), 8 Nisan tam güneş tutulması (görünmez),
   * 18 Eylül parçalı ay tutulması (görünür), 2 Ekim halka biçimli güneş tutulması (görünmez).
   */
  year: EventSearchView;
  /** `seen` aramasının yeri: Dallas, `America/Chicago`. */
  place_seen: MuhurtaPlace;
  /**
   * Nisan 2024, Dallas'tan, 8 Nisan 2000 doğumlu bir haritayla: tam güneş tutulması görünür
   * (büyüklük 1'den büyük) ve doğum Güneş'i tutulma noktasına yakındır.
   */
  seen: EventSearchView;
}

const FIXTURE = JSON.parse(raw) as EclipseFixture;

/** Her çağrıda derin kopya: testler sonucu değiştirebilir. */
export function eclipseFixture(): EclipseFixture {
  return structuredClone(FIXTURE);
}
