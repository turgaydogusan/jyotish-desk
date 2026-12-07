import { expect, test } from "@playwright/test";
import { FIXTURE, ipcCalls, mockIpc } from "./ipc";

test("opens an eclipse as a mundane chart, picks a custom place, and saves the event chart", async ({ page }) => {
  await mockIpc(page, { session: true });
  await page.goto("/");
  const heading = page.getByRole("heading", { level: 1, name: "Örnek Danışan" });
  await expect(heading).toBeVisible();
  await page.keyboard.press("Meta+k");
  const palette = page.getByRole("dialog", { name: "Komut paleti" });
  await palette.getByRole("combobox").fill("olay ara");
  await palette.getByRole("option", { name: /Olay araması panelini aç\/kapat/ }).click();
  const search = page.getByRole("region", { name: "Olay araması" });
  await search.getByRole("checkbox", { name: "Güneş tutulması" }).check();
  await search.getByRole("button", { name: "Ara", exact: true }).click();
  const events = search.getByRole("combobox", { name: "Harita olarak aç" });
  const total = events.getByRole("option", { name: /2024-04-08.*Güneş tutulması/ });
  await expect(total).toBeAttached();
  await events.selectOption({ label: (await total.textContent())! });
  await search.getByRole("button", { name: "Aç", exact: true }).click();

  const mundane = page.getByRole("region", { name: "Mundane harita" });
  await expect(mundane).toBeFocused();
  await expect(mundane.getByRole("note")).toContainText("Bulunulan yer seçilmedi");
  expect(await ipcCalls(page, "mundane_chart")).toHaveLength(0);
  await mundane.getByRole("combobox", { name: "Yer", exact: true }).selectOption("custom");
  const atlas = mundane.getByRole("combobox", { name: "Yer ara" });
  await atlas.fill("Dallas");
  await mundane.getByRole("option", { name: /Dallas/ }).click();
  await expect(mundane.getByRole("group", { name: "Güneş tutulması haritası", exact: true })).toBeVisible();
  const event = { kind: "SolarEclipse", jd_ut: FIXTURE.eclipses.year.eclipses[1].facts.max_jd_ut };
  const { place, tz } = FIXTURE.mundane.place_eclipse;
  expect(await ipcCalls(page, "mundane_chart")).toEqual([{ event, place: { lat: place.lat, lon: place.lon, tz }, settings: FIXTURE.opened.chart.meta.settings }]);

  const save = mundane.getByRole("button", { name: "Olay haritası olarak kaydet" });
  await save.click({ timeout: 5000 });
  const label = "Güneş tutulması · 2024-04-08 13:17";
  await expect(mundane.getByText(`Olay haritası kaydedildi: ${label}`, { exact: true })).toBeVisible();
  expect(await ipcCalls(page, "save_mundane_chart")).toEqual([
    { request: { chart_id: FIXTURE.opened.chart_record.id, chart_uuid: FIXTURE.opened.chart_record.uuid, event, place: { place: { ...place, geoname_id: 4684888 }, tz }, settings: FIXTURE.mundane.eclipse.chart.meta.settings, label } },
  ]);
  await expect(save).toHaveAttribute("aria-disabled", "true");
  await expect(heading).toBeVisible();
  await page.keyboard.press("Meta+k");
  await palette.getByRole("combobox").fill("2024-04-08 13:17");
  await expect(palette.getByRole("option", { name: label })).toBeVisible();
  expect(await ipcCalls(page, "open_client")).toHaveLength(0);
});
