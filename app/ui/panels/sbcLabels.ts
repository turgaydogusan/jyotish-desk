// Sarvatobhadra ızgarasının etiketleri (Plan 31). Hücrelerin içeriği Rust'ın `SARVATOBHADRA_GRID`
// sabitinden gelir; burada yalnızca gösterilecek söz seçilir (C4). Harfler (ünlüler ve ses
// sınıfları) IAST yazımındadır ve üç dilde aynıdır (K11, D8): çevrilmez.
import type { TFunction } from "i18next";
import { SARVATOBHADRA_GRID, SBC_SOUND_CLASS_LETTERS, SBC_VOWELS } from "../bindings";
import { signIndex } from "../chart/adapter";
import { NAKSHATRA_NAMES } from "./labels";

/** Izgaranın bir hücresinin içeriği (bağlama sabitinden çıkarılır). */
export type SbcCell = (typeof SARVATOBHADRA_GRID)[number][number];

/** 28'li sırada nakshatra adları: Abhijit, Uttara Ashadha ile Shravana'nın arasındadır. */
export const NAKSHATRA28_NAMES = [...NAKSHATRA_NAMES.slice(0, 21), "Abhijit", ...NAKSHATRA_NAMES.slice(21)] as const;

/** 1 tabanlı 28'li nakshatra numarasının adı; aralık dışıysa numaranın kendisi. */
export function nakshatra28Name(n: number): string {
  return NAKSHATRA28_NAMES[n - 1] ?? String(n);
}

/** Hücrede görünen kısa söz; orta hücre boştur. */
export function cellText(cell: SbcCell, t: TFunction): string {
  switch (cell.kind) {
    case "nakshatra":
      return nakshatra28Name(cell.value);
    case "rasi":
      return t(`sign.${signIndex(cell.value)}`);
    case "vara":
      return t(`panchang.weekday.${cell.value}`);
    case "tithi":
      return cell.value;
    case "vowel":
      return SBC_VOWELS[cell.value] ?? String(cell.value);
    case "soundClass":
      return soundClassHead(cell.value);
    case "direction":
      return t(`sbc.direction.${cell.value}`);
    case "center":
      return "";
  }
}

/** Hücrenin ekran okuyucuya okunan tam karşılığı. */
export function cellLabel(cell: SbcCell, t: TFunction): string {
  switch (cell.kind) {
    case "nakshatra":
      return t("sbc.cell.nakshatra", { name: nakshatra28Name(cell.value) });
    case "rasi":
      return t("sbc.cell.rasi", { sign: t(`sign.${signIndex(cell.value)}`) });
    case "vara":
      return t("sbc.cell.vara", { day: t(`panchang.weekday.${cell.value}`) });
    case "tithi":
      return t("sbc.cell.tithi", { group: cell.value });
    case "vowel":
      return t("sbc.cell.vowel", { letter: SBC_VOWELS[cell.value] ?? String(cell.value) });
    case "soundClass":
      return t("sbc.cell.soundClass", { head: soundClassHead(cell.value), letters: soundClassLetters(cell.value).join(" ") });
    case "direction":
      return t("sbc.cell.direction", { name: t(`sbc.direction.${cell.value}`) });
    case "center":
      return t("sbc.cell.center");
  }
}

/** Ses sınıfının harfleri (IAST), bağlama sabitinden. */
export function soundClassLetters(sound: SoundClassId): readonly string[] {
  return SBC_SOUND_CLASS_LETTERS[SOUND_CLASS_ORDER.indexOf(sound)] ?? [];
}

/** Ses sınıfının başındaki harf. */
export function soundClassHead(sound: SoundClassId): string {
  return soundClassLetters(sound)[0] ?? sound;
}

type SoundClassId = Extract<SbcCell, { kind: "soundClass" }>["value"];

/** `SBC_SOUND_CLASS_LETTERS` dizisinin sırası (Rust'taki `SbcSoundClass::ALL`). */
const SOUND_CLASS_ORDER = ["AVarga", "KaVarga", "CaVarga", "TtaVarga", "TaVarga", "PaVarga", "YaVarga", "ShaVarga"] as const satisfies readonly SoundClassId[];
