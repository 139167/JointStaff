import { invoke } from "@tauri-apps/api/core";
import type { DeterminismReport, SessionView } from "./types";

export const getWorld = (): Promise<SessionView> => invoke("get_world");

export const resetWorld = (): Promise<SessionView> => invoke("reset_world");

export const setView = (side: "all" | "blue" | "red"): Promise<SessionView> =>
  invoke("set_view", { side });

export const stepWorld = (steps: number): Promise<SessionView> =>
  invoke("step_world", { steps });

export const verifyDeterminism = (steps: number): Promise<DeterminismReport> =>
  invoke("verify_determinism", { steps });

export const injectEvent = (key: string): Promise<SessionView> =>
  invoke("inject_event", { key });

export const loadCoa = (coaId: string): Promise<SessionView> =>
  invoke("load_coa", { coaId });
