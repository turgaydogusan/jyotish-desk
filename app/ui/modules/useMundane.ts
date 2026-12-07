// Mundane haritayı (`mundane_chart`) isteyen kanca (yol haritası Plan 30, §4.13). Harita
// kendiliğinden saklanmaz ve arayüzde hesap yoktur (K1, C4); panel açıkken istenir. `event === null` yerin
// bu yılki Mesha Sankrantisidir: "bu yıl" Rust'ta okunur. Yeni bir olay ya da yer okunurken
// aynı panelin son haritası gösterilmeyi sürdürür. Yer kişisel veridir: anahtar ve girdiler
// loglanmaz.
import { api, type Result } from "../api";
import type { HomePlace, MundaneEvent, MundaneView, OpenedClient } from "../bindings";
import { muhurtaPlace } from "./muhurta";
import { useLastData, useModule, type ModuleState } from "./useModule";

interface MundaneSnapshot {
  view: MundaneView;
  place: HomePlace;
}

export interface MundaneState extends ModuleState<MundaneSnapshot> {
  /** Gösterilecek harita: yeni yanıt gelene dek bir önceki. */
  shown: MundaneSnapshot | null;
}

/** `place === null`: yer seçilmemiş, komut çağrılmaz. `scope` panelin kimliğidir. */
export function useMundaneChart(opened: OpenedClient, place: HomePlace | null, event: MundaneEvent | null, scope: string): MundaneState {
  const settings = opened.chart.meta.settings;
  const key = place !== null ? JSON.stringify([opened.chart_record.uuid, place, event, settings]) : null;
  const state = useModule(key, async (): Promise<Result<MundaneSnapshot>> => {
    const at = place as HomePlace; // The request only runs when key is non-null.
    const result = await api.mundaneChart(event, muhurtaPlace(at), settings);
    return result.status === "ok" ? { status: "ok", data: { view: result.data, place: at } } : result;
  });
  const shown = useLastData(state, key === null ? null : `${opened.chart_record.uuid}:${scope}`);
  return { ...state, shown };
}
