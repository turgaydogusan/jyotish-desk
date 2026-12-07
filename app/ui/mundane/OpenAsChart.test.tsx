// "Harita olarak aç" seçicisi ve seçili olayın deposu (yol haritası Plan 30, §4.13).
import { act, fireEvent, screen, within } from "@testing-library/react";
import { useState } from "react";
import { beforeEach, expect, test } from "vitest";
import type { MundaneEvent } from "../bindings";
import type { Panel } from "../layout/model";
import { renderWithStores } from "../test/render";
import { useLayoutStore } from "../view/store";
import { OpenAsChart, type MundaneOption } from "./OpenAsChart";
import { resetMundaneEvent, useMundaneEvent } from "./store";

const ECLIPSE: MundaneEvent = { kind: "SolarEclipse", jd_ut: 2460409.262 };
const FULL: MundaneEvent = { kind: "FullMoon", jd_ut: 2460424.5 };
const OPTIONS: MundaneOption[] = [
  { event: ECLIPSE, label: "2024-04-08 21:17 · Güneş tutulması (tam)" },
  { event: FULL, label: "2024-04-24 02:48 · Dolunay" },
];

/** Deponun ve düzenin durumu: seçili olay ve etkin düzendeki panel türleri. */
function Probe({ chartId }: { chartId: number }) {
  const { event } = useMundaneEvent(chartId);
  const { active } = useLayoutStore();
  return (
    <>
      {chartId === 1 && active.panels.some((p) => p.kind === "mundane") && <section className="panel" data-kind="mundane" tabIndex={0} />}
      <output data-testid={`probe-${chartId}`} data-event={JSON.stringify(event)} data-panels={active.panels.map((p) => p.kind).join(",")} />
    </>
  );
}
const probe = (chartId = 1) => screen.getByTestId(`probe-${chartId}`);
const event = (chartId = 1) => JSON.parse(probe(chartId).getAttribute("data-event")!) as MundaneEvent | null;
const panels = () => probe().getAttribute("data-panels");

function renderChooser(options: MundaneOption[], panelsInLayout: Panel[] = [{ id: "es", kind: "event_search", x: 0, y: 0, w: 7, h: 18, settings: {} }]) {
  const layout = { schema_version: 1, active_layout_id: "user:t", layouts: [{ id: "user:t", name: "T", builtin: false, panels: panelsInLayout }] };
  return renderWithStores(
    <>
      <OpenAsChart chartId={1} options={options} />
      <Probe chartId={1} />
      <Probe chartId={2} />
    </>,
    { layout },
  );
}

beforeEach(() => resetMundaneEvent());

test("without events there is no chooser", () => {
  renderChooser([]);
  expect(screen.queryByRole("combobox")).toBeNull();
  expect(screen.queryByRole("button")).toBeNull();
});

test("the chosen event is written to the store of the open chart and the panel is added once", () => {
  renderChooser(OPTIONS);
  const chooser = screen.getByRole("combobox", { name: "Harita olarak aç" });
  expect(within(chooser).getAllByRole("option").map((o) => o.textContent)).toEqual(OPTIONS.map((o) => o.label));
  // Seçim yapılmadan depo boştur ve panel düzende yoktur.
  expect(event()).toBeNull();
  expect(panels()).toBe("event_search");

  // İlk seçenek varsayılandır.
  fireEvent.click(screen.getByRole("button", { name: "Aç" }));
  expect(event()).toEqual(ECLIPSE);
  expect(panels()).toBe("event_search,mundane");
  expect(document.querySelector('.panel[data-kind="mundane"]')).toHaveFocus();
  // Seçim yalnızca açık haritaya aittir.
  expect(event(2)).toBeNull();

  // İkinci olay: depo değişir; panel bir kez daha eklenmez ve kaldırılmaz.
  fireEvent.change(chooser, { target: { value: "1" } });
  fireEvent.click(screen.getByRole("button", { name: "Aç" }));
  expect(event()).toEqual(FULL);
  expect(panels()).toBe("event_search,mundane");
});

test("a panel already in the layout stays where it is", () => {
  renderChooser(OPTIONS, [
    { id: "mu", kind: "mundane", x: 0, y: 0, w: 7, h: 24, settings: {} },
    { id: "es", kind: "event_search", x: 0, y: 24, w: 7, h: 18, settings: {} },
  ]);
  fireEvent.click(screen.getByRole("button", { name: "Aç" }));
  expect(event()).toEqual(ECLIPSE);
  expect(panels()).toBe("mundane,event_search");
});

test("when the list shrinks the selection stays inside it", () => {
  // Liste yeni bir aramayla kısalır: ikinci sıradaki seçim, tek olaylı listenin olayına iner.
  function Shrinking() {
    const [options, setOptions] = useState(OPTIONS);
    return (
      <>
        <OpenAsChart chartId={1} options={options} />
        <button type="button" onClick={() => setOptions([OPTIONS[0]])}>
          shrink
        </button>
        <Probe chartId={1} />
      </>
    );
  }
  renderWithStores(<Shrinking />);
  fireEvent.change(screen.getByRole("combobox", { name: "Harita olarak aç" }), { target: { value: "1" } });
  fireEvent.click(screen.getByRole("button", { name: "shrink" }));
  expect(screen.getByRole("combobox", { name: "Harita olarak aç" })).toHaveDisplayValue(OPTIONS[0].label);
  fireEvent.click(screen.getByRole("button", { name: "Aç" }));
  expect(event()).toEqual(ECLIPSE);
});

test("the store ignores an event without a moment and forgets on reset", () => {
  let set!: (e: MundaneEvent | null) => void;
  function Setter() {
    set = useMundaneEvent(1).setEvent;
    return null;
  }
  renderWithStores(
    <>
      <Setter />
      <Probe chartId={1} />
    </>,
  );
  act(() => set({ kind: "NewMoon", jd_ut: null }));
  expect(event()).toBeNull();
  act(() => set({ kind: "NewMoon", jd_ut: Number.NaN }));
  expect(event()).toBeNull();
  act(() => set(FULL));
  expect(event()).toEqual(FULL);
  act(() => set(null));
  expect(event()).toBeNull();
  act(() => set(ECLIPSE));
  act(() => resetMundaneEvent());
  expect(event()).toBeNull();
});
