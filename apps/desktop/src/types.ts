export type Side = "blue" | "red";
export type Echelon = "platoon" | "company";
export type SubsystemState = "ok" | "degraded" | "disabled" | "destroyed";
export type CrewRole = "commander" | "gunner" | "driver" | "loader" | "rifleman";
export type CrewState = "ok" | "wounded" | "incapacitated" | "killed";
export type Suppression = "calm" | "alert" | "pinned" | "paralyzed";
export type Cohesion = "steady" | "shaken" | "broken";
export type OrderKind = "move" | "hold";
export type RunStatus = "ready" | "running" | "finished";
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
  events: EventView[];
  hash: string;
  status: RunStatus;
  seed: number;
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
