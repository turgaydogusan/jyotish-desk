// Mundane haritayı (`mundane_chart`) isteyen kanca (yol haritası Plan 30, §4.13). Harita
// saklanmaz ve arayüzde hesap yoktur (K1, C4); panel açıkken istenir. `event === null` yerin
// bu yılki Mesha Sankrantisidir: "bu yıl" Rust'ta okunur. Yeni bir olay ya da yer okunurken
// aynı panelin son haritası gösterilmeyi sürdürür. Yer kişisel veridir: anahtar ve girdiler
// loglanmaz.
import { api } from "../api";
import type { HomePlace, MundaneEvent, MundaneView, OpenedClient } from "../bindings";
import { muhurtaPlace } from "./muhurta";
import { useLastData, useModule, type ModuleState } from "./useModule";

export interface MundaneState extends ModuleState<MundaneView> {
  /** Gösterilecek harita: yeni yanıt gelene dek bir önceki. */
  shown: MundaneView | null;
}

/** `place === null`: yer seçilmemiş, komut çağrılmaz. `scope` panelin kimliğidir. */
export function useMundaneChart(opened: OpenedClient, place: HomePlace | null, event: MundaneEvent | null, scope: string): MundaneState {
  const settings = opened.chart.meta.settings;
  const key = place !== null ? JSON.stringify([opened.chart_record.id, muhurtaPlace(place), event, settings]) : null;
  const state = useModule(key, () => api.mundaneChart(event, muhurtaPlace(place as HomePlace), settings));
  const shown = useLastData(state, key === null ? null : `${opened.chart_record.id}:${scope}`);
  return { ...state, shown };
}
