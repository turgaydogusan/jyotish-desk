// Sarvatobhadra paneli (yol haritası §4.15, Plan 31): dokuz doğum grahasının 81 hücrelik
// ızgaradaki yeri, transit anı verildiğinde geçiş grahalarının yeri ve seçili grahanın vedha
// çizgisi. Değerler `compute_sarvatobhadra`'dan gelir ve panel açıkken istenir (K1); burada
// hesap yoktur (C4). Transit anı transit deposunun anıdır ve Rust'a olduğu gibi gönderilir.
// Seçili graha oturumluktur ve düzenle birlikte saklanmaz (D21); varsayılan Ay'dır. İyi-kötü
// sınıfı, puan ve yorum yoktur: panel olgu yazar. Izgara ve vedha kuralı bellekten yazılmış
// tablolardır: onaya dek panel "doğrulanmamış tablo" notu taşır (Y4).
import { useId, useState } from "react";
import { useTranslation } from "react-i18next";
import type { Graha, OpenedClient, SbcVedha } from "../bindings";
import type { GrahaId } from "../chart/types";
import { inputKey } from "../modules/input";
import { useLastData } from "../modules/useModule";
import { useSarvatobhadra } from "../modules/useSarvatobhadra";
import { useSession } from "../session/store";
import { browserTimeZone, formatMoment, useTransit } from "../transit/store";
import { TransitDate } from "../transit/TransitDate";
import { BalaScroll } from "./bala";
import "./panels.css";
import { PinButton } from "./PinButton";
import "./sarvatobhadra.css";
import { SbcGrid } from "./SbcGrid";
import { nakshatra28Name } from "./sbcLabels";
import { PanelError, PanelSkeleton, usePanelLoadPhase } from "./states";
import type { PanelProps } from "./types";

/** Düğümler vedha vermez (D15): seçilebilirler, panel nedenini söyler. */
const NODES: Graha[] = ["Rahu", "Ketu"];
const GRAHAS: Graha[] = ["Sun", "Moon", "Mars", "Mercury", "Jupiter", "Venus", "Saturn", "Rahu", "Ketu"];

export function SarvatobhadraPanel(_: PanelProps) {
  const { t } = useTranslation();
  const { opened } = useSession();
  if (!opened) return <p className="panel-message">{t("panel.noChart")}</p>;
  return <Body opened={opened} />;
}

function Body({ opened }: { opened: OpenedClient }) {
  const { t, i18n } = useTranslation();
  const id = useId();
  const transit = useTransit();
  const view = transit.view;
  const module = useSarvatobhadra(opened, view?.snapshot.jd_ut ?? null);
  // Transit anı değişirken ızgara yerinde durur; yeni yanıt gelince değişir.
  const data = useLastData(module, inputKey(opened));
  const phase = usePanelLoadPhase(module.loading || (transit.loading && view === null));
  // Seçili graha oturumluktur (D21).
  const [selected, setSelected] = useState<GrahaId>("Moon");
  if (module.error) return <PanelError error={module.error} onRetry={module.retry} />;
  if (data === null) return phase === "skeleton" ? <PanelSkeleton /> : null;
  // Gösterilen yerleşim transit deposundaki anınsa an yazılır; yeniden okuma sürerken yazılmaz.
  const when = view !== null && data.transit_jd_ut === view.snapshot.jd_ut ? formatMoment(view.utc, i18n.language, browserTimeZone()) : null;
  const vedha = data.vedha.find((v) => v.graha === selected) ?? null;
  const noTransit = data.transit === null;
  return (
    <div className="module-panel">
      <p className="panel-notice" role="note">
        {t("sarvatobhadra.unverified")}
      </p>
      {data.approximate && (
        <p className="panel-notice" role="note">
          {t("sarvatobhadra.timeUnknown")}
        </p>
      )}
      <TransitDate />
      <div className="module-toolbar">
        <label htmlFor={`${id}-graha`}>{t("sarvatobhadra.selected")}</label>
        {/* Geçiş anı yokken seçici kapatılmaz, kullanılamadığı söylenir: odak sırası değişmez.
            Nedeni de duyurulur, yoksa klavyeden gelen seçim sessizce eski değerine döner. */}
        <select id={`${id}-graha`} value={selected} aria-disabled={noTransit} aria-describedby={noTransit ? `${id}-transit-state` : undefined} onChange={(e) => !noTransit && setSelected(e.target.value as GrahaId)}>
          {GRAHAS.map((graha) => (
            <option key={graha} value={graha}>
              {t(`grahaName.${graha}`)}
            </option>
          ))}
        </select>
      </div>
      <p className="panel-message" id={`${id}-transit-state`}>
        {noTransit ? t("sarvatobhadra.noTransit") : when === null ? t("sarvatobhadra.transitBusy") : t("sarvatobhadra.transitAt", { when })}
      </p>
      <BalaScroll labelledBy={`${id}-caption`}>
        <SbcGrid chakra={data} selected={noTransit ? null : selected} captionId={`${id}-caption`} />
      </BalaScroll>
      {!noTransit && <VedhaNote selected={selected} vedha={vedha} />}
      <p className="panel-message">{t("sarvatobhadra.legend")}</p>
      <p className="panel-message">{t("sarvatobhadra.method", { method: data.method })}</p>
    </div>
  );
}

function VedhaNote({ selected, vedha }: { selected: GrahaId; vedha: SbcVedha | null }) {
  const { t } = useTranslation();
  if (NODES.includes(selected)) return <p className="panel-message">{t("sarvatobhadra.nodeNoVedha", { graha: t(`grahaName.${selected}`) })}</p>;
  if (vedha === null) return null;
  const hits = vedha.hits.map((hit) => `${t(`sbc.vedha.${hit.direction}`)} ${nakshatra28Name(hit.nakshatra)}`).join("; ");
  return (
    <>
      <p className="panel-message">{t("sarvatobhadra.hits", { graha: t(`grahaName.${selected}`), from: nakshatra28Name(vedha.from), hits })}</p>
      <p className="panel-message">
        {vedha.natal_hit.length === 0 ? (
          t("sarvatobhadra.noNatalHit")
        ) : (
          <>
            {t("sarvatobhadra.natalHit")}{" "}
            {vedha.natal_hit.map((graha, i) => (
              <span key={graha}>
                {i > 0 && ", "}
                <PinButton target={{ type: "graha", id: graha as GrahaId }}>{t(`grahaName.${graha}`)}</PinButton>
              </span>
            ))}
          </>
        )}
      </p>
    </>
  );
}
