import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import App from "./App";
import { demoPlan, demoSession, determinismReport } from "./test/fixtures";

const { invokeMock } = vi.hoisted(() => ({ invokeMock: vi.fn() }));

vi.mock("@tauri-apps/api/core", () => ({ invoke: invokeMock }));

describe("JointStaff desktop shell", () => {
  beforeEach(() => {
    invokeMock.mockReset();
    invokeMock.mockImplementation((command: string) => {
      switch (command) {
        case "get_world":
          return Promise.resolve(demoSession);
        case "reset_world":
          return Promise.resolve(demoSession);
        case "step_world":
          return Promise.resolve({
            ...demoSession,
            tick: 1,
            status: "running",
          });
        case "verify_determinism":
          return Promise.resolve(determinismReport);
        case "set_view":
          return Promise.resolve({
            ...demoSession,
            viewSide: "blue",
            units: demoSession.units.filter((unit) => unit.side === "blue"),
            contacts: [
              {
                unitId: "red-1",
                side: "red",
                x: 24,
                y: 7,
                lastSeenTick: 3,
                quality: "detected",
              },
            ],
          });
        case "load_coa":
          return Promise.resolve({
            ...demoSession,
            plan: { ...demoPlan, id: "coa-north", author: "参谋模型" },
          });
        case "inject_event":
          return Promise.resolve({
            ...demoSession,
            status: "running",
            activeBranch: {
              id: "b1",
              name: "抗反冲击预案",
              activatedAt: 0,
              conflicts: [],
              entries: [demoSession.plan!.entries[0]],
            },
          });
        default:
          return Promise.reject(new Error(`unexpected command: ${command}`));
      }
    });
  });

  it("loads the scenario and shows the roster", async () => {
    render(<App />);

    expect(await screen.findByText("蓝方第 1 坦克排")).toBeInTheDocument();
    expect(screen.getByText("红方第 1 坦克连")).toBeInTheDocument();
    expect(screen.getByText("待开始")).toBeInTheDocument();
    expect(invokeMock).toHaveBeenCalledWith("get_world");
  });

  it("selects a unit and shows the concrete element roster, not a health bar", async () => {
    const user = userEvent.setup();
    render(<App />);

    await user.click(await screen.findByText("蓝方第 1 坦克排"));

    expect(screen.getByText("装备与人员清单")).toBeInTheDocument();
    expect(screen.getByText("无抽象生命值")).toBeInTheDocument();
    expect(screen.getByText("穿甲弹")).toBeInTheDocument();
    expect(screen.getByText("车长")).toBeInTheDocument();
    expect(screen.queryByText(/生命值\s*\d/)).not.toBeInTheDocument();
  });

  it("advances one minute through the Tauri command", async () => {
    const user = userEvent.setup();
    render(<App />);

    await screen.findByText("蓝方第 1 坦克排");
    await user.click(screen.getByRole("button", { name: "单步 +1" }));

    await waitFor(() => {
      expect(invokeMock).toHaveBeenCalledWith("step_world", { steps: 1 });
    });
    expect(await screen.findByText("推演中")).toBeInTheDocument();
    expect(screen.getByText(/T\+001/)).toBeInTheDocument();
  });

  it("shows the determinism verification result", async () => {
    const user = userEvent.setup();
    render(<App />);

    await screen.findByText("蓝方第 1 坦克排");
    await user.click(screen.getByRole("button", { name: "校验确定性" }));

    expect(await screen.findByText(/确定性校验通过/)).toBeInTheDocument();
    expect(invokeMock).toHaveBeenCalledWith("verify_determinism", { steps: 60 });
  });

  it("shows the compiled plan, Gantt and schedule explanation", async () => {
    const user = userEvent.setup();
    render(<App />);

    await screen.findByText("蓝方第 1 坦克排");
    await user.click(screen.getByRole("button", { name: /计划/ }));

    expect(screen.getByText("作战计划 v1")).toBeInTheDocument();
    expect(screen.getByText("向高地东侧机动")).toBeInTheDocument();
    expect(screen.getByText("参谋模型方案评估")).toBeInTheDocument();
    expect(screen.getByText("选中评分 631")).toBeInTheDocument();

    await user.click(screen.getByText("夺取 3 号高地"));
    expect(
      screen.getByText("在炮火准备后从东南侧发起冲击。"),
    ).toBeInTheDocument();
    expect(screen.getByText("前置任务完成 30")).toBeInTheDocument();
    expect(screen.getByText("计划假设")).toBeInTheDocument();
  });

  it("injects a controller event and shows the activated branch", async () => {
    const user = userEvent.setup();
    render(<App />);

    await screen.findByText("蓝方第 1 坦克排");
    await user.click(screen.getByRole("button", { name: /计划/ }));
    await user.click(screen.getByRole("button", { name: "注入" }));

    await waitFor(() => {
      expect(invokeMock).toHaveBeenCalledWith("inject_event", {
        key: "red_reserve_detected",
      });
    });
    expect(await screen.findByText("已激活：抗反冲击预案")).toBeInTheDocument();
  });

  it("switches to a side view and hides unreported enemy units", async () => {
    const user = userEvent.setup();
    render(<App />);

    expect(await screen.findByText("红方第 1 坦克连")).toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: "蓝方" }));

    await waitFor(() => {
      expect(invokeMock).toHaveBeenCalledWith("set_view", { side: "blue" });
    });
    await waitFor(() => {
      expect(screen.queryByText("红方第 1 坦克连")).not.toBeInTheDocument();
    });
    expect(screen.getByText("蓝方第 1 坦克排")).toBeInTheDocument();
  });

  it("loads another COA for a what-if run", async () => {
    const user = userEvent.setup();
    render(<App />);

    await screen.findByText("蓝方第 1 坦克排");
    await user.click(screen.getByRole("button", { name: /计划/ }));
    await user.click(screen.getAllByRole("button", { name: "推演" })[0]);

    await waitFor(() => {
      expect(invokeMock).toHaveBeenCalledWith("load_coa", {
        coaId: "coa-north",
      });
    });
  });

  it("shows the dynamic end result", async () => {
    invokeMock.mockImplementation((command: string) => {
      if (command === "get_world") {
        return Promise.resolve({
          ...demoSession,
          tick: 87,
          status: "finished" as const,
          outcome: {
            winner: "blue" as const,
            reason: "红方完全失去战斗力。",
            endedAt: 87,
          },
        });
      }
      return Promise.reject(new Error(`unexpected command: ${command}`));
    });

    render(<App />);

    expect(await screen.findByText("蓝方胜利")).toBeInTheDocument();
    expect(screen.getByText(/红方完全失去战斗力/)).toBeInTheDocument();
    expect(screen.getByText("已结束")).toBeInTheDocument();
    expect(screen.getByText("T+087")).toBeInTheDocument();
  });

  it("renders the event log", async () => {
    render(<App />);

    expect(
      await screen.findByText("演习开始：蓝方奉命夺取 3 号高地。"),
    ).toBeInTheDocument();
    expect(screen.getByText("推演记录")).toBeInTheDocument();
  });
});
