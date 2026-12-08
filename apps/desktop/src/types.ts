export type Side = "blue" | "red";
export type Echelon = "platoon" | "company";
export type SubsystemState = "ok" | "degraded" | "disabled" | "destroyed";
export type CrewRole = "commander" | "gunner" | "driver" | "loader" | "rifleman";
export type CrewState = "ok" | "wounded" | "incapacitated" | "killed";
export type Suppression = "calm" | "alert" | "pinned" | "paralyzed";
export type Cohesion = "steady" | "shaken" | "broken";
export type OrderKind = "move" | "hold";
export type RunStatus = "ready" | "running" | "finished";
export type RedPosture = "hold" | "counterattack" | "withdraw";
export type ContactQuality = "detected" | "identified";

export interface OutcomeView {
  winner: Side | null;
  reason: string;
  endedAt: number;
}

export interface ContactView {
  unitId: string;
  side: Side;
  x: number;
  y: number;
  lastSeenTick: number;
  quality: ContactQuality;
}
export type ElementKind = "tank" | "ifv" | "infantry" | "truck" | "atgm";
export type EventKind =
  | "move"
  | "detect"
  | "shot"
  | "hit"
  | "damage"
  | "casualty"
  | "destroyed"
  | "suppress"
  | "decision"
  | "status";

export interface CrewView {
  id: string;
  role: CrewRole;
  state: CrewState;
}

export interface AmmoView {
  kind: string;
  rounds: number;
}

export interface ElementView {
  id: string;
  kind: ElementKind;
  x: number;
  y: number;
  mobility: SubsystemState;
  firepower: SubsystemState;
  sensors: SubsystemState;
  comms: SubsystemState;
  crew: CrewView[];
  ammo: AmmoView[];
  fuel: number;
  destroyed: boolean;
  lastEvent: string | null;
}

export interface CountsView {
  elementsTotal: number;
  elementsOperational: number;
  personnelTotal: number;
  personnelFit: number;
  destroyed: number;
}

export interface UnitView {
  id: string;
  name: string;
  side: Side;
  echelon: Echelon;
  x: number;
  y: number;
  suppression: Suppression;
  cohesion: Cohesion;
  order: OrderKind;
  elements: ElementView[];
  counts: CountsView;
}

export interface EventView {
  id: number;
  tick: number;
  kind: EventKind;
  text: string;
  unitId: string | null;
}

export interface ObjectiveView {
  x: number;
  y: number;
  label: string;
}

export interface SessionView {
  tick: number;
  width: number;
  height: number;
  terrain: number[];
  units: UnitView[];
  contacts: ContactView[];
  viewSide: Side | null;
  events: EventView[];
  hash: string;
  status: RunStatus;
  seed: number;
  plan: PlanView | null;
  activeBranch: ActiveBranchView | null;
  redPosture: RedPosture;
  outcome: OutcomeView | null;
  coa: CoaReport | null;
  objective: ObjectiveView;
}

export interface DeterminismReport {
  equal: boolean;
  hashA: string;
  hashB: string;
  steps: number;
  eventsA: number;
  eventsB: number;
}

export type TaskKind =
  | "move"
  | "attack"
  | "defend"
  | "recon"
  | "resupply"
  | "hold";

export interface PlanPoint {
  x: number;
  y: number;
}

export interface ScheduleEntry {
  taskId: string;
  taskName: string;
  unitId: string;
  unitName: string;
  kind: TaskKind;
  start: number;
  end: number;
  duration: number;
  slack: number | null;
  distance: number;
  travelTime: number;
  fuel: number;
  binding: string[];
  rationale: string;
  dependsOn: string[];
  objective: PlanPoint | null;
  route: PlanPoint[];
}

export interface PlanConflict {
  kind: string;
  taskIds: string[];
  message: string;
}

export interface Trigger {
  atTick: number | null;
  event: string | null;
}

export interface BranchSummary {
  id: string;
  name: string;
  description: string;
  taskCount: number;
}

export interface DecisionPointView {
  id: string;
  name: string;
  trigger: Trigger;
  branchId: string;
  branchName: string;
  active: boolean;
}

export interface CoaVariantScore {
  variantId: string;
  variantName: string;
  runs: number;
  wins: number;
  avgScore: number;
  worstScore: number;
  avgBlueLosses: number;
  avgRedLosses: number;
}

export interface CoaEvaluation {
  id: string;
  name: string;
  tactic: string;
  score: number;
  blueLosses: number;
  redLosses: number;
  conflicts: number;
  selected: boolean;
  robustScore: number;
  winRate: number;
  worstScore: number;
  runs: number;
  variantScores: CoaVariantScore[];
}

export interface CoaReport {
  selected: string;
  selectedScore: number;
  candidates: CoaEvaluation[];
}

export interface ActiveBranchView {
  id: string;
  name: string;
  activatedAt: number;
  entries: ScheduleEntry[];
  conflicts: PlanConflict[];
}

export interface PlanView {
  id: string;
  version: number;
  author: string;
  hash: string;
  totalTasks: number;
  scheduledTasks: number;
  assumptions: string[];
  branches: BranchSummary[];
  decisionPoints: DecisionPointView[];
  entries: ScheduleEntry[];
  conflicts: PlanConflict[];
}
