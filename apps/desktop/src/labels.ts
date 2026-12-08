import type {
  Cohesion,
  CrewRole,
  CrewState,
  Echelon,
  ElementKind,
  EventKind,
  OrderKind,
  RedPosture,
  Side,
  SubsystemState,
  Suppression,
  TaskKind,
} from "./types";

export const SIDE_LABEL: Record<Side, string> = {
  blue: "蓝方",
  red: "红方",
};

export const ECHELON_LABEL: Record<Echelon, string> = {
  platoon: "排",
  company: "连",
};

export const KIND_LABEL: Record<ElementKind, string> = {
  tank: "坦克",
  ifv: "步战车",
  infantry: "步兵班",
  truck: "卡车",
  atgm: "反坦克组",
};

export const STATE_LABEL: Record<SubsystemState, string> = {
  ok: "完好",
  degraded: "受损",
  disabled: "失效",
  destroyed: "被毁",
};

export const CREW_ROLE_LABEL: Record<CrewRole, string> = {
  commander: "车长",
  gunner: "炮手",
  driver: "驾驶员",
  loader: "装填手",
  rifleman: "步枪手",
};

export const CREW_STATE_LABEL: Record<CrewState, string> = {
  ok: "在岗",
  wounded: "负伤",
  incapacitated: "失能",
  killed: "阵亡",
};

export const SUPPRESSION_LABEL: Record<Suppression, string> = {
  calm: "稳定",
  alert: "警觉",
  pinned: "被压制",
  paralyzed: "瘫痪",
};

export const COHESION_LABEL: Record<Cohesion, string> = {
  steady: "稳固",
  shaken: "动摇",
  broken: "崩溃",
};

export const ORDER_LABEL: Record<OrderKind, string> = {
  move: "机动",
  hold: "就地防御",
};

export const TASK_KIND_LABEL: Record<TaskKind, string> = {
  move: "机动",
  attack: "突击",
  defend: "防御",
  recon: "侦察",
  resupply: "补给",
  hold: "待机",
};

export const RED_POSTURE_LABEL: Record<RedPosture, string> = {
  hold: "防御",
  counterattack: "反冲击",
  withdraw: "退守",
};

export const EVENT_LABEL: Record<EventKind, string> = {
  move: "机动",
  detect: "侦察",
  shot: "射击",
  hit: "命中",
  damage: "损伤",
  casualty: "伤亡",
  destroyed: "被毁",
  suppress: "压制",
  decision: "决心",
  status: "态势",
};

export const AMMO_LABEL: Record<string, string> = {
  ap: "穿甲弹",
  he: "榴弹",
  rifle: "枪弹",
  atgm: "反坦克弹",
  supply: "物资",
};
