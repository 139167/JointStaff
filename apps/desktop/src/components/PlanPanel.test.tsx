import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { PlanPanel } from "./PlanPanel";
import { demoPlan, demoSession } from "../test/fixtures";

describe("PlanPanel", () => {
  it("renders conflicts and a clickable schedule row", async () => {
    const user = userEvent.setup();
    const onSelectUnit = vi.fn();
    const onInject = vi.fn();

    render(
      <PlanPanel
        plan={{
          ...demoPlan,
          conflicts: [
            {
              kind: "late",
              taskIds: ["t2"],
              message: "任务 t2 排不下：最早可完成 130，要求不晚于 95。",
            },
          ],
        }}
        coa={null}
        activeBranch={null}
        onSelectUnit={onSelectUnit}
        onInject={onInject}
      />,
    );

    expect(screen.getByText("1 处排程冲突")).toBeInTheDocument();
    expect(screen.getByText("排不下")).toBeInTheDocument();
    expect(screen.getByText(/最早可完成 130/)).toBeInTheDocument();

    await user.click(screen.getByText("夺取 3 号高地"));
    expect(onSelectUnit).toHaveBeenCalledWith("blue-1");
    expect(screen.getByText(/余量 32 分钟/)).toBeInTheDocument();
    expect(screen.getByText("决策点与预案")).toBeInTheDocument();

    await user.click(screen.getByRole("button", { name: "注入" }));
    expect(onInject).toHaveBeenCalledWith("red_reserve_detected");
  });

  it("previews another COA", async () => {
    const user = userEvent.setup();
    const onPreviewCoa = vi.fn();

    render(
      <PlanPanel
        plan={demoPlan}
        coa={demoSession.coa}
        activeBranch={null}
        onSelectUnit={vi.fn()}
        onPreviewCoa={onPreviewCoa}
      />,
    );

    await user.click(screen.getAllByRole("button", { name: "推演" })[0]);
    expect(onPreviewCoa).toHaveBeenCalledWith("coa-north");
  });

  it("shows the activated branch and its tasks", () => {
    render(
      <PlanPanel
        plan={demoPlan}
        coa={null}
        activeBranch={{
          id: "b1",
          name: "抗反冲击预案",
          activatedAt: 70,
          conflicts: [],
          entries: [
            {
              ...demoPlan.entries[0],
              taskId: "b1-t1",
              taskName: "高地抗反冲击",
              start: 70,
              end: 115,
            },
          ],
        }}
        onSelectUnit={vi.fn()}
      />,
    );

    expect(screen.getByText("已激活：抗反冲击预案")).toBeInTheDocument();
    expect(screen.getByText("T+70")).toBeInTheDocument();
    expect(screen.getByText("高地抗反冲击")).toBeInTheDocument();
    expect(screen.getByText("已激活")).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "注入" })).not.toBeInTheDocument();
  });
});
