// Mundane haritanın seçili olayı (yol haritası Plan 30, §4.13): Sankranti ve Olay araması
// panellerindeki "Harita olarak aç" seçimi buraya yazılır, Mundane harita paneli buradan okur.
// Seçim açık haritaya aittir ve yalnızca bellekte durur (Y6: yeni saklanan veri yok): başka
// harita açılınca ya da uygulama yeniden başlayınca boşalır. `null` "olay seçilmedi"dir: panel
// yerin bu yılki Mesha Sankrantisini gösterir ve o anı Rust bulur (C4).
import { useCallback, useSyncExternalStore } from "react";
import type { MundaneEvent } from "../bindings";

let selected: { chartId: number; event: MundaneEvent } | null = null;
const listeners = new Set<() => void>();

function subscribe(listener: () => void): () => void {
  listeners.add(listener);
  return () => listeners.delete(listener);
}

function write(next: { chartId: number; event: MundaneEvent } | null): void {
  selected = next;
  for (const listener of listeners) listener();
}

export interface MundaneSelection {
  /** Seçili olay; `null` ise yerin bu yılki Mesha Sankrantisi. */
  event: MundaneEvent | null;
  /** Anı olmayan olay yok sayılır; `null` seçimi boşaltır. */
  setEvent(event: MundaneEvent | null): void;
}

/** `chartId` haritasının seçili olayı; seçim başka bir haritaya aitse boş. */
export function useMundaneEvent(chartId: number): MundaneSelection {
  const event = useSyncExternalStore(subscribe, () => (selected !== null && selected.chartId === chartId ? selected.event : null));
  const setEvent = useCallback(
    (next: MundaneEvent | null) => {
      if (next === null) write(null);
      else if (next.jd_ut !== null && Number.isFinite(next.jd_ut)) write({ chartId, event: next });
    },
    [chartId],
  );
  return { event, setEvent };
}

/** Testler için: seçimi unutur. */
export function resetMundaneEvent(): void {
  write(null);
}
