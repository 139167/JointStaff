import type { DeterminismReport, ElementView, SessionView, UnitView } from "../types";

const tank: ElementView = {
  id: "blue-1-e0",
  kind: "tank",
  x: 4,
  y: 15,
  mobility: "ok",
  firepower: "ok",
  sensors: "ok",
  comms: "ok",
  crew: [
    { id: "blue-1-e0-c0", role: "commander", state: "ok" },
    { id: "blue-1-e0-c1", role: "gunner", state: "ok" },
    { id: "blue-1-e0-c2", role: "driver", state: "wounded" },
  ],
  ammo: [
    { kind: "ap", rounds: 12 },
    { kind: "he", rounds: 6 },
  ],
  fuel: 480,
  destroyed: false,
  lastEvent: null,
};

const blueUnit: UnitView = {
  id: "blue-1",
  name: "蓝方第 1 坦克排",
  side: "blue",
  echelon: "platoon",
  x: 4,
  y: 15,
  suppression: "calm",
  cohesion: "steady",
  order: "move",
  elements: [tank],
  counts: {
    elementsTotal: 1,
    elementsOperational: 1,
    personnelTotal: 3,
    personnelFit: 2,
    destroyed: 0,
  },
};

const redUnit: UnitView = {
  ...blueUnit,
  id: "red-1",
  name: "红方第 1 坦克连",
  side: "red",
  echelon: "company",
  x: 24,
  y: 7,
  elements: [
    {
      ...tank,
      id: "red-1-e0",
      x: 24,
      y: 7,
    },
  ],
};

export const demoSession: SessionView = {
  tick: 0,
  width: 30,
  height: 20,
  terrain: Array.from({ length: 600 }, () => 0),
  units: [blueUnit, redUnit],
  events: [
    {
      id: 1,
      tick: 0,
      kind: "status",
      text: "演习开始：蓝方奉命夺取 3 号高地。",
      unitId: null,
    },
  ],
  hash: "a".repeat(64),
  status: "ready",
  seed: 42,
  objective: { x: 22, y: 6, label: "3 号高地" },
};

export const determinismReport: DeterminismReport = {
  equal: true,
  hashA: "b".repeat(64),
  hashB: "b".repeat(64),
  steps: 60,
  eventsA: 12,
  eventsB: 12,
};
