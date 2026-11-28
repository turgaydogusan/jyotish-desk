// Varshaphala panelinin Tajika bölümü (yol haritası §4.14, Plan 28): gündüz-gece okuması, yıl
// lordu adaylarının panchavargiya dökümü ve saham tablosu. Bütün değerler `compute_varsha`
// raporunun `tajika` alanından gelir; burada hesap yoktur (C4): sayı biçimlenir, kimlik adına
// çevrilir. Tablolar bellekten aktarılmıştır: bölüm "doğrulanmamış tablo" notunu taşır (Y4).
// Puan bir hüküm değildir; renk anlam taşımaz (C9): seçilen aday sözcükle işaretlenir.
import { useId } from "react";
import { useTranslation } from "react-i18next";
import type { PanchaPart, Saham, SahamPoint, TajikaReport, YearLord } from "../bindings";
import { signIndex } from "../chart/adapter";
import { BalaScroll, formatFixed } from "../panels/bala";
import { formatDegree } from "../panels/format";

/** Panchavargiya kalemleri: transliterasyon, üç dilde aynı (K11). */
export const PANCHA_PARTS = ["Kshetra", "Uccha", "Hadda", "Drekkana", "Navamsha"] as const;

export function TajikaSections({ tajika }: { tajika: TajikaReport }) {
  const { t } = useTranslation();
  return (
    <>
      <p className="panel-notice" role="note">
        {t("tajika.unverified")}
      </p>
      <p className="panel-message">{t(tajika.day ? "tajika.day" : "tajika.night")}</p>
      <YearLordTable yearLord={tajika.year_lord} />
      <SahamTable sahams={tajika.sahams} />
      <p className="panel-message">{t("tajika.reading")}</p>
      <p className="panel-message">{t("varsha.method", { method: tajika.method })}</p>
    </>
  );
}

function YearLordTable({ yearLord }: { yearLord: YearLord }) {
  const { t } = useTranslation();
  const captionId = useId();
  const part = (p: PanchaPart) => t("tajika.part", { points: formatFixed(p.points, 2), lord: t(`grahaName.${p.lord}`), standing: t(`tajika.standing.${p.standing}`) });
  return (
    <>
      <p className="panel-message" data-year-lord={yearLord.lord}>
        {t("tajika.lord", { graha: t(`grahaName.${yearLord.lord}`), rule: t(`tajika.rule.${yearLord.rule}`) })}
      </p>
      <BalaScroll labelledBy={captionId}>
        <table className="module-table">
          <caption id={captionId} className="visually-hidden">
            {t("tajika.candidates")}
          </caption>
          <thead>
            <tr>
              <th scope="col">{t("tajika.col.candidate")}</th>
              <th scope="col">{t("tajika.col.offices")}</th>
              {PANCHA_PARTS.map((name) => (
                <th key={name} scope="col">
                  {name}
                </th>
              ))}
              <th scope="col" className="num">
                {t("tajika.col.total")}
              </th>
              <th scope="col" className="num">
                {t("tajika.col.bala")}
              </th>
              <th scope="col">{t("tajika.col.aspect")}</th>
            </tr>
          </thead>
          <tbody>
            {yearLord.candidates.map((c) => (
              <tr key={c.graha} data-candidate={c.graha} data-chosen={c.graha === yearLord.lord || undefined}>
                <th scope="row">
                  {t(`grahaName.${c.graha}`)}
                  {c.graha === yearLord.lord && ` (${t("tajika.chosen")})`}
                </th>
                <td>{c.offices.map((o) => t(`tajika.office.${o}`)).join(", ")}</td>
                <td>{part(c.bala.kshetra)}</td>
                <td>{formatFixed(c.bala.uccha, 2)}</td>
                <td>{part(c.bala.hadda)}</td>
                <td>{part(c.bala.drekkana)}</td>
                <td>{part(c.bala.navamsha)}</td>
                <td className="num">{formatFixed(c.bala.total, 2)}</td>
                <td className="num">{formatFixed(c.bala.bala, 2)}</td>
                <td>{t("tajika.aspectValue", { house: c.lagna_house, kind: t(`tajika.aspect.${c.lagna_aspect ?? "none"}`) })}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </BalaScroll>
    </>
  );
}

function SahamTable({ sahams }: { sahams: Saham[] }) {
  const { t } = useTranslation();
  const captionId = useId();
  // Terimin adı: graha dilin adıyla, lagna sözcükle, saham transliterasyonla (K11).
  const term = (p: SahamPoint) => (p === "Lagna" ? t("tajika.lagna") : "Graha" in p && p.Graha !== undefined ? t(`grahaName.${p.Graha}`) : (p.Saham ?? ""));
  return (
    <BalaScroll labelledBy={captionId}>
      <table className="module-table">
        <caption id={captionId} className="visually-hidden">
          {t("tajika.sahams")}
        </caption>
        <thead>
          <tr>
            <th scope="col">{t("tajika.sahamCol.saham")}</th>
            <th scope="col">{t("tajika.sahamCol.sign")}</th>
            <th scope="col" className="num">
              {t("tajika.sahamCol.degree")}
            </th>
            <th scope="col">{t("tajika.sahamCol.lord")}</th>
            <th scope="col" className="num">
              {t("tajika.sahamCol.house")}
            </th>
            <th scope="col">{t("tajika.sahamCol.formula")}</th>
            <th scope="col">{t("tajika.sahamCol.shift")}</th>
          </tr>
        </thead>
        <tbody>
          {sahams.map((s) => (
            <tr key={s.id} data-saham={s.id}>
              <th scope="row">{s.id}</th>
              <td>{t(`sign.${signIndex(s.sign)}`)}</td>
              <td className="num">{s.deg_in_sign === null ? "—" : formatDegree(s.deg_in_sign)}</td>
              <td>{t(`grahaName.${s.lord}`)}</td>
              <td className="num">{s.house}</td>
              <td>{t(s.swapped ? "tajika.formulaNight" : "tajika.formula", { minuend: term(s.minuend), subtrahend: term(s.subtrahend) })}</td>
              <td>{t(s.shifted ? "tajika.shifted" : "tajika.notShifted")}</td>
            </tr>
          ))}
        </tbody>
      </table>
    </BalaScroll>
  );
}
