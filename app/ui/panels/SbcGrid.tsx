// Sarvatobhadra ızgarası (Plan 31 D20): 9 × 9 = 81 hücrelik HTML tablosu. Hücrelerin içeriği
// Rust'ın `SARVATOBHADRA_GRID` sabitinden, grahaların yeri ve vedhalar `compute_sarvatobhadra`
// raporundan gelir; burada hesap yoktur (C4). Vedha işareti biçim ve sözdür, renk değil (C9).
import { useId } from "react";
import { useTranslation } from "react-i18next";
import { SARVATOBHADRA_GRID, type Sarvatobhadra, type SbcPlacement, type VedhaDirection } from "../bindings";
import type { GrahaId } from "../chart/types";
import { PinButton } from "./PinButton";
import "./sarvatobhadra.css";
import { cellDetail, cellLabel, cellText, cornerOf, type SbcCell, type SbcCorner } from "./sbcLabels";

/** Vedha yönünün simgesi: biçimle ayrışır, renge bakmaz (C9). */
const VEDHA_MARKS = { Front: "●", Right: "▶", Left: "◀" } as const satisfies Record<VedhaDirection, string>;

/** Yan vedhanın yolundaki hücrenin simgesi: uçtaki hedeften inceliğiyle ayrılır. */
const VEDHA_PATH_MARKS = { Front: "·", Right: "›", Left: "‹" } as const satisfies Record<VedhaDirection, string>;

/** Satır ve sütunların kenarları: satır 1 doğu, sütun 9 güney, satır 9 batı, sütun 1 kuzey. */
const SIDE_OF_ROW = { 1: "east", 9: "west" } as const;
const SIDE_OF_COL = { 1: "north", 9: "south" } as const;

export interface SbcGridProps {
  chakra: Sarvatobhadra;
  /** Vedha çizgisi çizilen geçiş grahası; `null` ise hiçbir hücre işaretlenmez. */
  selected: GrahaId | null;
  /** Başlığın kimliği: kaydırılan kabın adı başlıktır (`aria-labelledby`). */
  captionId?: string;
}

export function SbcGrid({ chakra, selected, captionId }: SbcGridProps) {
  const { t } = useTranslation();
  const own = useId();
  const id = captionId ?? `${own}-caption`;
  const vedha = chakra.vedha.find((v) => v.graha === selected) ?? null;
  const transit = chakra.transit ?? [];
  const markOf = (nakshatra: number): VedhaDirection | null => vedha?.hits.find((h) => h.nakshatra === nakshatra)?.direction ?? null;
  // Yan vedha köşegen boyunca yürür: yolundaki iç hücreler de vurulur (REVIEW §3.1 #3).
  const pathOf = (row: number, col: number): VedhaDirection | null => vedha?.hits.find((h) => h.path.some((c) => c.row === row && c.col === col))?.direction ?? null;
  return (
    <table className="sbc-grid">
      <caption id={id}>{t("sbc.caption")}</caption>
      <thead>
        <tr>
          {/* Köşe hücresi: başlık sütunu dar durur, dokuz sütun eşit bölünür. */}
          <td className="sbc-head" />
          {SARVATOBHADRA_GRID[0].map((_, col) => (
            <th key={col} scope="col" className="sbc-head">
              <span aria-hidden="true">{col + 1}</span>
              <span className="visually-hidden">{columnLabel(col + 1, t)}</span>
            </th>
          ))}
        </tr>
      </thead>
      <tbody>
        {SARVATOBHADRA_GRID.map((cells, row) => (
          <tr key={row}>
            <th scope="row" className="sbc-head">
              <span aria-hidden="true">{row + 1}</span>
              <span className="visually-hidden">{rowLabel(row + 1, t)}</span>
            </th>
            {cells.map((cell, col) => (
              <GridCell
                key={col}
                cell={cell}
                corner={cornerOf(row + 1, col + 1)}
                mark={cell.kind === "nakshatra" ? markOf(cell.value) : null}
                path={pathOf(row + 1, col + 1)}
                natal={placedIn(chakra.natal, cell)}
                transit={placedIn(transit, cell)}
              />
            ))}
          </tr>
        ))}
      </tbody>
    </table>
  );
}

function GridCell({ cell, corner, mark, path, natal, transit }: { cell: SbcCell; corner: SbcCorner | null; mark: VedhaDirection | null; path: VedhaDirection | null; natal: SbcPlacement[]; transit: SbcPlacement[] }) {
  const { t } = useTranslation();
  const label = [
    cellLabel(cell, corner, t),
    ...natal.map((p) => t("sbc.natalIn", { graha: t(`grahaName.${p.graha}`) })),
    ...transit.map((p) => t("sbc.transitIn", { graha: t(`grahaName.${p.graha}`) })),
    mark && t(`sbc.vedha.${mark}`),
    path && t(`sbc.vedhaPath.${path}`),
  ]
    .filter((part) => part !== null && part !== "")
    .join(". ");
  const detail = cellDetail(cell, corner, t);
  return (
    <td className="sbc-cell" data-kind={cell.kind} data-nakshatra={cell.kind === "nakshatra" ? cell.value : undefined} data-vedha={mark ?? undefined} data-vedha-path={path ?? undefined} aria-label={label}>
      <span className="sbc-text" aria-hidden="true">
        {cellText(cell, t)}
      </span>
      {detail !== "" && (
        <span className="sbc-detail" aria-hidden="true">
          {detail}
        </span>
      )}
      {mark !== null && (
        <span className="sbc-mark" aria-hidden="true">
          {VEDHA_MARKS[mark]}
        </span>
      )}
      {mark === null && path !== null && (
        <span className="sbc-mark sbc-mark-path" aria-hidden="true">
          {VEDHA_PATH_MARKS[path]}
        </span>
      )}
      {(natal.length > 0 || transit.length > 0) && (
        <span className="sbc-grahas">
          {natal.map((p) => (
            <PinButton key={`n-${p.graha}`} target={{ type: "graha", id: p.graha as GrahaId }} label={t("sbc.natalIn", { graha: t(`grahaName.${p.graha}`) })}>
              {t(`graha.${p.graha}`)}
            </PinButton>
          ))}
          {transit.map((p) => (
            <span key={`t-${p.graha}`} className="sbc-transit">
              <PinButton target={{ type: "graha", id: p.graha as GrahaId }} label={t("sbc.transitIn", { graha: t(`grahaName.${p.graha}`) })}>
                {t(`graha.${p.graha}`)}
              </PinButton>
            </span>
          ))}
        </span>
      )}
    </td>
  );
}

function placedIn(placements: readonly SbcPlacement[], cell: SbcCell): SbcPlacement[] {
  return cell.kind === "nakshatra" ? placements.filter((p) => p.nakshatra === cell.value) : [];
}

function columnLabel(col: number, t: ReturnType<typeof useTranslation>["t"]): string {
  const side = SIDE_OF_COL[col as keyof typeof SIDE_OF_COL];
  return side === undefined ? t("sbc.column", { n: col }) : t("sbc.columnSide", { n: col, side: t(`sbc.side.${side}`) });
}

function rowLabel(row: number, t: ReturnType<typeof useTranslation>["t"]): string {
  const side = SIDE_OF_ROW[row as keyof typeof SIDE_OF_ROW];
  return side === undefined ? t("sbc.row", { n: row }) : t("sbc.rowSide", { n: row, side: t(`sbc.side.${side}`) });
}
