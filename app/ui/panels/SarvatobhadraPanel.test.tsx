import { act, fireEvent, screen, waitFor, within } from "@testing-library/react";
import { beforeEach, expect, test, vi } from "vitest";

vi.mock("../api", () => ({ api: { computeSarvatobhadra: vi.fn(), transitsAt: vi.fn() } }));

import { api, type Result } from "../api";
import type { Sarvatobhadra } from "../bindings";
import type { Panel } from "../layout/model";
import { setLanguage } from "../i18n";
import { fixture, unknownTimeOpened } from "../test/fixture";
import { renderWithStores } from "../test/render";
import { sarvatobhadraFixture } from "../test/sarvatobhadraFixture";
import { browserTimeZone, formatMoment } from "../transit/store";
import { SarvatobhadraPanel } from "./SarvatobhadraPanel";

const panel: Panel = { id: "sb", kind: "sarvatobhadra", x: 0, y: 0, w: 9, h: 22, settings: {} };
const MOMENT = fixture().transit.snapshot.jd_ut ?? 0;
const when = () => formatMoment(fixture().transit.utc, "tr", browserTimeZone());

/** Fikstürün geçişli raporu, deponun anına taşınmış (an Rust'a olduğu gibi gider). */
function atMoment(jd: number | null): Sarvatobhadra {
  const f = sarvatobhadraFixture();
  if (jd === null) return f.natal;
  return { ...f.with_transit, transit_jd_ut: jd };
}

const ok = (data: Sarvatobhadra): Result<Sarvatobhadra> => ({ status: "ok", data });

/** Izgaranın işaretli hücreleri: [nakshatra numarası, yön], numaraya göre sıralı. */
function marks(): [string, string][] {
  return [...screen.getByRole("table").querySelectorAll("td[data-vedha]")]
    .map((cell): [string, string] => [(cell as HTMLElement).dataset.nakshatra ?? "", (cell as HTMLElement).dataset.vedha ?? ""])
    .sort((a, b) => Number(a[0]) - Number(b[0]));
}

/** Bir hücrenin içindeki graha düğmelerinin kısa sözü. */
function grahasIn(nakshatra: number): string[] {
  const cell = screen.getByRole("table").querySelector(`td[data-nakshatra="${nakshatra}"]`);
  return cell === null ? [] : [...cell.querySelectorAll("button")].map((b) => b.textContent ?? "");
}

beforeEach(() => {
  vi.mocked(api.computeSarvatobhadra).mockReset();
  vi.mocked(api.computeSarvatobhadra).mockImplementation(async (_input, jd) => ok(atMoment(jd)));
  vi.mocked(api.transitsAt).mockReset();
  vi.mocked(api.transitsAt).mockImplementation(async () => ({ status: "ok", data: fixture().transit }));
});

test("without an open chart nothing is requested", () => {
  renderWithStores(<SarvatobhadraPanel panel={panel} />, { opened: null });
  expect(screen.getByText("Açık harita yok.")).toBeInTheDocument();
  expect(api.computeSarvatobhadra).not.toHaveBeenCalled();
});

test("the nine natal and the nine transit grahas sit in their own cells", async () => {
  renderWithStores(<SarvatobhadraPanel panel={panel} />);
  await screen.findByText(`Geçiş anı: ${when()}`);
  const opened = fixture().opened;
  const input = { jd_ut: 2451545, lat: 28.6139, lon: 77.209, settings: opened.chart.meta.settings, time_known: true, lagna_number: null };
  // İlk istek transit anı gelmeden (yalnızca doğum yerleşimi), ikincisi anla yapılır.
  expect(vi.mocked(api.computeSarvatobhadra).mock.calls).toEqual([
    [input, null],
    [input, MOMENT],
  ]);
  // Delhi 2000-01-01: doğum Ay'ı Swati (15), Jüpiter Ashwini (1); geçişte Ay Krittika (3) ve
  // Merkür doğum Ay'ının hücresindedir.
  expect(grahasIn(15)).toEqual(["Ay", "Me"]);
  expect(grahasIn(1)).toEqual(["Jü"]);
  expect(grahasIn(3)).toEqual(["Ay"]);
  expect(screen.getByText("Yöntem: sarvatobhadra.grid_v2")).toBeInTheDocument();
  expect(screen.getByText(/^Doğrulanmamış tablo:/)).toBeInTheDocument();
  expect(screen.queryByText(/Doğum saati bilinmiyor/)).toBeNull();
});

test("the selected graha is the Moon and its three vedha cells are marked and written out", async () => {
  renderWithStores(<SarvatobhadraPanel panel={panel} />);
  await screen.findByText(`Geçiş anı: ${when()}`);
  expect(screen.getByLabelText("Vedha çizgisi")).toHaveValue("Moon");
  // Geçiş Ay'ı Krittika'dadır (3): karşısı Shravana (23), sağı Bharani (2), solu
  // Vishakha'dır (16). Sol köşegen altı iç hücreden geçer ve onlar da işaretlenir.
  expect(marks()).toEqual([
    ["2", "Right"],
    ["16", "Left"],
    ["23", "Front"],
  ]);
  expect(screen.getByRole("table").querySelectorAll("td[data-vedha-path]")).toHaveLength(6);
  expect(screen.getByText("Ay (Krittika) vedha veriyor: karşı vedha Shravana; sağ vedha Bharani; sol vedha Vishakha")).toBeInTheDocument();
  // Vurulan hücrelerde doğum Satürnü (Bharani) ile Ketu'su (Shravana) vardır ve adları
  // sabitlenebilir.
  const struck = screen.getByText(/^Vurulan doğum grahaları:/);
  expect(within(struck).getByRole("button", { name: "Satürn" })).toBeInTheDocument();
  expect(within(struck).getByRole("button", { name: "Ketu" })).toBeInTheDocument();
});

test("another graha changes the marks and its own diagonals", async () => {
  renderWithStores(<SarvatobhadraPanel panel={panel} />);
  await screen.findByText(`Geçiş anı: ${when()}`);
  fireEvent.change(screen.getByLabelText("Vedha çizgisi"), { target: { value: "Saturn" } });
  // Geçiş Satürnü Uttara Bhadrapada'dadır (27): karşısı Hasta (13), sağı Purva Ashadha (20),
  // solu Ardra'dır (6); iki köşegenin yolu üçer hücredir.
  expect(marks()).toEqual([
    ["6", "Left"],
    ["13", "Front"],
    ["20", "Right"],
  ]);
  expect(screen.getByRole("table").querySelectorAll("td[data-vedha-path]")).toHaveLength(6);
  expect(screen.getByText("Satürn (Uttara Bhadrapada) vedha veriyor: karşı vedha Hasta; sağ vedha Purva Ashadha; sol vedha Ardra")).toBeInTheDocument();
  const struck = screen.getByText(/^Vurulan doğum grahaları:/);
  expect(within(struck).getByRole("button", { name: "Güneş" })).toBeInTheDocument();
});

test("a node gives vedha like the others", async () => {
  renderWithStores(<SarvatobhadraPanel panel={panel} />);
  await screen.findByText(`Geçiş anı: ${when()}`);
  fireEvent.change(screen.getByLabelText("Vedha çizgisi"), { target: { value: "Rahu" } });
  // Geçiş Rahu'su Dhanishta'dadır (24): karşısı Vishakha (16), sağı Shravana (23), solu
  // Ashlesha'dır (9).
  expect(marks()).toEqual([
    ["9", "Left"],
    ["16", "Front"],
    ["23", "Right"],
  ]);
  expect(screen.getByText("Rahu (Dhanishta) vedha veriyor: karşı vedha Vishakha; sağ vedha Shravana; sol vedha Ashlesha")).toBeInTheDocument();
});

test("a new transit moment is read again while the grid stays in place", async () => {
  renderWithStores(<SarvatobhadraPanel panel={panel} />);
  await screen.findByText(`Geçiş anı: ${when()}`);
  const later = fixture().transit;
  later.snapshot.jd_ut = MOMENT + 30;
  later.utc = "2026-12-25T10:00:00Z";
  vi.mocked(api.transitsAt).mockImplementation(async () => ({ status: "ok", data: later }));
  let resolve: (r: Result<Sarvatobhadra>) => void = () => {};
  vi.mocked(api.computeSarvatobhadra).mockImplementation(() => new Promise((r) => (resolve = r)));
  fireEvent.change(screen.getByLabelText("Tarih"), { target: { value: "2026-12-25" } });
  fireEvent.change(screen.getByLabelText("Saat"), { target: { value: "13:00" } });
  fireEvent.click(screen.getByRole("button", { name: "Uygula" }));
  await waitFor(() => expect(vi.mocked(api.computeSarvatobhadra).mock.calls.at(-1)?.[1]).toBe(later.snapshot.jd_ut));
  // Yanıt beklenirken ızgara durur; an yazılmaz, çünkü gösterilen yerleşim eski andır.
  expect(grahasIn(3)).toEqual(["Ay"]);
  expect(screen.getByText("Geçiş yerleşimi okunuyor")).toBeInTheDocument();
  const next = atMoment(later.snapshot.jd_ut);
  next.transit![1].nakshatra = 5;
  next.transit![1].cell = { row: 1, col: 4 };
  await act(async () => resolve(ok(next)));
  await waitFor(() => expect(grahasIn(5)).toEqual(["Ay"]));
  expect(screen.getByText(`Geçiş anı: ${formatMoment(later.utc, "tr", browserTimeZone())}`)).toBeInTheDocument();
});

test("without a transit moment only the natal placement is drawn, with no vedha", async () => {
  vi.mocked(api.transitsAt).mockImplementation(async () => ({ status: "error", error: { code: "invalid_julian_day", params: { jd: "1" } } }));
  renderWithStores(<SarvatobhadraPanel panel={panel} />);
  await screen.findByText("Geçiş anı yok: yalnızca doğum yerleşimi.");
  expect(grahasIn(15)).toEqual(["Ay"]);
  expect(marks()).toEqual([]);
  expect(vi.mocked(api.computeSarvatobhadra).mock.calls.every((c) => c[1] === null)).toBe(true);
});

test("unknown birth time carries a notice; a report error is retried", async () => {
  const approximate = { ...sarvatobhadraFixture().natal, approximate: true };
  vi.mocked(api.computeSarvatobhadra).mockImplementation(async () => ok(approximate));
  const first = renderWithStores(<SarvatobhadraPanel panel={panel} />, { opened: unknownTimeOpened() });
  await screen.findByRole("table");
  expect(vi.mocked(api.computeSarvatobhadra).mock.calls[0][0].time_known).toBe(false);
  expect(screen.getByText(/Doğum saati bilinmiyor/)).toBeInTheDocument();
  first.unmount();

  vi.mocked(api.computeSarvatobhadra).mockReset();
  // İki istek gider (anlı ve ansız): ikisi de hata verir, panel kurtarma eylemini gösterir.
  vi.mocked(api.computeSarvatobhadra).mockImplementationOnce(async () => ({ status: "error", error: { code: "engine_stopped", params: {} } }));
  vi.mocked(api.computeSarvatobhadra).mockImplementationOnce(async () => ({ status: "error", error: { code: "engine_stopped", params: {} } }));
  vi.mocked(api.computeSarvatobhadra).mockImplementation(async (_input, jd) => ok(atMoment(jd)));
  renderWithStores(<SarvatobhadraPanel panel={panel} />);
  const alert = await screen.findByRole("alert");
  expect(screen.queryByRole("table")).toBeNull();
  fireEvent.click(within(alert).getByRole("button", { name: "Yeniden dene" }));
  await screen.findByRole("table");
  expect(screen.queryByRole("alert")).toBeNull();
});

test("the unverified-table notice and the vedha sentence follow the language; the letters do not", async () => {
  await setLanguage("en");
  const first = renderWithStores(<SarvatobhadraPanel panel={panel} />);
  await screen.findByRole("table");
  expect(screen.getByText(/^Unverified table:/)).toBeInTheDocument();
  expect(screen.getByText("Moon (Krittika) gives vedha: front vedha Shravana; right vedha Bharani; left vedha Vishakha")).toBeInTheDocument();
  // Hücredeki harf çevrilmez (K11): ünlü dizisi üç dilde aynıdır.
  expect(screen.getByRole("table").querySelector('td[data-kind="vowel"] .sbc-text')?.textContent).toBe("a");
  first.unmount();

  await setLanguage("fr");
  renderWithStores(<SarvatobhadraPanel panel={panel} />);
  await screen.findByRole("table");
  expect(screen.getByText(/^Table non vérifiée :/)).toBeInTheDocument();
  expect(screen.getByText("Lune (Krittika) donne un vedha : vedha de face Shravana; vedha de droite Bharani; vedha de gauche Vishakha")).toBeInTheDocument();
  expect(screen.getByRole("table").querySelector('td[data-kind="vowel"] .sbc-text')?.textContent).toBe("a");
  await setLanguage("tr");
  expect(screen.getByText(/^Doğrulanmamış tablo:/)).toBeInTheDocument();
});

test("the grid sits in a focusable box named by its caption", async () => {
  renderWithStores(<SarvatobhadraPanel panel={panel} />);
  const table = await screen.findByRole("table");
  const box = screen.getByRole("group", { name: /^Sarvatobhadra ızgarası:/ });
  expect(box).toHaveAttribute("tabindex", "0");
  // Kabın adı tablonun başlığıdır: ad iki kez yazılmaz.
  expect(box.getAttribute("aria-labelledby")).toBe(table.querySelector("caption")?.id);
});

test("the panel's notices are announced as notes, like the ones in the sibling panels", async () => {
  const approximate = { ...sarvatobhadraFixture().natal, approximate: true };
  vi.mocked(api.computeSarvatobhadra).mockImplementation(async () => ok(approximate));
  renderWithStores(<SarvatobhadraPanel panel={panel} />, { opened: unknownTimeOpened() });
  await screen.findByRole("table");
  expect(screen.getAllByRole("note").map((note) => note.textContent)).toEqual([expect.stringMatching(/^Doğrulanmamış tablo:/), expect.stringMatching(/^Doğum saati bilinmiyor/)]);
});

test("without a transit moment the graha selector says it cannot be used but keeps its place in the focus order", async () => {
  const usable = renderWithStores(<SarvatobhadraPanel panel={panel} />);
  await screen.findByText(`Geçiş anı: ${when()}`);
  // Seçici kullanılabilirken açıklaması yoktur: ekran okuyucu gereksiz söz duymaz.
  expect(screen.getByLabelText("Vedha çizgisi")).toHaveAccessibleDescription("");
  usable.unmount();

  vi.mocked(api.transitsAt).mockImplementation(async () => ({ status: "error", error: { code: "invalid_julian_day", params: { jd: "1" } } }));
  renderWithStores(<SarvatobhadraPanel panel={panel} />);
  await screen.findByText("Geçiş anı yok: yalnızca doğum yerleşimi.");
  const select = screen.getByLabelText("Vedha çizgisi");
  expect(select).toHaveAttribute("aria-disabled", "true");
  expect(select).not.toBeDisabled();
  // Kapatılmanın nedeni de duyurulur: `aria-disabled` tek başına sessizdir.
  expect(select).toHaveAccessibleDescription("Geçiş anı yok: yalnızca doğum yerleşimi.");
  select.focus();
  expect(select).toHaveFocus();
  // Seçim değişse de işaret çıkmaz: vedha verecek geçiş grahası yoktur.
  fireEvent.change(select, { target: { value: "Saturn" } });
  expect(marks()).toEqual([]);
});
