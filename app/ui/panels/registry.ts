// Panel türü → bileşen (spec §3.3). Yeni panel türü yalnızca buraya eklenir.
import { DashaStripPanel } from "../dasha/DashaStripPanel";
import { DashaTreePanel } from "../dasha/DashaTreePanel";
import { treeSystem, treeSystemName } from "../dasha/muddaSystem";
import { isKnownPanelKind, type KnownPanelKind } from "../layout/model";
import { NotesPanel } from "../notes/NotesPanel";
import { ArgalaPanel } from "./ArgalaPanel";
import { ArudhaPanel } from "./ArudhaPanel";
import { AshtakavargaPanel } from "./AshtakavargaPanel";
import { AvasthaPanel } from "./AvasthaPanel";
import { BhavaBalaPanel } from "./BhavaBalaPanel";
import { BhavaTablePanel } from "./BhavaTablePanel";
import { BirthInfoPanel } from "./BirthInfoPanel";
import { CalendarPanel } from "../calendar/CalendarPanel";
import { ChartPanel, chartVarga } from "./ChartPanel";
import { CompatPanel } from "./CompatPanel";
import { TransitTablePanel } from "../transit/TransitTablePanel";
import { DrishtiPanel } from "./DrishtiPanel";
import { EphemerisPanel } from "./EphemerisPanel";
import { GrahaTablePanel } from "./GrahaTablePanel";
import { JaiminiKarakasPanel } from "./JaiminiKarakasPanel";
import { MuhurtaDayPanel } from "./MuhurtaDayPanel";
import { MuhurtaSearchPanel } from "./MuhurtaSearchPanel";
import { MundanePanel } from "./MundanePanel";
import { NavataraPanel } from "./NavataraPanel";
import { PanchangPanel } from "./PanchangPanel";
import { EventSearchPanel } from "./EventSearchPanel";
import { PrashnaFactsPanel } from "./PrashnaFactsPanel";
import { SankrantiPanel } from "./SankrantiPanel";
import { SarvatobhadraPanel } from "./SarvatobhadraPanel";
import { ShadbalaPanel } from "./ShadbalaPanel";
import { SudarshanaPanel } from "./SudarshanaPanel";
import type { PanelDefinition } from "./types";
import { UnavailablePanel } from "./UnavailablePanel";
import { VarshaPanel } from "./VarshaPanel";
import { VimshopakaPanel } from "./VimshopakaPanel";
import { YogasPanel } from "./YogasPanel";

export const PANEL_REGISTRY: Record<KnownPanelKind, PanelDefinition> = {
  chart: { titleKey: "panel.chart", subtitle: (p) => chartVarga(p.settings), component: ChartPanel },
  graha_table: { titleKey: "panel.graha_table", component: GrahaTablePanel },
  dasha_tree: {
    titleKey: "panel.dasha_tree",
    nameDetail: (p, t) => treeSystemName(treeSystem(p.settings), t),
    component: DashaTreePanel,
  },
  dasha_strip: { titleKey: "panel.dasha_strip", component: DashaStripPanel },
  transit_table: { titleKey: "panel.transit_table", component: TransitTablePanel },
  notes: { titleKey: "panel.notes", component: NotesPanel },
  birth_info: { titleKey: "panel.birth_info", component: BirthInfoPanel },
  // İleri modül panelleri (Plan 14).
  panchang: { titleKey: "panel.panchang", component: PanchangPanel },
  ashtakavarga: { titleKey: "panel.ashtakavarga", component: AshtakavargaPanel },
  drishti: { titleKey: "panel.drishti", component: DrishtiPanel },
  // Jaimini çekirdeği (Plan 15).
  jaimini_karakas: { titleKey: "panel.jaimini_karakas", component: JaiminiKarakasPanel },
  arudha: { titleKey: "panel.arudha", component: ArudhaPanel },
  argala: { titleKey: "panel.argala", component: ArgalaPanel },
  // Shadbala ve Bhava bala (Plan 17).
  shadbala: { titleKey: "panel.shadbala", component: ShadbalaPanel },
  bhava_bala: { titleKey: "panel.bhava_bala", component: BhavaBalaPanel },
  // Bhava tablosu (yol haritası Plan 25).
  bhava_table: { titleKey: "panel.bhava_table", component: BhavaTablePanel },
  // Sudarshana chakra (yol haritası Plan 25).
  sudarshana: { titleKey: "panel.sudarshana", component: SudarshanaPanel },
  // Yogalar (Plan 18).
  yogas: { titleKey: "panel.yogas", component: YogasPanel },
  // Avasthalar (Plan 24).
  avastha: { titleKey: "panel.avastha", component: AvasthaPanel },
  // Varshaphala (yol haritası Plan 27).
  varsha: { titleKey: "panel.varsha", component: VarshaPanel },
  // Uyum (Plan 19).
  compat: { titleKey: "panel.compat", component: CompatPanel },
  // Muhurta (Plan 20).
  muhurta_day: { titleKey: "panel.muhurta_day", component: MuhurtaDayPanel },
  muhurta_search: { titleKey: "panel.muhurta_search", component: MuhurtaSearchPanel },
  // Transit takvimi (yol haritası Plan 29).
  calendar: { titleKey: "panel.calendar", component: CalendarPanel },
  // Prashna (Plan 21).
  prashna_facts: { titleKey: "panel.prashna_facts", component: PrashnaFactsPanel },
  // Olay araması (Plan 22).
  event_search: { titleKey: "panel.event_search", component: EventSearchPanel },
  // Geçiş araçları (yol haritası Plan 26).
  sankranti: { titleKey: "panel.sankranti", component: SankrantiPanel },
  ephemeris: { titleKey: "panel.ephemeris", component: EphemerisPanel },
  // Mundane harita (yol haritası Plan 30).
  mundane: { titleKey: "panel.mundane", component: MundanePanel },
  // Doğum anı ekleri (Plan 23).
  navatara: { titleKey: "panel.navatara", component: NavataraPanel },
  vimshopaka: { titleKey: "panel.vimshopaka", component: VimshopakaPanel },
  // Sarvatobhadra (yol haritası Plan 31).
  sarvatobhadra: { titleKey: "panel.sarvatobhadra", component: SarvatobhadraPanel },
};

const UNKNOWN: PanelDefinition = { titleKey: "panel.unknown", component: UnavailablePanel };

export function panelDefinition(kind: string): PanelDefinition {
  return isKnownPanelKind(kind) ? PANEL_REGISTRY[kind] : UNKNOWN;
}
