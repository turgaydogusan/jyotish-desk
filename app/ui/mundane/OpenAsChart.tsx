// "Harita olarak aç" (yol haritası Plan 30, §4.13): bir listenin olaylarından birini seçip
// Mundane harita panelinde açar. Seçici tablonun altında durur: satırlar ve onların tek
// düğmesi (anı transit tarihine götüren) değişmez. Seçim ortak depoya yazılır; panel düzende
// yoksa eklenir ve odak panele taşınır (paletten eklenen panelle aynı davranış: panel görünür
// alana gelir ve adı okunur). Burada hesap yoktur (C4): olayın anı listeyle gelir.
import { useEffect, useId, useState } from "react";
import { useTranslation } from "react-i18next";
import type { MundaneEvent } from "../bindings";
import { useLayoutStore } from "../view/store";
import "./mundane.css";
import { useMundaneEvent } from "./store";

export interface MundaneOption {
  event: MundaneEvent;
  /** Seçicide görünen ad: an ve olay ("2024-04-08 21:17 · Güneş tutulması (tam)"). */
  label: string;
}

/** Seçim, UUID'si verilen açık haritaya aittir. Seçenek yoksa hiçbir şey çizilmez. */
export function OpenAsChart({ chartUuid, options }: { chartUuid: string; options: MundaneOption[] }) {
  const { t } = useTranslation();
  const { active, togglePanel } = useLayoutStore();
  const { setEvent } = useMundaneEvent(chartUuid);
  const id = useId();
  const first = options[0]?.event;
  const listKey = JSON.stringify([options.length, first?.kind ?? null, first?.jd_ut ?? null]);
  const [selection, setSelection] = useState(() => ({ listKey, index: 0 }));
  const index = selection.listKey === listKey ? selection.index : 0;
  useEffect(() => {
    setSelection((current) => (current.listKey === listKey ? current : { listKey, index: 0 }));
  }, [listKey]);
  // Açma isteği: panel çizildikten sonra odak ona taşınır.
  const [pending, setPending] = useState(false);
  useEffect(() => {
    if (!pending) return;
    document.querySelector<HTMLElement>('.panel[data-kind="mundane"]')?.focus();
    setPending(false);
  }, [pending]);
  if (options.length === 0) return null;
  // Liste yenilenince seçim listenin içinde durur.
  const at = Math.min(index, options.length - 1);
  const open = () => {
    const option = options[at];
    setEvent(option.event);
    // Panel düzende yoksa eklenir; varsa yerinde durur (aç/kapat komutu burada yalnızca açar).
    if (!active.panels.some((p) => p.kind === "mundane")) togglePanel("mundane");
    setPending(true);
  };
  return (
    <div className="module-toolbar mundane-open">
      <label htmlFor={`${id}-event`}>{t("mundane.open.label")}</label>
      <select id={`${id}-event`} value={at} onChange={(e) => setSelection({ listKey, index: Number(e.target.value) })}>
        {options.map((o, n) => (
          <option key={`${n}:${o.event.jd_ut}`} value={n}>
            {o.label}
          </option>
        ))}
      </select>
      <button type="button" onClick={open}>
        {t("mundane.open.run")}
      </button>
    </div>
  );
}
