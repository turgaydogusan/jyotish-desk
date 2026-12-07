// Sarvatobhadra ızgarasının etiketleri (Plan 31). Hücrelerin içeriği Rust'ın `SARVATOBHADRA_GRID`
// sabitinden, tithi gruplarının günleri `SBC_TITHI_DAYS`ten gelir; burada yalnızca gösterilecek
// söz seçilir (C4). Harfler (ünlüler ve ad harfleri) IAST yazımındadır ve üç dilde aynıdır
// (K11, D8): çevrilmez.
import type { TFunction } from "i18next";
import { SARVATOBHADRA_GRID, SBC_CONSONANTS, SBC_TITHI_DAYS, SBC_VOWELS, type TithiGroup, type Vara } from "../bindings";
import { signIndex } from "../chart/adapter";
import { NAKSHATRA_NAMES } from "./labels";

/** Izgaranın bir hücresinin içeriği (bağlama sabitinden çıkarılır). */
export type SbcCell = (typeof SARVATOBHADRA_GRID)[number][number];

/** Kuşak köşelerindeki ara yön (Rust'taki `SbcCorner`). */
export type SbcCorner = "Ishana" | "Agni" | "Nairrita" | "Vayu";

/** 28'li sırada nakshatra adları: Abhijit, Uttara Ashadha ile Shravana'nın arasındadır. */
export const NAKSHATRA28_NAMES = [...NAKSHATRA_NAMES.slice(0, 21), "Abhijit", ...NAKSHATRA_NAMES.slice(21)] as const;

/** 1 tabanlı 28'li nakshatra numarasının adı; aralık dışıysa numaranın kendisi. */
export function nakshatra28Name(n: number): string {
  return NAKSHATRA28_NAMES[n - 1] ?? String(n);
}

/**
 * Hücrenin bulunduğu kuşağın köşesi olduğu ara yön; köşe değilse `null` (Rust'taki `sbc_corner`).
 * Köşe hücresinin satırı ile sütunu aynı kuşaktadır; orta hücre köşe sayılmaz.
 */
export function cornerOf(row: number, col: number): SbcCorner | null {
  const ring = (x: number) => Math.min(x, 10 - x);
  if (ring(row) !== ring(col) || ring(row) === 5) return null;
  if (row < 5) return col < 5 ? "Ishana" : "Agni";
  return col < 5 ? "Vayu" : "Nairrita";
}

/** Tithi grubunun günleri, bağlama sabitinden. */
export function tithiDays(group: TithiGroup): readonly Vara[] {
  return SBC_TITHI_DAYS[TITHI_GROUP_ORDER.indexOf(group)] ?? [];
}

/** Hücrede görünen kısa söz. */
export function cellText(cell: SbcCell, t: TFunction): string {
  switch (cell.kind) {
    case "nakshatra":
      return nakshatra28Name(cell.value);
    case "rasi":
      return t(`sign.${signIndex(cell.value)}`);
    case "tithi":
      return cell.value;
    case "vowel":
      return SBC_VOWELS[cell.value] ?? String(cell.value);
    case "consonant":
      return SBC_CONSONANTS[cell.value] ?? String(cell.value);
  }
}

/** Hücrenin ikinci satırı: tithi grubunun günleri, köşenin yön adı; ötekilerde boş. */
export function cellDetail(cell: SbcCell, corner: SbcCorner | null, t: TFunction): string {
  if (corner !== null) return t(`sbc.direction.${corner}`);
  return cell.kind === "tithi" ? tithiDays(cell.value).map((day) => t(`sbc.dayShort.${day}`)).join(", ") : "";
}

/** Hücrenin ekran okuyucuya okunan tam karşılığı. */
export function cellLabel(cell: SbcCell, corner: SbcCorner | null, t: TFunction): string {
  const content = contentLabel(cell, t);
  return corner === null ? content : t("sbc.cell.atCorner", { cell: content, name: t(`sbc.direction.${corner}`) });
}

function contentLabel(cell: SbcCell, t: TFunction): string {
  switch (cell.kind) {
    case "nakshatra":
      return t("sbc.cell.nakshatra", { name: nakshatra28Name(cell.value) });
    case "rasi":
      return t("sbc.cell.rasi", { sign: t(`sign.${signIndex(cell.value)}`) });
    case "tithi":
      return t("sbc.cell.tithi", { group: cell.value, days: tithiDays(cell.value).map((day) => t(`panchang.weekday.${day}`)).join(", ") });
    case "vowel":
      return t("sbc.cell.vowel", { letter: SBC_VOWELS[cell.value] ?? String(cell.value) });
    case "consonant":
      return t("sbc.cell.consonant", { letter: SBC_CONSONANTS[cell.value] ?? String(cell.value) });
  }
}

/** `SBC_TITHI_DAYS` dizisinin sırası (Rust'taki `TithiGroup::ALL`). */
const TITHI_GROUP_ORDER = ["Nanda", "Bhadra", "Jaya", "Rikta", "Purna"] as const satisfies readonly TithiGroup[];
