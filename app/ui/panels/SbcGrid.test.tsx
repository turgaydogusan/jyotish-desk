import { fireEvent, screen, within } from "@testing-library/react";
import { useState } from "react";
import { expect, test } from "vitest";

import type { Sarvatobhadra } from "../bindings";
import { setLanguage } from "../i18n";
import { sarvatobhadraFixture } from "../test/sarvatobhadraFixture";
import { renderWithStores } from "../test/render";
import { SbcGrid } from "./SbcGrid";

const CAPTION = "Sarvatobhadra ızgarası: dokuz satır, dokuz sütun; satır 1 doğu, sütun 9 güney";

/** Izgaranın satırları, başlık sütunu atılmış halde. */
function gridRows(): HTMLElement[][] {
  return within(screen.getByRole("table"))
    .getAllByRole("row")
    .slice(1)
    .map((row) => [...row.querySelectorAll("td")]);
}

/** Görünen kısa söz (ekran okuyucuya okunan ad değil). */
function text(cell: HTMLElement): string {
  return cell.querySelector(".sbc-text")?.textContent ?? "";
}

function cellAt(row: number, col: number): HTMLElement {
  const cell = gridRows()[row - 1]?.[col - 1];
  if (cell === undefined) throw new Error(`cell ${row},${col}`);
  return cell;
}

/** İşaretli hücreler, nakshatra numarasına göre sıralı. */
function marks(): [string, string][] {
  return gridRows()
    .flat()
    .filter((cell) => cell.dataset.vedha !== undefined)
    .map((cell): [string, string] => [cell.dataset.nakshatra ?? "", cell.dataset.vedha ?? ""])
    .sort((a, b) => Number(a[0]) - Number(b[0]));
}

/** Beklenen işaretler, aynı sırada. */
function expectedMarks(hits: readonly { nakshatra: number; direction: string }[]): [string, string][] {
  return hits.map((h): [string, string] => [String(h.nakshatra), h.direction]).sort((a, b) => Number(a[0]) - Number(b[0]));
}

function render(chakra: Sarvatobhadra, selected: Parameters<typeof SbcGrid>[0]["selected"] = null) {
  return renderWithStores(<SbcGrid chakra={chakra} selected={selected} />);
}

test("the grid draws nine rows of nine cells with a caption and numbered headers", () => {
  render(sarvatobhadraFixture().natal);
  const rows = gridRows();
  expect(rows).toHaveLength(9);
  expect(rows.every((cells) => cells.length === 9)).toBe(true);
  const table = screen.getByRole("table", { name: CAPTION });
  // Başlık satırı: dokuz sütun, uçları kenarlarını söyler.
  const headers = within(table).getAllByRole("columnheader");
  expect(headers.map((h) => h.querySelector("[aria-hidden]")?.textContent)).toEqual(["1", "2", "3", "4", "5", "6", "7", "8", "9"]);
  expect(headers[0]).toHaveAccessibleName("Sütun 1, kuzey");
  expect(headers[8]).toHaveAccessibleName("Sütun 9, güney");
  const rowHeaders = within(table).getAllByRole("rowheader");
  expect(rowHeaders).toHaveLength(9);
  expect(rowHeaders[0]).toHaveAccessibleName("Satır 1, doğu");
  expect(rowHeaders[8]).toHaveAccessibleName("Satır 9, batı");
});

test("every cell says its content in words: nakshatra, sign, vara, tithi group, letters, corner, centre", () => {
  render(sarvatobhadraFixture().natal);
  // Köşeler ve dış çerçeve (Tablo 2).
  expect(cellAt(1, 1)).toHaveAccessibleName("İşana köşesi");
  expect(cellAt(1, 9)).toHaveAccessibleName("Agni köşesi");
  expect(cellAt(9, 1)).toHaveAccessibleName("Vayu köşesi");
  expect(cellAt(9, 9)).toHaveAccessibleName("Nairrita köşesi");
  expect(cellAt(1, 2)).toHaveAccessibleName(/^Nakshatra Krittika/);
  expect(cellAt(9, 3)).toHaveAccessibleName(/^Nakshatra Abhijit/);
  // İçteki kuşaklar.
  expect(cellAt(2, 2)).toHaveAccessibleName("Burç Koç");
  expect(cellAt(2, 3)).toHaveAccessibleName("Vara Pazar");
  expect(cellAt(3, 2)).toHaveAccessibleName("Purna tithi grubu");
  expect(cellAt(3, 3)).toHaveAccessibleName("Ünlü a");
  expect(cellAt(4, 5)).toHaveAccessibleName("ka dizisi: ka kha ga gha ṅa");
  expect(cellAt(5, 5)).toHaveAccessibleName("Orta hücre, boş");
  // Görünen söz kısa biçimdir; harf çevrilmez.
  expect(text(cellAt(3, 3))).toBe("a");
  expect(text(cellAt(2, 2))).toBe("Koç");
});

test("the grahas stand in the cells of their nakshatras and are read with their full names", () => {
  const chakra = sarvatobhadraFixture().with_transit;
  render(chakra);
  expect(chakra.natal).toHaveLength(9);
  for (const placement of chakra.natal) {
    const cell = cellAt(placement.cell.row, placement.cell.col);
    expect(cell.dataset.nakshatra).toBe(String(placement.nakshatra));
    expect(within(cell).getAllByRole("button", { name: `Doğum ${name(placement.graha)}` })).toHaveLength(1);
  }
  for (const placement of chakra.transit ?? []) {
    const cell = cellAt(placement.cell.row, placement.cell.col);
    expect(within(cell).getAllByRole("button", { name: `Geçiş ${name(placement.graha)}` })).toHaveLength(1);
  }
});

test("the selected graha marks its three vedha cells with a direction and a word", () => {
  const chakra = sarvatobhadraFixture().with_transit;
  // Üç vuruşlu (retro) bir geçiş grahası seçilir.
  const three = chakra.vedha.find((v) => v.hits.length === 3);
  expect(three).toBeDefined();
  render(chakra, three?.graha ?? null);
  expect(marks()).toEqual(expectedMarks(three?.hits ?? []));
  for (const hit of three?.hits ?? []) {
    const cell = gridRows()
      .flat()
      .find((c) => c.dataset.nakshatra === String(hit.nakshatra));
    expect(cell?.getAttribute("aria-label")).toContain({ Front: "karşı vedha", Right: "sağ vedha", Left: "sol vedha" }[hit.direction]);
  }
});

test("a graha at the end of a side marks only two cells, and no selection marks none", () => {
  const chakra = sarvatobhadraFixture().with_transit;
  const two = chakra.vedha.find((v) => v.hits.length === 2);
  if (two !== undefined) {
    render(chakra, two.graha);
    expect(marks()).toEqual(expectedMarks(two.hits));
  }
  // Seçim yoksa hiçbir hücre işaretlenmez; düğümler vedha vermez.
  const { unmount } = render(chakra, null);
  expect(marks()).toHaveLength(0);
  unmount();
  render(chakra, "Rahu");
  expect(marks()).toHaveLength(0);
});

test("changing the selection moves the marks and keeps the same cells", () => {
  const chakra = sarvatobhadraFixture().with_transit;
  const [first, second] = chakra.vedha;
  function Harness() {
    const [selected, setSelected] = useState(first.graha);
    return (
      <>
        <button type="button" onClick={() => setSelected(second.graha)}>
          değiştir
        </button>
        <SbcGrid chakra={chakra} selected={selected} />
      </>
    );
  }
  const { container } = renderWithStores(<Harness />);
  expect(marks()).toEqual(expectedMarks(first.hits));
  const cells = [...container.querySelectorAll("td.sbc-cell")];
  fireEvent.click(screen.getByRole("button", { name: "değiştir" }));
  expect(marks()).toEqual(expectedMarks(second.hits));
  // Izgara yeniden kurulmaz: aynı hücre düğümleri durur.
  expect([...container.querySelectorAll("td.sbc-cell")]).toEqual(cells);
});

test("the labels follow the language but the letters do not", async () => {
  const chakra = sarvatobhadraFixture().natal;
  render(chakra);
  expect(cellAt(3, 3)).toHaveAccessibleName("Ünlü a");
  const sign = text(cellAt(2, 2));
  await setLanguage("fr");
  expect(screen.getByRole("table", { name: /^Grille Sarvatobhadra/ })).toBeInTheDocument();
  expect(cellAt(3, 3)).toHaveAccessibleName("Voyelle a");
  expect(cellAt(4, 5)).toHaveAccessibleName("Série ka : ka kha ga gha ṅa");
  // Harf değişmez; burcun kısaltması dile uyar.
  expect(text(cellAt(3, 3))).toBe("a");
  expect(text(cellAt(2, 2))).not.toBe(sign);
  await setLanguage("tr");
});

test("the French natal wording does not inflect, so feminine graha names agree", async () => {
  const chakra = sarvatobhadraFixture().with_transit;
  render(chakra);
  const moon = chakra.natal.find((p) => p.graha === "Moon");
  if (moon === undefined) throw new Error("natal Moon");
  await setLanguage("fr");
  const cell = cellAt(moon.cell.row, moon.cell.col);
  // "Lune natal" uyuşmaz: ad dişildir. Ek, adın cinsinden bağımsız durur.
  expect(within(cell).getByRole("button", { name: "Lune (natal)" })).toBeInTheDocument();
  expect(cell.getAttribute("aria-label")).toContain("Lune (natal)");
  await setLanguage("tr");
});

function name(graha: string): string {
  return { Sun: "Güneş", Moon: "Ay", Mars: "Mars", Mercury: "Merkür", Jupiter: "Jüpiter", Venus: "Venüs", Saturn: "Satürn", Rahu: "Rahu", Ketu: "Ketu" }[graha] ?? graha;
}
