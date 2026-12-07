import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { PlanPanel } from "./PlanPanel";
import { demoPlan } from "../test/fixtures";

describe("PlanPanel", () => {
  it("renders conflicts and a clickable schedule row", async () => {
    const user = userEvent.setup();
    const onSelectUnit = vi.fn();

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
        onSelectUnit={onSelectUnit}
      />,
    );

    expect(screen.getByText("1 处排程冲突")).toBeInTheDocument();
    expect(screen.getByText("排不下")).toBeInTheDocument();
    expect(screen.getByText(/最早可完成 130/)).toBeInTheDocument();

    await user.click(screen.getByText("夺取 3 号高地"));
    expect(onSelectUnit).toHaveBeenCalledWith("blue-1");
    expect(screen.getByText(/余量 32 分钟/)).toBeInTheDocument();
  });
});
