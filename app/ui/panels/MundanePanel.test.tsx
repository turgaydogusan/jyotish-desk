// Mundane harita paneli (yol haritası Plan 30, §4.13). Haritalar gerçek motorun ürettiği
// fikstürden gelir (`mundane.json`); beklenen satırlar o haritaların yazımıdır.
import { act, fireEvent, screen, within } from "@testing-library/react";
import { beforeEach, expect, test, vi } from "vitest";

vi.mock("../api", () => ({ api: { mundaneChart: vi.fn(), searchPlaces: vi.fn(), setAppPrefs: vi.fn() } }));

import { api, type Result } from "../api";
import type { AppPrefs, MundaneEvent, MundaneView } from "../bindings";
import { en } from "../i18n/en";
import { fr } from "../i18n/fr";
import { tr } from "../i18n/tr";
import { MODULE_PANELS, type Panel } from "../layout/model";
import { resetMundaneEvent, useMundaneEvent } from "../mundane/store";
import { fixture } from "../test/fixture";
import { mundaneFixture } from "../test/mundaneFixture";
import { renderWithStores } from "../test/render";
import { useLayoutStore } from "../view/store";
import { MundanePanel } from "./MundanePanel";

const MX = mundaneFixture();
const ok = (view: MundaneView): Result<MundaneView> => ({ status: "ok", data: view });

let setEvent: (e: MundaneEvent | null) => void;
function LivePanel() {
  const { active } = useLayoutStore();
  setEvent = useMundaneEvent(fixture().opened.chart_record.id).setEvent;
  return <MundanePanel panel={active.panels[0]} />;
}
/** Varsayılan: yer haritanın doğum yeridir (fikstürde bulunulan yer seçilmemiştir). */
function renderPanel(settings: Record<string, unknown> = { place: "chart" }, prefs: AppPrefs | null = fixture().prefs.prefs) {
  const panel: Panel = { id: "mu", kind: "mundane", x: 0, y: 0, w: 7, h: 24, settings };
  const layout = { schema_version: 1, active_layout_id: "user:t", layouts: [{ id: "user:t", name: "T", builtin: false, panels: [panel] }] };
  return renderWithStores(<LivePanel />, { layout, prefs });
}
const settle = () => act(async () => {});
const heading = () => document.querySelector("[data-mundane]")?.textContent;
const rows = () =>
  within(screen.getByRole("table"))
    .getAllByRole("row")
    .slice(1)
    .map((r) => [...r.querySelectorAll("th, td")].map((c) => c.textContent?.replace(/\s+/g, " ").trim()));

beforeEach(() => {
  for (const f of Object.values(api)) vi.mocked(f).mockReset();
  resetMundaneEvent();
  // Olay verilmezse varsayılan harita, verilirse tutulma haritası (olay isteğin olayıdır).
  vi.mocked(api.mundaneChart).mockImplementation(async (event) => ok(event === null ? mundaneFixture().default : { ...mundaneFixture().eclipse, event }));
});

test("without a place nothing is asked and the panel says how to pick one", () => {
  renderPanel({});
  expect(screen.getByRole("combobox", { name: "Yer" })).toHaveDisplayValue("Bulunulan yer");
  expect(screen.getAllByRole("note").some((n) => /Bulunulan yer seçilmedi/.test(n.textContent ?? ""))).toBe(true);
  expect(api.mundaneChart).not.toHaveBeenCalled();
  expect(screen.queryByRole("table")).toBeNull();
});

test("without an event this year's Mesha Sankranti is asked from Rust and drawn", async () => {
  renderPanel();
  await settle();
  const opened = fixture().opened;
  const { lat, lon } = opened.chart_record.birth.place;
  // Olay boştur: yılı ve anı Rust bulur. Yer adsız gider; ayar haritanın hesap ayarıdır.
  expect(vi.mocked(api.mundaneChart).mock.calls).toEqual([[null, { lat, lon, tz: opened.chart_record.birth.tz }, opened.chart.meta.settings]]);
  // 2026 Mesha Sankrantisi: 14 Nisan 04:02 UT, Delhi'de (+05:30) 09:32.
  expect(heading()).toBe("Sankranti · 2026-04-14 09:32 · New Delhi, Delhi, India");
  expect(screen.getByRole("note")).toHaveTextContent(/Olay seçilmedi: seçilen yerin bu yılki Mesha Sankrantisi/);
  expect(screen.queryByRole("button", { name: "Bu yılın Mesha Sankrantisine dön" })).toBeNull();
  // Tablo: lagna ve dokuz graha. Güneş Koç'un başındadır (0°00′, Ashwini).
  expect(within(screen.getByRole("table", { name: "Sankranti haritası: lagna ve grahalar" })).getAllByRole("columnheader").map((h) => h.textContent)).toEqual(["Graha", "Burç", "Derece", "Nakshatra", "Ev"]);
  const table = rows();
  expect(table).toHaveLength(10);
  expect(table[0]).toEqual(["Lagna", "İki", "0°06′", "Mrigashira", "1"]);
  expect(table[1]).toEqual(["Güneş", "Koç", "0°00′", "Ashwini", "11"]);
  expect(table[5]).toEqual(["Jüpiter", "İki", "22°39′", "Punarvasu", "1"]);
  // Düğümler hep retrodur ve işaret taşımaz; çizim adıyla okunur.
  expect(table[8][0]).toBe("Rahu");
  expect(screen.getByRole("group", { name: "Sankranti haritası" })).toHaveAttribute("data-style", "north");
});

test("a chosen event is asked with its kind and moment; the reset goes back to the default", async () => {
  renderPanel();
  await settle();
  const eclipse = MX.eclipse.event;
  act(() => setEvent(eclipse));
  await settle();
  expect(vi.mocked(api.mundaneChart).mock.calls.at(-1)![0]).toEqual(eclipse);
  // 8 Nisan 2024 18:17 UT; fikstürün ofseti Dallas'ınkidir (CDT): 13:17. Yer adı panelin yeridir.
  expect(heading()).toBe("Güneş tutulması · 2024-04-08 13:17 · New Delhi, Delhi, India");
  const table = rows();
  expect(table[1]).toEqual(["Güneş", "Bal", "25°12′", "Revati", "9"]);
  expect(table[2]).toEqual(["Ay", "Bal", "25°10′", "Revati", "9"]);
  // Retro graha işaretlidir ve sözle okunur (görünen "R", ekran okuyucuya "retro").
  expect(table[4]).toEqual(["Merkür Rretro", "Koç", "0°36′", "Ashwini", "10"]);
  expect(screen.queryByText(/Olay seçilmedi/)).toBeNull();

  fireEvent.click(screen.getByRole("button", { name: "Bu yılın Mesha Sankrantisine dön" }));
  await settle();
  expect(vi.mocked(api.mundaneChart).mock.calls.at(-1)![0]).toBeNull();
  expect(heading()).toMatch(/^Sankranti · 2026-04-14/);
});

test("while another event is read the last chart stays; a late answer for an earlier event is dropped", async () => {
  renderPanel();
  await settle();
  let resolve!: (r: Result<MundaneView>) => void;
  vi.mocked(api.mundaneChart).mockImplementationOnce(() => new Promise((r) => (resolve = r)));
  act(() => setEvent(MX.eclipse.event));
  await settle();
  // Yanıt gelene dek önceki harita yerindedir (tablo DOM'dan çıkmaz).
  expect(heading()).toMatch(/^Sankranti/);
  expect(rows()).toHaveLength(10);
  // Kullanıcı varsayılana döner; geç gelen tutulma yanıtı gösterilmez.
  act(() => setEvent(null));
  await settle();
  await act(async () => resolve(ok(mundaneFixture().eclipse)));
  expect(heading()).toMatch(/^Sankranti/);
});

test("an input error names its field in the interface language and can be retried", async () => {
  vi.mocked(api.mundaneChart).mockResolvedValueOnce({ status: "error", error: { code: "invalid_transit_input", params: { field: "moment" } } });
  renderPanel();
  await settle();
  expect(screen.getByRole("alert")).toHaveTextContent(/olayın anı/);
  expect(screen.queryByRole("table")).toBeNull();
  fireEvent.click(within(screen.getByRole("alert")).getByRole("button"));
  await settle();
  expect(screen.queryByRole("alert")).toBeNull();
  expect(rows()).toHaveLength(10);
});

test("the place choice and the chart style are panel settings; the home place is the default", async () => {
  // Bulunulan yer seçiliyse varsayılan odur.
  const prefs = { ...fixture().prefs.prefs, home_place: MX.place_eclipse } as AppPrefs;
  renderPanel({}, prefs);
  await settle();
  const { lat, lon } = MX.place_eclipse.place;
  expect(vi.mocked(api.mundaneChart).mock.calls[0][1]).toEqual({ lat, lon, tz: MX.place_eclipse.tz });
  expect(heading()).toMatch(/· Dallas$/);
  // Biçim seçimi panelin ayarıdır: çizim yeniden istenmeden değişir.
  const calls = vi.mocked(api.mundaneChart).mock.calls.length;
  fireEvent.change(screen.getByRole("combobox", { name: "Biçim" }), { target: { value: "south" } });
  await settle();
  expect(screen.getByRole("group", { name: "Sankranti haritası" })).toHaveAttribute("data-style", "south");
  expect(vi.mocked(api.mundaneChart).mock.calls).toHaveLength(calls);
});

test("the panel is in the catalog and its texts exist in the three languages", () => {
  expect(MODULE_PANELS.find((m) => m.kind === "mundane")).toEqual({ kind: "mundane", w: 7, h: 24 });
  expect([tr.panel.mundane, en.panel.mundane, fr.panel.mundane]).toEqual(["Mundane harita", "Mundane chart", "Thème mondial"]);
  for (const m of [tr, en, fr]) {
    expect(Object.keys(m.mundane.kind)).toEqual(["Sankranti", "NewMoon", "FullMoon", "SolarEclipse", "LunarEclipse"]);
    // Sankranti klasik terimdir: üç dilde aynı yazılır (K11).
    expect(m.mundane.kind.Sankranti).toBe("Sankranti");
    expect(Object.keys(m.mundane.field)).toEqual(["place", "moment"]);
  }
  expect([tr.mundane.open.label, en.mundane.open.label, fr.mundane.open.label]).toEqual(["Harita olarak aç", "Open as a chart", "Ouvrir comme thème"]);
});
