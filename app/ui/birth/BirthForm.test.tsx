import { act, fireEvent, screen, within } from "@testing-library/react";
import { useEffect } from "react";
import { vi } from "vitest";

vi.mock("../api", () => ({
  api: { searchPlaces: vi.fn(), previewMoment: vi.fn(), createClient: vi.fn(), addChart: vi.fn(), updateChart: vi.fn(), updateClient: vi.fn() },
}));

import { api } from "../api";
import { useSession } from "../session/store";
import { fixture } from "../test/fixture";
import { NoticeBar, useNotices, type Notice } from "../shell/notices";
import { renderWithStores } from "../test/render";
import { BirthForm, PREVIEW_DEBOUNCE_MS } from "./BirthForm";
import { SEARCH_DEBOUNCE_MS } from "./PlaceSearch";

function OpenedName() {
  const { opened } = useSession();
  return <output aria-label="açık">{opened?.client.name ?? "-"}</output>;
}

const onClose = vi.fn();
function renderForm(mode: "new" | "add" | "edit", opened = mode === "new" ? null : fixture().opened) {
  return renderWithStores(
    <>
      <OpenedName />
      <BirthForm mode={mode} onClose={onClose} />
    </>,
    { opened },
  );
}

const dialog = () => screen.getByRole("dialog");
const input = (name: string | RegExp) => within(dialog()).getByLabelText(name);
const wait = (ms: number) => act(async () => vi.advanceTimersByTime(ms));

async function fillDelhi() {
  fireEvent.change(input("Danışan adı"), { target: { value: "Ayşe" } });
  fireEvent.change(input("Tarih"), { target: { value: "2000-01-01" } });
  fireEvent.change(input("Saat"), { target: { value: "17:30" } });
  fireEvent.change(input("Doğum yeri"), { target: { value: "new delhi" } });
  await wait(SEARCH_DEBOUNCE_MS);
  fireEvent.keyDown(input("Doğum yeri"), { key: "Enter" });
  await wait(PREVIEW_DEBOUNCE_MS);
}

beforeEach(() => {
  vi.useFakeTimers();
  onClose.mockReset();
  for (const f of Object.values(api)) vi.mocked(f).mockReset();
  vi.mocked(api.searchPlaces).mockResolvedValue({ status: "ok", data: fixture().places });
  vi.mocked(api.previewMoment).mockResolvedValue({ status: "ok", data: fixture().preview });
  vi.mocked(api.createClient).mockResolvedValue({ status: "ok", data: fixture().opened });
  vi.mocked(api.updateChart).mockResolvedValue({ status: "ok", data: fixture().opened });
  vi.mocked(api.updateClient).mockImplementation(async (id, name, gender) => ({ status: "ok", data: { ...fixture().opened.client, id, name, gender } }));
  vi.mocked(api.addChart).mockResolvedValue({ status: "ok", data: fixture().opened });
});
afterEach(() => vi.useRealTimers());

test("new chart: atlas place, live preview, save opens the returned chart", async () => {
  renderForm("new");
  expect(dialog()).toHaveAccessibleName("Yeni harita");
  expect(document.activeElement).toBe(input("Danışan adı"));
  await fillDelhi();
  expect(input("Bölge adı")).toHaveValue("Asia/Kolkata");
  expect(input("Enlem")).toHaveValue("28.62137");
  expect(within(dialog()).getByRole("region", { name: "Önizleme" })).toHaveTextContent("UTC 2000-01-01 12:00:00 · IST +05:30");
  fireEvent.click(within(dialog()).getByRole("button", { name: "Haritayı kaydet" }));
  await wait(0);
  expect(api.createClient).toHaveBeenCalledWith({
    name: "Ayşe",
    gender: null,
    chart: {
      label: "",
      kind: "Natal",
      birth: {
        date: "2000-01-01",
        time: "17:30",
        time_certainty: "Exact",
        place: { name: "New Delhi", country: "India", admin1: "Delhi", lat: 28.62137, lon: 77.2148, geoname_id: 1261481 },
        tz: { Iana: "Asia/Kolkata" },
        fold: null,
        notes: "",
      },
    },
  });
  expect(screen.getByRole("status", { name: "açık" })).toHaveTextContent("Örnek Danışan");
  expect(onClose).toHaveBeenCalledOnce();
});

test("format errors show on blur and submit, clear on edit, and nothing is sent", async () => {
  renderForm("new");
  fireEvent.blur(input("Danışan adı"));
  expect(input("Danışan adı")).toHaveAttribute("aria-invalid", "true");
  expect(input("Danışan adı")).toHaveAccessibleDescription("Bu alan gerekli.");
  fireEvent.change(input("Danışan adı"), { target: { value: "A" } });
  expect(input("Danışan adı")).not.toHaveAttribute("aria-invalid");
  fireEvent.change(input("Enlem"), { target: { value: "kuzey" } });
  fireEvent.click(within(dialog()).getByRole("button", { name: "Haritayı kaydet" }));
  await wait(0);
  expect(input("Tarih")).toHaveAttribute("aria-invalid", "true");
  expect(input("Enlem")).toHaveAccessibleDescription("Ondalık sayı girin (ör. 28.61). Ondalık derece; kuzey ve doğu pozitif.");
  expect(api.createClient).not.toHaveBeenCalled();
  expect(api.previewMoment).not.toHaveBeenCalled();
});

test("a DST gap is shown on the time field with a one-click fix", async () => {
  vi.mocked(api.previewMoment).mockResolvedValueOnce({ status: "error", error: fixture().gap_error });
  renderForm("new");
  await fillDelhi();
  expect(input("Saat")).toHaveAttribute("aria-invalid", "true");
  expect(input("Saat")).toHaveAccessibleDescription(/2014-03-31T03:30:00 yerel saatte yok/);
  fireEvent.click(within(dialog()).getByRole("button", { name: "04:30 kullan" }));
  expect(input("Saat")).toHaveValue("04:30");
  expect(input("Tarih")).toHaveValue("2014-03-31");
});

test("an ambiguous time asks which occurrence and sends the choice", async () => {
  vi.mocked(api.previewMoment).mockResolvedValueOnce({
    status: "error",
    error: { code: "ambiguous_local_time", params: { local: "2014-10-26T03:30:00", earlier_offset_secs: "10800", later_offset_secs: "7200" } },
  });
  renderForm("new");
  await fillDelhi();
  const group = within(dialog()).getByRole("radiogroup", { name: "Bu saat iki kez yaşandı" });
  expect(group).toHaveAttribute("aria-invalid", "true");
  expect(group).toHaveAccessibleDescription("2014-10-26T03:30:00 iki kez yaşandı (yaz saati dönüşü); hangisi olduğunu seçin.");
  expect(within(dialog()).getByRole("region", { name: "Önizleme" })).toHaveTextContent("Bu saat iki kez yaşandı; aşağıdan hangisi olduğunu seçin.");
  fireEvent.click(within(group).getByRole("radio", { name: "İkinci kez (geçişten sonra)" }));
  await wait(PREVIEW_DEBOUNCE_MS);
  expect(vi.mocked(api.previewMoment).mock.lastCall![0].fold).toBe("Later");
});

test("edit mode starts from the stored chart and saves with update_chart", async () => {
  renderForm("edit");
  expect(dialog()).toHaveAccessibleName("Haritayı düzenle");
  expect(input("Danışan adı")).toBeDisabled();
  // Ad alanı kilitli: odak yine pencereye girer, Esc tıklamadan çalışır.
  expect(dialog()).toContainElement(document.activeElement as HTMLElement);
  expect(document.activeElement).not.toBe(input("Danışan adı"));
  fireEvent.keyDown(document.activeElement!, { key: "Escape" });
  expect(onClose).toHaveBeenCalledOnce();
  onClose.mockReset();
  expect(input("Saat")).toHaveValue("17:30");
  fireEvent.change(input("Harita etiketi"), { target: { value: "Düzeltilmiş" } });
  fireEvent.click(within(dialog()).getByRole("button", { name: "Haritayı kaydet" }));
  await wait(0);
  const { chart_record } = fixture().opened;
  expect(api.updateChart).toHaveBeenCalledWith(chart_record.id, { label: "Düzeltilmiş", kind: "Natal", birth: expect.objectContaining({ date: "2000-01-01", time: "17:30" }) });
  expect(api.createClient).not.toHaveBeenCalled();
});

test("reopening and relabeling an event shows a valid clock but keeps the full stored time", async () => {
  const opened = fixture().opened;
  const time = "13:17:20.375648512";
  opened.chart_record = { ...opened.chart_record, kind: "Event", birth: { ...opened.chart_record.birth, time } };
  renderForm("edit", opened);
  expect(input("Saat")).toHaveValue("13:17:20.375");
  await wait(PREVIEW_DEBOUNCE_MS);
  expect(api.previewMoment).toHaveBeenLastCalledWith(expect.objectContaining({ time }));
  fireEvent.change(input("Harita etiketi"), { target: { value: "Eclipse" } });
  fireEvent.click(within(dialog()).getByRole("button", { name: "Haritayı kaydet" }));
  await wait(0);
  expect(api.updateChart).toHaveBeenCalledWith(opened.chart_record.id, { label: "Eclipse", kind: "Event", birth: opened.chart_record.birth });
});

test("explicitly editing a fractional event time saves the newly chosen time", async () => {
  const opened = fixture().opened;
  opened.chart_record = { ...opened.chart_record, kind: "Event", birth: { ...opened.chart_record.birth, time: "13:17:20.375648512" } };
  renderForm("edit", opened);
  fireEvent.change(input("Saat"), { target: { value: "13:18:20.123" } });
  fireEvent.click(within(dialog()).getByRole("button", { name: "Haritayı kaydet" }));
  await wait(0);
  expect(api.updateChart).toHaveBeenCalledWith(opened.chart_record.id, expect.objectContaining({ birth: expect.objectContaining({ time: "13:18:20.123" }) }));
});

test("add mode keeps the open client's name locked and saves with add_chart", async () => {
  const added = fixture().opened;
  added.chart_record = { ...added.chart_record, id: 9, label: "Evlilik", kind: "Event" };
  vi.mocked(api.addChart).mockResolvedValueOnce({ status: "ok", data: added });
  renderForm("add");
  expect(dialog()).toHaveAccessibleName("Harita ekle");
  expect(input("Danışan adı")).toBeDisabled();
  expect(input("Danışan adı")).toHaveValue("Örnek Danışan");
  expect(input("Tarih")).toHaveValue("");
  await fillDelhi();
  fireEvent.change(input("Harita etiketi"), { target: { value: "Evlilik" } });
  fireEvent.click(within(dialog()).getByRole("button", { name: "Haritayı kaydet" }));
  await wait(0);
  expect(api.addChart).toHaveBeenCalledWith(fixture().opened.client.id, expect.objectContaining({ label: "Evlilik", birth: expect.objectContaining({ date: "2000-01-01" }) }));
  expect(api.createClient).not.toHaveBeenCalled();
  expect(onClose).toHaveBeenCalledOnce();
});

/** Geç gelen `open_client` yanıtı: form açıkken açık harita değişir. */
function LateOpen() {
  const { open } = useSession();
  const other = fixture().opened;
  other.client = { ...other.client, id: 2, name: "Burak" };
  other.chart_record = { ...other.chart_record, id: 20, client_id: 2 };
  return (
    <button type="button" onClick={() => open(other)}>
      geç yanıt
    </button>
  );
}

function renderWithLateOpen(mode: "add" | "edit") {
  renderWithStores(
    <>
      <OpenedName />
      <LateOpen />
      <BirthForm mode={mode} onClose={onClose} />
    </>,
  );
  fireEvent.click(screen.getByRole("button", { name: "geç yanıt" }));
  expect(screen.getByRole("status", { name: "açık" })).toHaveTextContent("Burak");
}

test("edit saves to the chart the form was opened for when another chart opens under it", async () => {
  renderWithLateOpen("edit");
  fireEvent.change(input("Harita etiketi"), { target: { value: "Düzeltilmiş" } });
  fireEvent.click(within(dialog()).getByRole("button", { name: "Haritayı kaydet" }));
  await wait(0);
  expect(api.updateChart).toHaveBeenCalledWith(fixture().opened.chart_record.id, expect.objectContaining({ label: "Düzeltilmiş" }));
  expect(api.updateChart).toHaveBeenCalledOnce();
});

test("add saves to the client the form was opened for when another client opens under it", async () => {
  vi.mocked(api.addChart).mockResolvedValueOnce({ status: "ok", data: fixture().opened });
  renderWithLateOpen("add");
  expect(input("Danışan adı")).toHaveValue("Örnek Danışan");
  await fillDelhi();
  fireEvent.click(within(dialog()).getByRole("button", { name: "Haritayı kaydet" }));
  await wait(0);
  expect(api.addChart).toHaveBeenCalledWith(fixture().opened.client.id, expect.objectContaining({ birth: expect.objectContaining({ date: "2000-01-01" }) }));
  expect(api.createClient).not.toHaveBeenCalled();
});

test("saving replaces boot and store notices with the warnings of the returned chart", async () => {
  const stale: Notice[] = [
    { id: "boot", type: "error", messageKey: "notice.restoreFailed", error: { code: "store_sqlite", params: {} } },
    { id: "store:TzdbChanged", type: "warning", messageKey: "storeWarning.TzdbChanged", params: { stored: "2025a", current: "2025b" } },
    { id: "save", type: "error", messageKey: "notice.saveFailed", error: { code: "store_sqlite", params: {} } },
  ];
  function Seed() {
    const { push } = useNotices();
    useEffect(() => stale.forEach(push), [push]);
    return null;
  }
  const returned = fixture().opened;
  returned.warnings = ["LastChartMissing"];
  vi.mocked(api.updateChart).mockResolvedValueOnce({ status: "ok", data: returned });
  renderWithStores(
    <>
      <Seed />
      <NoticeBar />
      <BirthForm mode="edit" onClose={onClose} />
    </>,
    { opened: fixture().opened },
  );
  const bar = () => screen.getByRole("region", { name: "Bildirimler" });
  expect(within(bar()).getAllByRole("status")).toHaveLength(1);
  fireEvent.click(within(dialog()).getByRole("button", { name: "Haritayı kaydet" }));
  await wait(0);
  expect(onClose).toHaveBeenCalledOnce();
  expect(within(bar()).getByRole("status")).toHaveTextContent("Son açılan harita silinmiş");
  expect(bar()).not.toHaveTextContent("Saat dilimi verisi değişti");
  expect(bar()).not.toHaveTextContent("Son oturum açılamadı");
  // Kayıt hatası bildirimi otomatik kayda aittir; form onu kaldırmaz.
  expect(within(bar()).getAllByRole("alert")).toHaveLength(1);
});

test("save errors land on their field or above the buttons", async () => {
  vi.mocked(api.createClient).mockResolvedValueOnce({ status: "error", error: { code: "invalid_input", params: { field: "birth.date" } } });
  renderForm("new");
  await fillDelhi();
  fireEvent.click(within(dialog()).getByRole("button", { name: "Haritayı kaydet" }));
  await wait(0);
  expect(input("Tarih")).toHaveAccessibleDescription("Geçersiz değer: birth.date.");
  vi.mocked(api.createClient).mockResolvedValueOnce({ status: "error", error: { code: "store_sqlite", params: { detail: "disk" } } });
  fireEvent.click(within(dialog()).getByRole("button", { name: "Haritayı kaydet" }));
  await wait(0);
  expect(within(dialog()).getByRole("alert")).toHaveTextContent("Kaydedilemedi: Danışan veritabanı okunamadı ya da yazılamadı (disk).");
  expect(onClose).not.toHaveBeenCalled();
});

test("gender: a new client sends the chosen gender", async () => {
  renderForm("new");
  await fillDelhi();
  fireEvent.change(input("Cinsiyet"), { target: { value: "Female" } });
  fireEvent.click(within(dialog()).getByRole("button", { name: "Haritayı kaydet" }));
  await wait(0);
  expect(vi.mocked(api.createClient).mock.lastCall![0].gender).toBe("Female");
});

test("editing a gender calls update_client after the chart is saved and opens the updated client", async () => {
  renderForm("edit");
  expect(input("Cinsiyet")).toHaveValue("");
  fireEvent.change(input("Cinsiyet"), { target: { value: "Male" } });
  fireEvent.click(within(dialog()).getByRole("button", { name: "Haritayı kaydet" }));
  await wait(0);
  expect(api.updateChart).toHaveBeenCalledOnce();
  expect(api.updateClient).toHaveBeenCalledWith(1, "Örnek Danışan", "Male");
  expect(vi.mocked(api.updateChart).mock.invocationCallOrder[0]).toBeLessThan(vi.mocked(api.updateClient).mock.invocationCallOrder[0]);
  expect(onClose).toHaveBeenCalledOnce();
});

test("an unchanged gender does not call update_client; add mode locks it", async () => {
  const first = renderForm("edit");
  fireEvent.click(within(dialog()).getByRole("button", { name: "Haritayı kaydet" }));
  await wait(0);
  expect(api.updateClient).not.toHaveBeenCalled();
  first.unmount();
  renderForm("add");
  expect(input("Cinsiyet")).toBeDisabled();
});

test("submitting with errors focuses the first invalid field and announces the count", async () => {
  renderForm("new");
  fireEvent.click(within(dialog()).getByRole("button", { name: "Haritayı kaydet" }));
  await wait(0);
  expect(document.activeElement).toBe(input("Danışan adı"));
  // Yer kutusunun durum satırı da `role="status"`dır; özet görünmez satırdır.
  expect(dialog().querySelector('p.visually-hidden[role="status"]')).toHaveTextContent(/^Düzeltilmesi gereken \d+ alan var\.$/);
  fireEvent.change(input("Danışan adı"), { target: { value: "Ayşe" } });
  fireEvent.click(within(dialog()).getByRole("button", { name: "Haritayı kaydet" }));
  await wait(0);
  expect(document.activeElement).toBe(input("Tarih"));
});

test("changing the date clears the chosen occurrence of an ambiguous time", async () => {
  vi.mocked(api.previewMoment).mockResolvedValueOnce({
    status: "error",
    error: { code: "ambiguous_local_time", params: { local: "2014-10-26T03:30:00", earlier_offset_secs: "10800", later_offset_secs: "7200" } },
  });
  renderForm("new");
  await fillDelhi();
  fireEvent.click(within(dialog()).getByRole("radio", { name: "İkinci kez (geçişten sonra)" }));
  fireEvent.change(input("Tarih"), { target: { value: "2000-01-02" } });
  await wait(PREVIEW_DEBOUNCE_MS);
  expect(vi.mocked(api.previewMoment).mock.lastCall![0].fold).toBeNull();
});

test("Esc on an untouched form closes at once; with changes it asks first", async () => {
  const first = renderForm("edit");
  fireEvent.keyDown(input("Tarih"), { key: "Escape" });
  expect(onClose).toHaveBeenCalledOnce();
  first.unmount();
  onClose.mockReset();
  renderForm("new");
  fireEvent.change(input("Danışan adı"), { target: { value: "Ayşe" } });
  fireEvent.keyDown(input("Danışan adı"), { key: "Escape" });
  expect(onClose).not.toHaveBeenCalled();
  const confirm = screen.getByRole("dialog", { name: "Değişiklikler atılsın mı?" });
  // Onay penceresinde Esc yalnızca onu kapatır; form ve taslak yerinde.
  fireEvent.keyDown(within(confirm).getByRole("button", { name: "Vazgeç" }), { key: "Escape" });
  expect(screen.queryByRole("dialog", { name: "Değişiklikler atılsın mı?" })).toBeNull();
  expect(input("Danışan adı")).toHaveValue("Ayşe");
  expect(onClose).not.toHaveBeenCalled();
  fireEvent.keyDown(input("Danışan adı"), { key: "Escape" });
  fireEvent.click(within(screen.getByRole("dialog", { name: "Değişiklikler atılsın mı?" })).getByRole("button", { name: "Değişiklikleri at" }));
  expect(onClose).toHaveBeenCalledOnce();
});

test("a preview reply for an older draft is ignored", async () => {
  let first!: (v: Awaited<ReturnType<typeof api.previewMoment>>) => void;
  vi.mocked(api.previewMoment).mockReturnValueOnce(new Promise((r) => (first = r)));
  renderForm("new");
  await fillDelhi();
  fireEvent.change(input("Saat"), { target: { value: "17:31" } });
  await wait(PREVIEW_DEBOUNCE_MS);
  await act(async () => first({ status: "error", error: fixture().gap_error }));
  expect(input("Saat")).not.toHaveAttribute("aria-invalid");
  expect(within(dialog()).getByRole("region", { name: "Önizleme" })).toHaveTextContent("UTC 2000-01-01");
});

test("a second save click while saving sends nothing", async () => {
  let release!: () => void;
  vi.mocked(api.createClient).mockReturnValueOnce(new Promise((r) => (release = () => r({ status: "ok", data: fixture().opened }))));
  renderForm("new");
  await fillDelhi();
  const save = within(dialog()).getByRole("button", { name: "Haritayı kaydet" });
  fireEvent.click(save);
  fireEvent.click(save);
  expect(save).toBeDisabled();
  await act(async () => release());
  expect(api.createClient).toHaveBeenCalledOnce();
  expect(onClose).toHaveBeenCalledOnce();
});

test("a DST suggestion with seconds keeps them in the button and the field", async () => {
  vi.mocked(api.previewMoment).mockResolvedValueOnce({
    status: "error",
    error: { code: "nonexistent_local_time", params: { local: "2014-03-31T03:30:15", suggestion: "2014-03-31T04:30:15" } },
  });
  renderForm("new");
  await fillDelhi();
  fireEvent.click(within(dialog()).getByRole("button", { name: "04:30:15 kullan" }));
  expect(input("Saat")).toHaveValue("04:30:15");
});
