import { expect, test } from "@playwright/test";
import { mockIpc } from "./ipc";

test("mundane chart with the event details, chart, positions and save action", async ({ page }) => {
  await mockIpc(page, { session: true });
  await page.addInitScript(() => localStorage.setItem("jyotish-desk.theme.v1", "light"));
  await page.goto("/");
  await expect(page.getByRole("heading", { level: 1, name: "Örnek Danışan" })).toBeVisible();
  await page.keyboard.press("Meta+Backslash");
  await page.keyboard.press("Meta+k");
  const palette = page.getByRole("dialog", { name: "Komut paleti" });
  await palette.getByRole("combobox").fill("mundane");
  await palette.getByRole("option", { name: /Mundane harita panelini aç\/kapat/ }).click();
  const panel = page.getByRole("region", { name: "Mundane harita" });
  await panel.getByRole("combobox", { name: "Yer" }).selectOption("chart");
  await expect(panel.getByRole("group", { name: "Sankranti haritası", exact: true }).locator("[data-graha]")).toHaveCount(9);
  const save = panel.getByRole("button", { name: "Olay haritası olarak kaydet" });
  await expect(save).toBeVisible({ timeout: 5000 });
  await panel.scrollIntoViewIfNeeded();
  await expect(panel).toHaveScreenshot("mundane-light.png");
});
