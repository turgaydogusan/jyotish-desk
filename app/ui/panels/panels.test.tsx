import { act, fireEvent, render, screen } from "@testing-library/react";
import { DashaStripPanel } from "../dasha/DashaStripPanel";
import { DashaTreePanel } from "../dasha/DashaTreePanel";
import { setLanguage } from "../i18n";
import { tr } from "../i18n/tr";
import { PANEL_KINDS, type Panel } from "../layout/model";
import { NotesPanel } from "../notes/NotesPanel";
import { fixture } from "../test/fixture";
import { renderWithStores } from "../test/render";
import { TransitTablePanel } from "../transit/TransitTablePanel";
import { ArgalaPanel } from "./ArgalaPanel";
import { ArudhaPanel } from "./ArudhaPanel";
import { AshtakavargaPanel } from "./AshtakavargaPanel";
import { BhavaBalaPanel } from "./BhavaBalaPanel";
import { BhavaTablePanel } from "./BhavaTablePanel";
import { BirthInfoPanel } from "./BirthInfoPanel";
import { ChartPanel } from "./ChartPanel";
import { CompatPanel } from "./CompatPanel";
import { DrishtiPanel } from "./DrishtiPanel";
import { EphemerisPanel } from "./EphemerisPanel";
import { GrahaTablePanel } from "./GrahaTablePanel";
import { JaiminiKarakasPanel } from "./JaiminiKarakasPanel";
import { MuhurtaDayPanel } from "./MuhurtaDayPanel";
import { EventSearchPanel } from "./EventSearchPanel";
import { MuhurtaSearchPanel } from "./MuhurtaSearchPanel";
import { MundanePanel } from "./MundanePanel";
import { NavataraPanel } from "./NavataraPanel";
import { PanchangPanel } from "./PanchangPanel";
import { panelDefinition, PANEL_REGISTRY } from "./registry";
import { SankrantiPanel } from "./SankrantiPanel";
import { SarvatobhadraPanel } from "./SarvatobhadraPanel";
import { ShadbalaPanel } from "./ShadbalaPanel";
import { SudarshanaPanel } from "./SudarshanaPanel";
import { UnavailablePanel } from "./UnavailablePanel";
import { VimshopakaPanel } from "./VimshopakaPanel";
import { YogasPanel } from "./YogasPanel";

const chartPanel = (settings: Record<string, unknown> = { varga: "D1", style: "north" }): Panel => ({
  id: "c",
  kind: "chart",
  x: 0,
  y: 0,
  w: 6,
  h: 12,
  settings,
});
const tablePanel: Panel = { id: "t", kind: "graha_table", x: 6, y: 0, w: 6, h: 8, settings: {} };

test("registry covers every catalog kind", () => {
  expect(Object.keys(PANEL_REGISTRY).sort()).toEqual([...PANEL_KINDS].sort());
  expect(PANEL_REGISTRY.chart.component).toBe(ChartPanel);
  expect(PANEL_REGISTRY.graha_table.component).toBe(GrahaTablePanel);
  expect(PANEL_REGISTRY.dasha_tree.component).toBe(DashaTreePanel);
  expect(PANEL_REGISTRY.notes.component).toBe(NotesPanel);
  expect(PANEL_REGISTRY.birth_info.component).toBe(BirthInfoPanel);
  expect(PANEL_REGISTRY.dasha_strip.component).toBe(DashaStripPanel);
  expect(PANEL_REGISTRY.transit_table.component).toBe(TransitTablePanel);
  expect(PANEL_REGISTRY.panchang.component).toBe(PanchangPanel);
  expect(PANEL_REGISTRY.ashtakavarga.component).toBe(AshtakavargaPanel);
  expect(PANEL_REGISTRY.drishti.component).toBe(DrishtiPanel);
  expect(PANEL_REGISTRY.jaimini_karakas.component).toBe(JaiminiKarakasPanel);
  expect(PANEL_REGISTRY.arudha.component).toBe(ArudhaPanel);
  expect(PANEL_REGISTRY.argala.component).toBe(ArgalaPanel);
  expect(PANEL_REGISTRY.shadbala.component).toBe(ShadbalaPanel);
  expect(PANEL_REGISTRY.bhava_bala.component).toBe(BhavaBalaPanel);
  expect(PANEL_REGISTRY.bhava_table.component).toBe(BhavaTablePanel);
  expect(PANEL_REGISTRY.sudarshana.component).toBe(SudarshanaPanel);
  expect(PANEL_REGISTRY.yogas.component).toBe(YogasPanel);
  expect(PANEL_REGISTRY.compat.component).toBe(CompatPanel);
  expect(PANEL_REGISTRY.muhurta_day.component).toBe(MuhurtaDayPanel);
  expect(PANEL_REGISTRY.muhurta_search.component).toBe(MuhurtaSearchPanel);
  expect(PANEL_REGISTRY.event_search.component).toBe(EventSearchPanel);
  expect(PANEL_REGISTRY.sankranti.component).toBe(SankrantiPanel);
  expect(PANEL_REGISTRY.ephemeris.component).toBe(EphemerisPanel);
  expect(PANEL_REGISTRY.mundane.component).toBe(MundanePanel);
  expect(PANEL_REGISTRY.navatara.component).toBe(NavataraPanel);
  expect(PANEL_REGISTRY.vimshopaka.component).toBe(VimshopakaPanel);
  expect(PANEL_REGISTRY.sarvatobhadra.component).toBe(SarvatobhadraPanel);
  // Kataloğun her türü uygulanmıştır: yer tutucu yoktur.
  for (const kind of PANEL_KINDS) expect(PANEL_REGISTRY[kind].component, kind).not.toBe(UnavailablePanel);
  expect(panelDefinition("yoga_list")).toMatchObject({ titleKey: "panel.unknown", component: UnavailablePanel });
  const keys = new Set(Object.keys(tr.panel).map((k) => `panel.${k}`));
  for (const kind of [...PANEL_KINDS, "yoga_list"]) expect(keys.has(panelDefinition(kind).titleKey)).toBe(true);
  expect(PANEL_REGISTRY.chart.subtitle!(chartPanel({ varga: "D9" }))).toBe("D9");
  expect(PANEL_REGISTRY.chart.subtitle!(chartPanel({ varga: "D5" }))).toBe("D1");
});

test("chart panel draws the open chart's D1 with its lagna", () => {
  const { container } = renderWithStores(<ChartPanel panel={chartPanel()} />);
  expect(screen.getByRole("group", { name: "D1 haritası" })).toBeInTheDocument();
  expect(screen.getByRole("button", { name: "Gü, Yay 16°" })).toBeInTheDocument();
  // Lagna İkizler (İki): 1. ev.
  expect(screen.getByRole("button", { name: "1. ev, İki" })).toBeInTheDocument();
  expect(container.querySelector("svg")!.dataset.style).toBe("north");
});

test("chart panel draws any varga of the chart and honours the style setting", () => {
  const { container } = renderWithStores(<ChartPanel panel={chartPanel({ varga: "D9", style: "south" })} />);
  expect(screen.getByRole("group", { name: "D9 haritası" })).toBeInTheDocument();
  expect(container.querySelector("svg")!.dataset.style).toBe("south");
  // D9 lagnası Kova (Kov).
  expect(screen.getByRole("button", { name: "1. ev, Kov" })).toBeInTheDocument();
});

test("an unknown style falls back to north; a varga missing from the chart says so", () => {
  const opened = fixture().opened;
  opened.chart.vargas = opened.chart.vargas.filter((v) => v.varga !== "D60");
  const { container } = renderWithStores(
    <>
      <ChartPanel panel={chartPanel({ style: "spiral" })} />
      <ChartPanel panel={chartPanel({ varga: "D60" })} />
    </>,
    { opened },
  );
  expect(container.querySelector("svg")!.dataset.style).toBe("north");
  expect(screen.getByText("D60 bu haritada yok.")).toBeInTheDocument();
});

test("without an open chart both panels say so", () => {
  renderWithStores(
    <>
      <ChartPanel panel={chartPanel()} />
      <GrahaTablePanel panel={tablePanel} />
    </>,
    { opened: null },
  );
  expect(screen.getAllByText("Açık harita yok.")).toHaveLength(2);
  expect(screen.queryByRole("group")).toBeNull();
});

test("graha table lists body, sign, degree with minutes and the retro marker", () => {
  renderWithStores(<GrahaTablePanel panel={tablePanel} />);
  const sun = screen.getByRole("button", { name: "Güneş" }).closest("tr")!;
  expect(sun).toHaveTextContent("Yay");
  expect(sun).toHaveTextContent("16°30′");
  const saturn = screen.getByRole("button", { name: "Satürn" }).closest("tr")!;
  expect(saturn).toHaveTextContent("Koç");
  expect(saturn).toHaveTextContent("R");
  expect(screen.getAllByRole("row")).toHaveLength(11); // başlık + lagna + 9 graha
});

test("a null degree is shown as a dash", () => {
  const opened = fixture().opened;
  opened.chart.grahas[2].deg_in_sign = null;
  renderWithStores(<GrahaTablePanel panel={tablePanel} />, { opened });
  const mars = screen.getByRole("button", { name: "Mars" }).closest("tr")!;
  expect(mars.querySelectorAll("td")[1]).toHaveTextContent("—");
});

test("hovering a graha in the table highlights it in the chart, click pins, Esc clears", () => {
  const { container } = renderWithStores(
    <>
      <ChartPanel panel={chartPanel()} />
      <GrahaTablePanel panel={tablePanel} />
    </>,
  );
  const row = screen.getByRole("button", { name: "Satürn" }).closest("tr")!;
  const chartSaturn = () => container.querySelector('svg [data-graha="Saturn"]')!;
  fireEvent.mouseEnter(row);
  expect(chartSaturn()).toHaveClass("chart-planet--highlight");
  expect(row).toHaveClass("is-highlighted");
  fireEvent.mouseLeave(row);
  expect(chartSaturn()).not.toHaveClass("chart-planet--highlight");

  fireEvent.click(chartSaturn());
  expect(row).toHaveClass("is-highlighted");
  expect(screen.getByRole("button", { name: "Satürn" })).toHaveAttribute("aria-pressed", "true");
  fireEvent.keyDown(window, { key: "Escape" });
  expect(row).not.toHaveClass("is-highlighted");
});

test("unavailable and unknown panels explain themselves without an error", () => {
  render(<UnavailablePanel panel={{ ...tablePanel, kind: "dasha_strip" }} />);
  expect(screen.getByText("Bu panel sonraki bir sürümde gelecek.")).toBeInTheDocument();
  render(<UnavailablePanel panel={{ ...tablePanel, kind: "yoga_list" }} />);
  expect(screen.getByText("“yoga_list” paneli bu sürümde tanınmıyor. Düzen olduğu gibi korunuyor.")).toBeInTheDocument();
  expect(screen.queryByRole("alert")).toBeNull();
});

test("labels follow the selected language", async () => {
  await setLanguage("en");
  renderWithStores(
    <>
      <ChartPanel panel={chartPanel()} />
      <GrahaTablePanel panel={tablePanel} />
    </>,
  );
  expect(screen.getByRole("button", { name: "Su, Sg 16°" })).toBeInTheDocument();
  expect(screen.getByRole("button", { name: "Sun" }).closest("tr")).toHaveTextContent("Sg");
});

test("chart aria-pressed follows the pin only: focus hovers, Enter pins, Enter again unpins", () => {
  renderWithStores(<ChartPanel panel={chartPanel()} />);
  const planet = screen.getByRole("button", { name: "Gü, Yay 16°" });
  act(() => planet.focus());
  expect(planet).toHaveAttribute("aria-pressed", "false");
  fireEvent.keyDown(planet, { key: "Enter" });
  expect(planet).toHaveAttribute("aria-pressed", "true");
  fireEvent.keyDown(planet, { key: "Enter" });
  expect(planet).toHaveAttribute("aria-pressed", "false");
});
