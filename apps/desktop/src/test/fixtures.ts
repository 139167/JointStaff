import type {
  DeterminismReport,
  ElementView,
  PlanView,
  SessionView,
  UnitView,
} from "../types";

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

export const demoPlan: PlanView = {
  id: "demo-plan",
  version: 1,
  author: "导调组",
  hash: "c".repeat(64),
  totalTasks: 2,
  scheduledTasks: 2,
  assumptions: ["红方主阵地仍在 3 号高地及其东侧。"],
  branches: [
    {
      id: "b1",
      name: "抗反冲击预案",
      description: "发现红方预备队投入后转入防御。",
      taskCount: 2,
    },
  ],
  decisionPoints: [
    {
      id: "dp1",
      name: "红方预备队是否投入",
      trigger: { atTick: null, event: "red_reserve_detected" },
      branchId: "b1",
      branchName: "抗反冲击预案",
      active: false,
    },
  ],
  conflicts: [],
  entries: [
    {
      taskId: "t1",
      taskName: "向高地东侧机动",
      unitId: "blue-1",
      unitName: "蓝方第 1 坦克排",
      kind: "move",
      start: 0,
      end: 30,
      duration: 30,
      slack: 30,
      distance: 20,
      travelTime: 25,
      fuel: 40,
      binding: ["计划最早开始 0", "路线耗时 25 分钟"],
      rationale: "沿道路隐蔽接近，避免过早暴露。",
      dependsOn: [],
      objective: { x: 20, y: 7 },
      route: [
        { x: 4, y: 15 },
        { x: 20, y: 7 },
      ],
    },
    {
      taskId: "t2",
      taskName: "夺取 3 号高地",
      unitId: "blue-1",
      unitName: "蓝方第 1 坦克排",
      kind: "attack",
      start: 35,
      end: 63,
      duration: 28,
      slack: 32,
      distance: 3,
      travelTime: 3,
      fuel: 6,
      binding: ["前置任务完成 30", "计划最早开始 35"],
      rationale: "在炮火准备后从东南侧发起冲击。",
      dependsOn: ["t1"],
      objective: { x: 22, y: 6 },
      route: [
        { x: 20, y: 7 },
        { x: 22, y: 6 },
      ],
    },
  ],
};

export const demoSession: SessionView = {
  tick: 0,
  width: 30,
  height: 20,
  terrain: Array.from({ length: 600 }, () => 0),
  units: [blueUnit, redUnit],
  contacts: [],
  viewSide: null,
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
  plan: demoPlan,
  activeBranch: null,
  redPosture: "hold",
  outcome: null,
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
