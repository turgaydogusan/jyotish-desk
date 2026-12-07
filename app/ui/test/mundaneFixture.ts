// Mundane harita fikstürü (`ui_fixture.rs` üretir). Ayrı dosyadır: `delhi.json` ve `fixture.ts`
// eşzamanlı planlarla paylaşılır.
import type { HomePlace, MundaneView } from "../bindings";
import raw from "./fixtures/mundane.json?raw";

export interface MundaneFixture {
  /** `default` haritasının yeri: Delhi, `Asia/Kolkata`. */
  place: HomePlace;
  /** `mundane_chart(null, place, varsayılan ayarlar)`: 2026'nın Mesha Sankrantisi (14 Nisan). */
  default: MundaneView;
  /** `eclipse` haritasının yeri: Dallas, `America/Chicago`. */
  place_eclipse: HomePlace;
  /** 8 Nisan 2024 tam güneş tutulmasının en büyük evresi, Dallas'ta. */
  eclipse: MundaneView;
}

const FIXTURE = JSON.parse(raw) as MundaneFixture;

/** Her çağrıda derin kopya: testler sonucu değiştirebilir. */
export function mundaneFixture(): MundaneFixture {
  return structuredClone(FIXTURE);
}
