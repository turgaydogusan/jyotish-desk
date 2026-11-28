// Olay aramasındaki tutulma satırının olguları (yol haritası Plan 30, §4.12): tür, Güneş'in ve
// Ay'ın yeri, seçilen yerden görünüm ve doğum grahalarına yakınlık. Hepsi `event_search`
// dönüşündeki `eclipses` listesinden okunur; burada hesap yoktur (C4): satır olgusuyla
// eşleştirilir, kimlikler adlarına çevrilir, an ve sayı biçimlenir. Olgudur: hüküm ve açıklama
// metni yoktur.
import { useTranslation } from "react-i18next";
import type { EclipseView, EventSearchView, Graha, LuminaryPlace, SkyEvent } from "../bindings";
import { signIndex } from "../chart/adapter";
import "./eclipse.css";
import { formatDegree, formatJdClock } from "./format";
import { nakshatraName } from "./labels";

/** Olayın tutulma olguları; olay tutulma değilse ya da olgusu yoksa `null`. */
export function eclipseOf(view: EventSearchView, event: SkyEvent): EclipseView | null {
  if (event.kind !== "SolarEclipse" && event.kind !== "LunarEclipse") return null;
  const kind = event.kind === "SolarEclipse" ? "Solar" : "Lunar";
  // An Rust'tan iki kez aynı sayıyla gelir: eşitlik tamdır.
  return view.eclipses.find((e) => e.facts.kind === kind && e.facts.max_jd_ut === event.jd_ut) ?? null;
}

/** Büyüklük: iki ondalık, arayüz dilinin ondalık ayırıcısıyla. Yalnızca gösterim. */
export function formatMagnitude(magnitude: number, language: string): string {
  return new Intl.NumberFormat(language, { minimumFractionDigits: 2, maximumFractionDigits: 2 }).format(magnitude);
}

/** "Güneş: Balık · Revati; Ay: Balık · Revati". */
export function useEclipseWhere(): (eclipse: EclipseView) => string {
  const { t } = useTranslation();
  const place = (graha: Graha, p: LuminaryPlace) => `${t(`grahaName.${graha}`)}: ${t(`sign.${signIndex(p.sign)}`)} · ${nakshatraName(p.nakshatra)}`;
  return (eclipse) => `${place("Sun", eclipse.facts.sun)}; ${place("Moon", eclipse.facts.moon)}`;
}

/**
 * Tutulma satırının olgu listesi: görünüm, yakınlıklar ve (varsa) hassasiyet notu. `offsetSecs`
 * satırın ofsetidir; `baseJd` satırın anıdır (yerel en büyük evre başka bir güne düşerse gün
 * farkı yazılır).
 */
export function EclipseFactsList({ eclipse, offsetSecs, baseJd }: { eclipse: EclipseView; offsetSecs: number; baseJd: number }) {
  const { t, i18n } = useTranslation();
  const { facts, local, contacts } = eclipse;
  const name = (g: Graha) => t(`grahaName.${g}`);
  const when = formatJdClock(local.max_jd_ut, offsetSecs, baseJd);
  // Bağlama tipinde sayı `null` olabilir (sonlu olmayan değer); o zaman tire yazılır.
  const deg = (d: number | null) => (d === null ? "—" : formatDegree(d));
  const sight = !local.visible
    ? t("eventSearch.eclipse.hidden")
    : local.magnitude === null
      ? t("eventSearch.eclipse.visiblePenumbral", { when })
      : t("eventSearch.eclipse.visible", { when, magnitude: formatMagnitude(local.magnitude, i18n.language) });
  return (
    <ul className="eclipse-facts">
      <li data-eclipse="sight">{sight}</li>
      {contacts.map((c) => (
        <li key={c.graha} data-eclipse="contact">
          {facts.kind === "Solar"
            ? t("eventSearch.eclipse.contactSolar", { graha: name(c.graha), deg: deg(c.separation_deg) })
            : t("eventSearch.eclipse.contactLunar", { graha: name(c.graha), luminary: name(c.luminary), deg: deg(c.separation_deg) })}
        </li>
      ))}
      {facts.low_precision && <li data-eclipse="precision">{t("eventSearch.eclipse.lowPrecision")}</li>}
    </ul>
  );
}
