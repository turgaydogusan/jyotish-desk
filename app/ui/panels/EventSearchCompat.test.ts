// Geriye uyum (yol haritası Plan 30, §8): olay türleri panelin ayarında, düzenle birlikte saklanır.
// `SkyEventKind` genişleyince önceki sürümün yazdığı ayar aynen okunur; tanınmayan ad atılır ve
// panel açılmayı sürdürür. Kayıtlı aramalar `ChartQuery`'dir ve olay türü taşımaz (Rust testi:
// `search/compat.rs`).
import { expect, test } from "vitest";
import type { SkyEventKind } from "../bindings";
import { GRAHA_IDS } from "../chart/types";
import { EVENT_KINDS } from "../search/model";
import { DEFAULT_EVENT_GRAHAS, DEFAULT_EVENT_KINDS, parseSet } from "./EventSearchPanel";

/** Plan 22'den Plan 29'a dek yazılan dokuz ad, Rust `SkyEventKind::ALL` sırasıyla. */
const EARLIER_KINDS = ["SignIngress", "NakshatraIngress", "StationRetrograde", "StationDirect", "Conjunction", "NewMoon", "FullMoon", "TransitToNatal", "HouseFromNatalMoon"] as const;

test("the earlier kinds keep their names and their order at the head of the list", () => {
  expect(EVENT_KINDS.slice(0, EARLIER_KINDS.length)).toEqual([...EARLIER_KINDS]);
  // Bağlama tipi yeni adları tanır (derleme zamanı denetimi).
  const added: SkyEventKind[] = ["SolarEclipse", "LunarEclipse"];
  expect(added).toHaveLength(2);
});

test("panel settings written before the eclipse kinds load unchanged", () => {
  // Önceki sürümün yazdığı üç ayar: varsayılan seçim, dokuz türün hepsi ve hazır seçim.
  const saved: { kinds: string[]; grahas: string[] }[] = [
    { kinds: ["SignIngress", "StationRetrograde", "StationDirect"], grahas: ["Jupiter", "Saturn", "Rahu"] },
    { kinds: [...EARLIER_KINDS], grahas: ["Sun", "Moon"] },
    { kinds: ["NakshatraIngress"], grahas: ["Moon"] },
  ];
  for (const settings of saved) {
    expect(parseSet(settings.kinds, EVENT_KINDS, DEFAULT_EVENT_KINDS)).toEqual(settings.kinds);
    expect(parseSet(settings.grahas, GRAHA_IDS, DEFAULT_EVENT_GRAHAS)).toEqual(settings.grahas);
  }
  // Anahtarı olmayan (hiç değiştirilmemiş) panel varsayılanı alır; varsayılan değişmedi.
  expect(parseSet(undefined, EVENT_KINDS, DEFAULT_EVENT_KINDS)).toEqual(["SignIngress", "StationRetrograde", "StationDirect"]);
});

test("a name this build does not know is dropped and the rest of the selection stays", () => {
  // Daha yeni bir sürümün yazdığı düzen eski sürümde açılırsa: bilinmeyen ad atılır.
  expect(parseSet(["FullMoon", "OccultationOfAStar", "NewMoon"], EVENT_KINDS, DEFAULT_EVENT_KINDS)).toEqual(["NewMoon", "FullMoon"]);
  // Yalnızca bilinmeyen adlar varsa seçim boştur (varsayılana dönülmez: kullanıcının seçimi boşaltılmış sayılır).
  expect(parseSet(["OccultationOfAStar"], EVENT_KINDS, DEFAULT_EVENT_KINDS)).toEqual([]);
  // Bozuk değerler: dizi değilse varsayılan; dizgi olmayan öğeler atılır.
  expect(parseSet({ kinds: true }, EVENT_KINDS, DEFAULT_EVENT_KINDS)).toEqual([...DEFAULT_EVENT_KINDS]);
  expect(parseSet([1, null, "NewMoon"], EVENT_KINDS, DEFAULT_EVENT_KINDS)).toEqual(["NewMoon"]);
});
