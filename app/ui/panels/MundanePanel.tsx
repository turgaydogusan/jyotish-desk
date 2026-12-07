// Mundane harita paneli (yol haritası Plan 30, §4.13): bir gök olayının (Sankranti, yeni ay,
// dolunay, tutulma) anı için seçilen yerde harita. Harita `mundane_chart`'tan gelir ve panel
// açıkken istenir (K1); burada hesap yoktur (C4). Olay, Sankranti ve Olay araması panellerindeki
// "Harita olarak aç" seçimidir; seçim yoksa yerin bu yılki Mesha Sankrantisi gösterilir (anı
// Rust bulur). Yer astroloğun seçimidir (varsayılan: bulunulan yer): ülke, başkent ve kuruluş
// haritası listesi yoktur. İstenirse olay haritası olarak saklanır.
import { useId, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { api } from "../api";
import type { Chart, CommandError, HomePlace, MundaneView, OpenedClient, SaveMundaneRequest } from "../bindings";
import { chartDataFromChart, signIndex } from "../chart/adapter";
import { ChartSvg } from "../chart/ChartSvg";
import { CHART_STYLES, isChartStyle, RETRO_MARK, showsRetro } from "../chart/types";
import { useHighlight } from "../highlight/store";
import { errorMessage } from "../i18n/errors";
import type { Panel } from "../layout/model";
import { placeLabel } from "../modules/muhurta";
import { useMundaneChart } from "../modules/useMundane";
import "../mundane/mundane.css";
import { useMundaneEvent } from "../mundane/store";
import { useSession } from "../session/store";
import { useLayoutStore } from "../view/store";
import { BalaScroll } from "./bala";
import { formatDegree, formatJdMinute } from "./format";
import { chartLabels, nakshatraName } from "./labels";
import { PlaceControls, PlaceMissing, usePanelPlace } from "./MuhurtaPlace";
import "./panels.css";
import { PinButton } from "./PinButton";
import { PanelError, PanelSkeleton, usePanelLoadPhase } from "./states";
import type { PanelProps } from "./types";

export function MundanePanel({ panel }: PanelProps) {
  const { t } = useTranslation();
  const { opened } = useSession();
  if (!opened) return <p className="panel-message">{t("panel.noChart")}</p>;
  return <Body panel={panel} opened={opened} />;
}

/** `invalid_transit_input`'un alan adını arayüz dilinde yazar; öteki hatalar olduğu gibi durur. */
function fieldError(error: CommandError, name: (field: string) => string): CommandError {
  const field = error.params.field;
  if (error.code !== "invalid_transit_input" || typeof field !== "string") return error;
  return { ...error, params: { ...error.params, field: name(field) } };
}

function Body({ panel, opened }: { panel: Panel; opened: OpenedClient }) {
  const { t, i18n } = useTranslation();
  const place = usePanelPlace(panel, opened);
  const { event, setEvent } = useMundaneEvent(opened.chart_record.id);
  const module = useMundaneChart(opened, place.place, event, panel.id);
  const shown = module.shown;
  const phase = usePanelLoadPhase(module.loading);
  const shownError = module.error === null ? null : fieldError(module.error, (f) => (i18n.exists(`mundane.field.${f}`) ? t(`mundane.field.${f}`) : f));
  return (
    <div className="module-panel">
      <div className="module-toolbar">
        <PlaceControls panel={panel} opened={opened} at={place} />
      </div>
      {event === null ? (
        <p className="panel-notice" role="note">
          {t("mundane.defaultNote")}
        </p>
      ) : (
        <div className="module-toolbar">
          <button type="button" onClick={() => setEvent(null)}>
            {t("mundane.backToDefault")}
          </button>
        </div>
      )}
      {place.place === null ? (
        <PlaceMissing choice={place.choice} />
      ) : shownError ? (
        <PanelError error={shownError} onRetry={module.retry} />
      ) : shown === null ? (
        phase === "skeleton" && <PanelSkeleton />
      ) : (
        <Report panel={panel} view={shown.view} place={shown.place} saveFor={module.data === null ? null : opened.chart_record.id} />
      )}
    </div>
  );
}

function Report({ panel, view, place, saveFor }: { panel: Panel; view: MundaneView; place: HomePlace; saveFor: number | null }) {
  const { t } = useTranslation();
  const name = t(`mundane.kind.${view.event.kind}`);
  const when = formatJdMinute(view.event.jd_ut, view.offset_secs);
  return (
    <>
      <p className="panel-message" data-mundane={view.event.kind}>
        {t("mundane.heading", { event: name, when, place: placeLabel(place) })}
      </p>
      <SaveAsEvent
        request={saveFor === null ? null : { chart_id: saveFor, event: view.event, place, settings: view.chart.meta.settings, label: t("mundane.save.label", { event: name, when }) }}
      />
      <Figure panel={panel} chart={view.chart} title={t("mundane.chartTitle", { event: name })} />
      <Positions chart={view.chart} caption={t("mundane.positions", { event: name })} />
      <p className="panel-message">{t("mundane.note")}</p>
    </>
  );
}

type SaveResult = { key: string; label: string } | { key: string; error: CommandError };

function SaveAsEvent({ request }: { request: SaveMundaneRequest | null }) {
  const { t, i18n } = useTranslation();
  const { touch } = useSession();
  const [saving, setSaving] = useState(false);
  const [result, setResult] = useState<SaveResult | null>(null);
  const pending = useRef(false);
  if (request === null) return null;

  const key = JSON.stringify([request.chart_id, request.event, request.place, request.settings]);
  const saved = result?.key === key && "label" in result ? result.label : null;
  const failure = result?.key === key && "error" in result ? result.error : null;
  const save = async () => {
    if (pending.current || saved !== null) return;
    pending.current = true;
    setSaving(true);
    setResult(null);
    const r = await api.saveMundaneChart(request);
    pending.current = false;
    setSaving(false);
    if (r.status === "error") {
      setResult({ key, error: r.error });
    } else {
      setResult({ key, label: r.data.label });
      touch();
    }
  };
  const message = failure && fieldError(failure, (f) => (i18n.exists(`mundane.field.${f}`) ? t(`mundane.field.${f}`) : f));
  return (
    <div className="module-toolbar mundane-save">
      <button type="button" aria-disabled={saving || saved !== null || undefined} onClick={() => void save()}>
        {t("mundane.save.action")}
      </button>
      <span role="status">{saving ? t("mundane.save.saving") : saved === null ? "" : t("mundane.save.saved", { label: saved })}</span>
      {message && <span role="alert" className="panel-notice">{t("mundane.save.failed", { message: errorMessage(t, i18n, message) })}</span>}
    </div>
  );
}

/** Olay haritasının D1 çizimi. Biçim panelin ayarıdır. */
function Figure({ panel, chart, title }: { panel: Panel; chart: Chart; title: string }) {
  const { t } = useTranslation();
  const { setPanelSettings } = useLayoutStore();
  const highlight = useHighlight();
  const id = useId();
  const style = isChartStyle(panel.settings.style) ? panel.settings.style : "north";
  const data = chartDataFromChart(chart, "D1", { showLagna: true });
  if (data === null) return null;
  return (
    <>
      <div className="module-toolbar">
        <label htmlFor={`${id}-style`}>{t("chart.style")}</label>
        <select id={`${id}-style`} value={style} onChange={(e) => isChartStyle(e.target.value) && setPanelSettings(panel.id, { style: e.target.value })}>
          {CHART_STYLES.map((s) => (
            <option key={s} value={s}>
              {t(`chartStyle.${s}`)}
            </option>
          ))}
        </select>
      </div>
      <div className="mundane-figure">
        <ChartSvg data={data} style={style} labels={{ ...chartLabels(t, "D1"), title }} highlight={highlight.active} pressed={highlight.pinned} onHover={highlight.hover} onPin={highlight.togglePin} />
      </div>
    </>
  );
}

/** Çizimin tablo karşılığı: lagna ve dokuz grahanın olay haritasındaki yeri. */
function Positions({ chart, caption }: { chart: Chart; caption: string }) {
  const { t } = useTranslation();
  const { active } = useHighlight();
  const captionId = useId();
  const degree = (d: number | null) => (d === null ? "—" : formatDegree(d));
  return (
    <BalaScroll labelledBy={captionId}>
      <table className="module-table">
        <caption id={captionId}>{caption}</caption>
        <thead>
          <tr>
            <th scope="col">{t("mundane.col.graha")}</th>
            <th scope="col">{t("mundane.col.sign")}</th>
            <th scope="col" className="num">
              {t("mundane.col.degree")}
            </th>
            <th scope="col">{t("mundane.col.nakshatra")}</th>
            <th scope="col" className="num">
              {t("mundane.col.house")}
            </th>
          </tr>
        </thead>
        <tbody>
          <tr data-graha="Lagna">
            <th scope="row">{t("table.lagnaRow")}</th>
            <td>{t(`sign.${signIndex(chart.lagna.sign)}`)}</td>
            <td className="num">{degree(chart.lagna.deg_in_sign)}</td>
            <td>{nakshatraName(chart.lagna.nakshatra)}</td>
            <td className="num">1</td>
          </tr>
          {chart.grahas.map((g) => (
            <tr key={g.graha} data-graha={g.graha} className={active?.type === "graha" && active.id === g.graha ? "is-highlighted" : undefined}>
              <th scope="row">
                <PinButton target={{ type: "graha", id: g.graha }}>{t(`grahaName.${g.graha}`)}</PinButton>
                {showsRetro(g.graha, g.retrograde) && (
                  <>
                    {" "}
                    <span aria-hidden="true">{RETRO_MARK}</span>
                    <span className="visually-hidden">{t("chart.retro")}</span>
                  </>
                )}
              </th>
              <td>{t(`sign.${signIndex(g.sign)}`)}</td>
              <td className="num">{degree(g.deg_in_sign)}</td>
              <td>{nakshatraName(g.nakshatra)}</td>
              <td className="num">{g.house}</td>
            </tr>
          ))}
        </tbody>
      </table>
    </BalaScroll>
  );
}
