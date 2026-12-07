// Sarvatobhadra fikstürü (app/src-tauri/tests/sarvatobhadra.rs üretir): Delhi 2000-01-01
// haritasının `compute_sarvatobhadra` dönüşü, geçişsiz ve 2026-11-24T00:00:00Z anıyla.
// Ayrı dosyadır: `delhi.json` ve `fixture.ts` eşzamanlı planlarla paylaşılır.
import type { ChartInput, Sarvatobhadra } from "../bindings";
import raw from "./fixtures/sarvatobhadra.json?raw";

export interface SarvatobhadraFixture {
  /** Raporun haritası: Delhi 2000-01-01. */
  input: ChartInput;
  /** `with_transit`in geçiş anı (UT Jülyen günü). */
  transit_jd_ut: number;
  /** Geçiş anı verilmeden: dokuz doğum grahası, vedha yok. */
  natal: Sarvatobhadra;
  /** Geçiş anıyla: dokuz geçiş grahası ve yedi grahanın vedhaları. */
  with_transit: Sarvatobhadra;
}

const FIXTURE = JSON.parse(raw) as SarvatobhadraFixture;

/** Her çağrıda derin kopya: testler sonucu değiştirebilir. */
export function sarvatobhadraFixture(): SarvatobhadraFixture {
  return structuredClone(FIXTURE);
}
