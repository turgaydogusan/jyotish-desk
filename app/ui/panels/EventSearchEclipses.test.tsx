// Olay aramasının tutulma satırları (yol haritası Plan 30, §4.12). Ayrı dosyadır:
// `EventSearchPanel.test.tsx` eşzamanlı planlarla paylaşılır. Satırlar gerçek motorun ürettiği
// fikstürden gelir (`eclipses.json`); beklenen metinler o fikstürün olgularının yazımıdır.
import { act, fireEvent, screen, within } from "@testing-library/react";
import { beforeEach, expect, test, vi } from "vitest";

vi.mock("../api", () => ({ api: { eventSearch: vi.fn(), eventSearchCancel: vi.fn(), searchPlaces: vi.fn(), setAppPrefs: vi.fn() } }));

import { api, type Result } from "../api";
import { ECLIPSE_NATAL_ORB_DEG, type EventSearchView } from "../bindings";
import { en } from "../i18n/en";
import { fr } from "../i18n/fr";
import { tr } from "../i18n/tr";
import type { Panel } from "../layout/model";
import { eclipseFixture } from "../test/eclipseFixture";
import { fixture } from "../test/fixture";
import { renderWithStores } from "../test/render";
import { useLayoutStore } from "../view/store";
import { eclipseOf, formatMagnitude } from "./EclipseFacts";
import { EventSearchPanel } from "./EventSearchPanel";

const FX = fixture();
const ECL = eclipseFixture();
const ok = (view: EventSearchView): Result<EventSearchView> => ({ status: "ok", data: view });

function LivePanel() {
  const { active } = useLayoutStore();
  return <EventSearchPanel panel={active.panels[0]} />;
}
function renderPanel(settings: Record<string, unknown> = {}) {
  const panel: Panel = { id: "es", kind: "event_search", x: 0, y: 0, w: 7, h: 18, settings };
  const layout = { schema_version: 1, active_layout_id: "user:t", layouts: [{ id: "user:t", name: "T", builtin: false, panels: [panel] }] };
  return renderWithStores(<LivePanel />, { layout, opened: fixture().opened, prefs: FX.prefs.prefs });
}
const run = () => screen.getByRole("button", { name: "Ara" });
const settle = () => act(async () => {});
/** Tutulma satırları: [olay hücresinin ilk satırı, olgu listesi, yer hücresi]. */
const eclipseRows = () =>
  within(screen.getByRole("table", { name: "Olaylar" }))
    .getAllByRole("row")
    .slice(1)
    .filter((r) => r.getAttribute("data-event")?.endsWith("Eclipse"))
    .map((r) => {
      const [event, where] = Array.from(r.querySelectorAll("td"));
      return { label: event.firstChild?.textContent, facts: Array.from(event.querySelectorAll("li")).map((li) => li.textContent), where: where.textContent };
    });
async function search(view: EventSearchView, settings: Record<string, unknown>) {
  vi.mocked(api.eventSearch).mockResolvedValue(ok(view));
  renderPanel(settings);
  fireEvent.click(run());
  await settle();
}

beforeEach(() => {
  for (const f of Object.values(api)) vi.mocked(f).mockReset();
  vi.mocked(api.eventSearchCancel).mockResolvedValue({ status: "ok", data: null });
});

test("the two eclipse kinds are offered and need neither grahas nor a default change", async () => {
  vi.mocked(api.eventSearch).mockResolvedValue(ok(ECL.year));
  renderPanel({ kinds: ["SolarEclipse", "LunarEclipse"], grahas: [] });
  const form = screen.getByRole("form", { name: "Olay araması ayarları" });
  const kinds = within(within(form).getByRole("group", { name: "Olay türleri" })).getAllByRole("checkbox");
  // On bir tür; son ikisi tutulmalardır ve seçilidir.
  expect(kinds).toHaveLength(11);
  expect(kinds.slice(-2).map((c) => [c.parentElement?.textContent, (c as HTMLInputElement).checked])).toEqual([
    ["Güneş tutulması", true],
    ["Ay tutulması", true],
  ]);
  // Graha seçilmeden aranabilir.
  expect(run()).not.toHaveAttribute("aria-disabled");
  fireEvent.click(run());
  await settle();
  const spec = vi.mocked(api.eventSearch).mock.calls[0][0];
  expect(spec).toMatchObject({ kinds: ["SolarEclipse", "LunarEclipse"], grahas: [] });
  // Açık haritanın doğum verisi yakınlık olguları için gönderilir.
  expect(spec.natal).not.toBeNull();
});

test("without an eclipse kind the birth data is still sent only for the kinds that need it", async () => {
  vi.mocked(api.eventSearch).mockResolvedValue(ok(FX.search.events));
  renderPanel({ kinds: ["NewMoon"], grahas: [] });
  fireEvent.click(run());
  await settle();
  expect(vi.mocked(api.eventSearch).mock.calls[0][0].natal).toBeNull();
  // Fikstürün tutulmasız aramasında yöntem satırı tutulmadan söz etmez.
  expect(screen.queryByText(/yakınlık orbu/)).toBeNull();
});

test("an eclipse row names the type, places the Sun and the Moon and says whether it is seen", async () => {
  // İstanbul 2024 (fikstür): 25 Mart yarı gölge ay tutulması ve 8 Nisan tam güneş tutulması
  // görünmez; 18 Eylül parçalı ay tutulması görünür (yerel en büyük evre 05:44, büyüklük 0,09);
  // 2 Ekim halka biçimli güneş tutulması görünmez. Yerler: 8 Nisan'da Güneş ve Ay Balık'ta,
  // Revati'de; 2 Ekim'de Başak'ta, Hasta'da. Burç, öteki satırlardaki gibi kısa adıyla yazılır.
  await search(ECL.year, { kinds: ["NewMoon", "FullMoon", "SolarEclipse", "LunarEclipse"], grahas: [] });
  expect(eclipseRows()).toEqual([
    { label: "Ay tutulması (yarı gölge)", facts: ["Seçilen yerden görünmez"], where: "Güneş: Bal · Uttara Bhadrapada; Ay: Baş · Hasta" },
    { label: "Güneş tutulması (tam)", facts: ["Seçilen yerden görünmez"], where: "Güneş: Bal · Revati; Ay: Bal · Revati" },
    { label: "Ay tutulması (parçalı)", facts: ["Seçilen yerden görünür: yerel en büyük evre 05:44, büyüklük 0,09"], where: "Güneş: Baş · Uttara Phalguni; Ay: Bal · Purva Bhadrapada" },
    { label: "Güneş tutulması (halka biçimli)", facts: ["Seçilen yerden görünmez"], where: "Güneş: Baş · Hasta; Ay: Baş · Hasta" },
  ]);
  // Öteki satırlar değişmez: yeni ay ve dolunay satırında olgu listesi yoktur; sütun eklenmez.
  const table = screen.getByRole("table", { name: "Olaylar" });
  expect(within(table).getAllByRole("columnheader")).toHaveLength(3);
  expect(table.querySelectorAll('tr[data-event="NewMoon"] li, tr[data-event="FullMoon"] li')).toHaveLength(0);
  expect(table.querySelectorAll("tr[data-event]")).toHaveLength(ECL.year.events.length);
  // Yöntem satırı orbu Rust'ın sabitinden yazar.
  expect(ECLIPSE_NATAL_ORB_DEG).toBe(3);
  expect(screen.getByText("Tutulma satırının anı en büyük evredir; görünüm seçilen yer içindir; doğum grahalarına yakınlık orbu 3°.")).toBeInTheDocument();
});

test("a visible solar eclipse gives the local maximum and the magnitude; natal grahas near it are listed", async () => {
  // Dallas, 8 Nisan 2024 (fikstür): tam tutulma görünür; yerel en büyük evre 13:42 (CDT),
  // büyüklük 1,02. Doğum Güneş'i tutulma noktasına 0°06′ uzaktadır.
  await search(ECL.seen, { kinds: ["NewMoon", "FullMoon", "SolarEclipse", "LunarEclipse"], grahas: [] });
  expect(eclipseRows()).toEqual([
    {
      label: "Güneş tutulması (tam)",
      facts: ["Seçilen yerden görünür: yerel en büyük evre 13:42, büyüklük 1,02", "Doğum Güneş: tutulma noktasına 0°06′"],
      where: "Güneş: Bal · Revati; Ay: Bal · Revati",
    },
  ]);
});

test("a lunar contact names the end of the axis; a penumbral sight and a fallback position are said", async () => {
  // Elle kurulan olgu (fikstürün Eylül tutulmasından): Ay yalnızca yarı gölgede görünür, iki
  // yakınlık vardır ve konum yedek ephemeris'tendir.
  const view = eclipseFixture().year;
  const lunar = view.eclipses[2];
  lunar.local = { visible: true, max_jd_ut: lunar.facts.max_jd_ut, magnitude: null };
  lunar.contacts = [
    { graha: "Mars", luminary: "Moon", separation_deg: 1.75 },
    { graha: "Saturn", luminary: "Sun", separation_deg: 3 },
  ];
  lunar.facts.low_precision = true;
  await search(view, { kinds: ["SolarEclipse", "LunarEclipse"], grahas: [] });
  expect(eclipseRows()[2].facts).toEqual([
    "Seçilen yerden görünür: yerel en büyük evre 05:44 (Ay yalnızca yarı gölgede)",
    "Doğum Mars: tutulmanın Ay ucuna 1°45′",
    "Doğum Satürn: tutulmanın Güneş ucuna 3°00′",
    "Güneş veya Ay yedek ephemeris ile hesaplandı.",
  ]);
});

test("unknown local visibility keeps the eclipse type and is not reported as hidden", async () => {
  const view = eclipseFixture().year;
  view.eclipses[1].local = null;
  view.eclipses[1].local_max = null;
  await search(view, { kinds: ["SolarEclipse", "LunarEclipse"], grahas: [] });
  expect(eclipseRows()[1]).toMatchObject({
    label: "Güneş tutulması (tam)",
    facts: ["Yerel görünürlük belirlenemedi"],
  });
});

test.each([
  ["visible", "Seçilen yerden görünür: yerel en büyük evre 04:40, büyüklük 0,09"],
  ["unknown", "Yerel görünürlük belirlenemedi"],
] as const)("the row, transit button and chart chooser use the exact global minute (%s)", async (visibility, sight) => {
  const view = eclipseFixture().year;
  const september = view.eclipses[2];
  const row = view.events.find(({ event }) => event.kind === "LunarEclipse" && event.jd_ut === september.facts.max_jd_ut)!;
  // 28,9269° doğuda kesirli yerel ortalama saat: yuvarlanmış ofset 04:39 gösterir.
  const minute = "2024-09-18 04:40";
  const eclipse = {
    ...september,
    global_wall_minute: minute,
    local: visibility === "visible" ? september.local : null,
    local_max: visibility === "visible" ? { wall_minute: minute, different_date: false } : null,
  };
  await search(
    { ...view, events: [{ ...row, offset_secs: 6_942 }], eclipses: [eclipse] },
    { kinds: ["LunarEclipse"], grahas: [] },
  );
  const button = within(screen.getByRole("rowheader")).getByRole("button");
  expect.soft(button).toHaveTextContent(minute);
  expect.soft(button).toHaveAccessibleName(`${minute}: transit tarihini bu ana götür`);
  expect.soft(screen.getByRole("combobox", { name: "Harita olarak aç" })).toHaveDisplayValue(`${minute} · Ay tutulması (parçalı)`);
  expect(eclipseRows()[0].facts).toEqual([sight]);
});

test.each([
  ["2024-04-07T03:10:00Z", "2024-04-06 23:10", false, "23:10"],
  ["2024-04-07T04:10:00Z", "2024-04-07 00:10", true, "2024-04-07 00:10"],
])("the local maximum uses its own wall minute and date at %s", async (instant, wall_minute, different_date, shown) => {
  // Santiago'da 03:00 UTC'de UTC−3'ten UTC−4'e dönülür.
  const jd = (iso: string) => 2_440_587.5 + Date.parse(iso) / 86_400_000;
  const view = eclipseFixture().year;
  const row = view.events.find(({ event }) => event.kind === "SolarEclipse")!;
  const eclipse = view.eclipses[1];
  row.event.jd_ut = jd("2024-04-07T02:50:00Z");
  row.offset_secs = -10_800;
  eclipse.facts.max_jd_ut = row.event.jd_ut;
  eclipse.global_wall_minute = "2024-04-06 23:50";
  eclipse.local = { visible: true, max_jd_ut: jd(instant), magnitude: 0.5 };
  eclipse.local_max = { wall_minute, different_date };
  await search({ ...view, events: [row], eclipses: [eclipse] }, { kinds: ["SolarEclipse"], grahas: [] });
  expect(within(screen.getByRole("rowheader")).getByRole("button")).toHaveTextContent("2024-04-06 23:50");
  expect(eclipseRows()[0].facts).toEqual([`Seçilen yerden görünür: yerel en büyük evre ${shown}, büyüklük 0,50`]);
});

test("a row without facts keeps its plain name and the place of the Moon", async () => {
  // Olgusu gelmeyen tutulma satırı (ör. kesilen liste): tür yazılmaz, satır yeni ay gibi çizilir.
  const view = eclipseFixture().year;
  view.eclipses = [];
  await search(view, { kinds: ["SolarEclipse", "LunarEclipse"], grahas: [] });
  const rows = eclipseRows();
  expect(rows.map((r) => r.label)).toEqual(["Ay tutulması", "Güneş tutulması", "Ay tutulması", "Güneş tutulması"]);
  expect(rows.every((r) => r.facts.length === 0)).toBe(true);
  expect(rows[1].where).toBe("Bal · Revati");
});

test("facts are matched to rows by kind and instant", () => {
  const view = ECL.year;
  const solar = view.events.find((e) => e.event.kind === "SolarEclipse")!.event;
  expect(eclipseOf(view, solar)?.facts.eclipse_type).toBe("Total");
  // Aynı anın başka türdeki satırı ve tutulma olmayan satır eşleşmez.
  expect(eclipseOf(view, { ...solar, kind: "LunarEclipse" })).toBeNull();
  expect(eclipseOf(view, { ...solar, kind: "NewMoon" })).toBeNull();
  expect(eclipseOf(view, { ...solar, jd_ut: (solar.jd_ut ?? 0) + 1 })).toBeNull();
});

test("the magnitude is written with two decimals in the interface language", () => {
  expect(formatMagnitude(1.0152389, "tr")).toBe("1,02");
  expect(formatMagnitude(0.0855805, "en")).toBe("0.09");
  expect(formatMagnitude(0.5, "fr")).toBe("0,50");
});

test("the eclipse texts exist in the three languages", () => {
  for (const m of [tr, en, fr]) {
    expect(Object.keys(m.eventSearch.eclipse.type)).toEqual(["Total", "Annular", "Hybrid", "Partial", "Penumbral"]);
    expect(Object.keys(m.eventSearch.eclipse)).toEqual(Object.keys(tr.eventSearch.eclipse));
    expect(m.eventSearch.eclipse.method).toContain("{{orb}}");
  }
  expect([tr.eventSearch.kind.SolarEclipse, en.eventSearch.kind.SolarEclipse, fr.eventSearch.kind.SolarEclipse]).toEqual(["Güneş tutulması", "Solar eclipse", "Éclipse de Soleil"]);
  expect([tr.eventSearch.kind.LunarEclipse, en.eventSearch.kind.LunarEclipse, fr.eventSearch.kind.LunarEclipse]).toEqual(["Ay tutulması", "Lunar eclipse", "Éclipse de Lune"]);
  expect([tr.eventSearch.eclipse.hidden, en.eventSearch.eclipse.hidden, fr.eventSearch.eclipse.hidden]).toEqual(["Seçilen yerden görünmez", "Not visible from the chosen place", "Invisible depuis le lieu choisi"]);
});
