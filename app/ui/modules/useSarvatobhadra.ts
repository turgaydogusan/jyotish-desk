// Sarvatobhadra chakra kancası (Plan 31): `compute_sarvatobhadra`. Sonuç saklanmaz, panel
// açıkken istenir (K1); arayüzde hesap yoktur (C4). Lagna istemez: doğum saati bilinmiyorsa
// yerleşim yine gelir ve `approximate` işaretlidir.
import { api } from "../api";
import type { OpenedClient, Sarvatobhadra } from "../bindings";
import { chartInput, inputKey } from "./input";
import { useModule, type ModuleState } from "./useModule";

/**
 * `transitJdUt` transit anıdır (`TransitView.snapshot.jd_ut`); `null` ise yalnızca doğum
 * yerleşimi istenir ve vedha olmaz. An değişince rapor yeniden istenir; arayüz an hesabı yapmaz.
 */
export function useSarvatobhadra(opened: OpenedClient | null, transitJdUt: number | null): ModuleState<Sarvatobhadra> {
  return useModule(opened !== null ? JSON.stringify([inputKey(opened), transitJdUt]) : null, () => api.computeSarvatobhadra(chartInput(opened as OpenedClient), transitJdUt));
}
