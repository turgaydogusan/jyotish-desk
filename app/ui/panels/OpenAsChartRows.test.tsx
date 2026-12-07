// "Harita olarak aç" seçicisinin iki kaynağı (yol haritası Plan 30, §4.13): olay aramasının yeni
// ay, dolunay ve tutulma satırları ile Sankranti listesinin girişleri. Ayrı dosyadır:
// `EventSearchPanel.test.tsx` ve `SankrantiPanel.test.tsx` var olan davranışı sabitler.
import { act, fireEvent, screen, within } from "@testing-library/react";
import { beforeEach, expect, test, vi } from "vitest";

vi.mock("../api", () => ({ api: { eventSearch: vi.fn(), eventSearchCancel: vi.fn(), sankrantiList: vi.fn(), searchPlaces: vi.fn(), setAppPrefs: vi.fn() } }));

import { api } from "../api";
import type { MundaneEvent } from "../bindings";
import type { Panel } from "../layout/model";
import { resetMundaneEvent, useMundaneEvent } from "../mundane/store";
import { useSession } from "../session/store";
import { eclipseFixture } from "../test/eclipseFixture";
import { fixture } from "../test/fixture";
import { renderWithStores } from "../test/render";
import { sankrantiFixture } from "../test/sankrantiFixture";
import { useLayoutStore } from "../view/store";
import { EventSearchPanel } from "./EventSearchPanel";
import { SankrantiPanel } from "./SankrantiPanel";

const FX = fixture();
const ECL = eclipseFixture();
const SX = sankrantiFixture();
const CHART_UUID = FX.opened.chart_record.uuid;
let openSource: ReturnType<typeof useSession>["open"];

function Probe() {
  const { event } = useMundaneEvent(CHART_UUID);
  const { active } = useLayoutStore();
  return <output data-testid="probe" data-event={JSON.stringify(event)} data-panels={active.panels.map((p) => p.kind).join(",")} />;
}
const chosen = () => JSON.parse(screen.getByTestId("probe").getAttribute("data-event")!) as MundaneEvent | null;
const panels = () => screen.getByTestId("probe").getAttribute("data-panels");

function LivePanel({ kind }: { kind: "event_search" | "sankranti" }) {
  openSource = useSession().open;
  const { active } = useLayoutStore();
  const panel = active.panels.find((p) => p.kind === kind)!;
  return (
    <>
      {kind === "event_search" ? <EventSearchPanel panel={panel} /> : <SankrantiPanel panel={panel} />}
      <Probe />
    </>
  );
}
function renderPanel(kind: "event_search" | "sankranti", settings: Record<string, unknown>) {
  const panel: Panel = { id: "p", kind, x: 0, y: 0, w: 7, h: 18, settings };
  const layout = { schema_version: 1, active_layout_id: "user:t", layouts: [{ id: "user:t", name: "T", builtin: false, panels: [panel] }] };
  return renderWithStores(<LivePanel kind={kind} />, { layout, opened: fixture().opened, prefs: FX.prefs.prefs });
}
const settle = () => act(async () => {});
const chooser = () => screen.getByRole("combobox", { name: "Harita olarak aç" });
const options = () => within(chooser()).getAllByRole("option").map((o) => o.textContent);

beforeEach(() => {
  for (const f of Object.values(api)) vi.mocked(f).mockReset();
  vi.mocked(api.eventSearchCancel).mockResolvedValue({ status: "ok", data: null });
  resetMundaneEvent();
});

test("the event search offers its new moons, full moons and eclipses as charts", async () => {
  vi.mocked(api.eventSearch).mockResolvedValue({ status: "ok", data: ECL.year });
  renderPanel("event_search", { kinds: ["NewMoon", "FullMoon", "SolarEclipse", "LunarEclipse"], grahas: [] });
  // Arama yapılmadan seçici yoktur.
  expect(screen.queryByRole("combobox", { name: "Harita olarak aç" })).toBeNull();
  fireEvent.click(screen.getByRole("button", { name: "Ara" }));
  await settle();
  // Fikstürün 29 satırının hepsi açılabilir türdendir; seçenekler satır sırasındadır ve
  // tutulmanın türünü de yazar.
  const all = options();
  expect(all).toHaveLength(ECL.year.events.length);
  expect(all.filter((o) => o?.includes("tutulması"))).toEqual([
    "2024-03-25 10:12 · Ay tutulması (yarı gölge)",
    "2024-04-08 21:17 · Güneş tutulması (tam)",
    "2024-09-18 05:44 · Ay tutulması (parçalı)",
    "2024-10-02 21:45 · Güneş tutulması (halka biçimli)",
  ]);
  // Seçilen olay türü ve anıyla depoya yazılır; panel düzene eklenir.
  const at = ECL.year.events.findIndex((e) => e.event.kind === "SolarEclipse");
  fireEvent.change(chooser(), { target: { value: String(at) } });
  fireEvent.click(screen.getByRole("button", { name: "Aç" }));
  expect(chosen()).toEqual({ kind: "SolarEclipse", jd_ut: ECL.year.events[at].event.jd_ut });
  expect(panels()).toBe("event_search,mundane");
  // Yeni ay satırı yeni ay olarak açılır.
  const moon = ECL.year.events.findIndex((e) => e.event.kind === "NewMoon");
  fireEvent.change(chooser(), { target: { value: String(moon) } });
  fireEvent.click(screen.getByRole("button", { name: "Aç" }));
  expect(chosen()).toEqual({ kind: "NewMoon", jd_ut: ECL.year.events[moon].event.jd_ut });
});

test("rows of other kinds are not offered: an ingress search has no chooser", async () => {
  // Fikstürün Delhi araması: burç girişleri, dönüşler, kavuşumlar, yeni ay ve dolunaylar,
  // doğuma göre olaylar. Yalnızca yeni ay ve dolunay satırları seçenek olur.
  vi.mocked(api.eventSearch).mockResolvedValue({ status: "ok", data: FX.search.events });
  renderPanel("event_search", {});
  fireEvent.click(screen.getByRole("button", { name: "Ara" }));
  await settle();
  const moons = FX.search.events.events.filter((e) => e.event.kind === "NewMoon" || e.event.kind === "FullMoon");
  expect(moons.length).toBeGreaterThan(0);
  expect(options()).toHaveLength(moons.length);
  expect(options().every((o) => /· (Yeni ay|Dolunay)$/.test(o ?? ""))).toBe(true);

  // Hiç açılabilir satır yoksa seçici çizilmez.
  const none = { ...FX.search.events, events: FX.search.events.events.filter((e) => e.event.kind === "SignIngress") };
  vi.mocked(api.eventSearch).mockResolvedValue({ status: "ok", data: none });
  fireEvent.click(screen.getByRole("button", { name: "Ara" }));
  await settle();
  expect(none.events.length).toBeGreaterThan(0);
  expect(screen.queryByRole("combobox", { name: "Harita olarak aç" })).toBeNull();
});

test("the Sankranti list offers its twelve ingresses as charts", async () => {
  vi.mocked(api.sankrantiList).mockResolvedValue({ status: "ok", data: SX.list });
  renderPanel("sankranti", { place: "chart" });
  await settle();
  const all = options();
  expect(all).toHaveLength(12);
  // Yılın ilk girişi Oğlak'tır (14 Ocak, Delhi saatiyle 15:07); Koç girişi dördüncü satırdır.
  expect(all[0]).toBe("2026-01-14 15:07 · Oğl");
  expect(all[3]).toMatch(/^2026-04-14 \d\d:\d\d · Koç$/);
  fireEvent.change(chooser(), { target: { value: "3" } });
  fireEvent.click(screen.getByRole("button", { name: "Aç" }));
  expect(chosen()).toEqual({ kind: "Sankranti", jd_ut: SX.list.rows[3].sankranti.jd_ut });
  expect(panels()).toBe("sankranti,mundane");
});

test.each(["event_search", "sankranti"] as const)("%s does not offer a previous chart's rows after source ID reuse", async (kind) => {
  vi.mocked(api.eventSearch).mockResolvedValueOnce({ status: "ok", data: ECL.year });
  vi.mocked(api.sankrantiList).mockResolvedValueOnce({ status: "ok", data: SX.list }).mockImplementationOnce(() => new Promise(() => {}));
  renderPanel(kind, { place: "chart", kinds: ["SolarEclipse"], grahas: [] });
  if (kind === "event_search") fireEvent.click(screen.getByRole("button", { name: "Ara" }));
  await settle();
  expect(chooser()).toBeVisible();

  const opened = fixture().opened;
  const client = { ...opened.client, id: opened.client.id + 1 };
  await act(async () => openSource({
    ...opened,
    client,
    chart_record: { ...opened.chart_record, client_id: client.id, uuid: "00000000-0000-4000-8000-000000000250" },
  }));
  expect(screen.queryByRole("combobox", { name: "Harita olarak aç" })).toBeNull();
});
