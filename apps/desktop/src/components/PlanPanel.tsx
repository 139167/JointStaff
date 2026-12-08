import { useState } from "react";
import { TASK_KIND_LABEL } from "../labels";
import type {
  ActiveBranchView,
  CoaReport,
  DecisionPointView,
  PlanView,
  ScheduleEntry,
  Trigger,
} from "../types";

interface Props {
  plan: PlanView | null;
  coa: CoaReport | null;
  activeBranch: ActiveBranchView | null;
  onSelectUnit: (id: string) => void;
  onInject?: (key: string) => void;
  onPreviewCoa?: (id: string) => void;
}

const TOTAL_MINUTES = 120;

const CONFLICT_LABEL: Record<string, string> = {
  late: "排不下",
  cycle: "依赖成环",
  unknown_unit: "单位不存在",
  unknown_dependency: "依赖不存在",
  duplicate_task: "任务重复",
  out_of_bounds: "目标越界",
  unreachable: "目标不可达",
  empty_window: "时间窗为空",
};

export function PlanPanel({
  plan,
  coa,
  activeBranch,
  onSelectUnit,
  onInject,
  onPreviewCoa,
}: Props) {
  const [selectedTaskId, setSelectedTaskId] = useState<string | null>(null);

  if (!plan) {
    return (
      <div className="inspector-empty">
        <span className="empty-mark">∅</span>
        <p>这份想定还没有发布计划。</p>
      </div>
    );
  }

  const selected =
    plan.entries.find((entry) => entry.taskId === selectedTaskId) ?? null;
  const entries = [...plan.entries].sort(
    (a, b) =>
      a.start - b.start ||
      a.unitId.localeCompare(b.unitId) ||
      a.taskId.localeCompare(b.taskId),
  );

  return (
    <div className="plan-panel">
      <header className="plan-head">
        <div>
          <h3>作战计划 v{plan.version}</h3>
          <p className="muted small">
            {plan.author} · {plan.scheduledTasks}/{plan.totalTasks} 个任务已排程
          </p>
        </div>
        <span className="plan-hash" title={plan.hash}>
          {plan.hash.slice(0, 8)}…
        </span>
      </header>

      <CoaSection
        coa={coa}
        currentPlanId={plan.id}
        onPreview={onPreviewCoa}
      />

      {plan.conflicts.length > 0 ? (
        <div className="plan-conflicts">
          <strong>{plan.conflicts.length} 处排程冲突</strong>
          {plan.conflicts.map((conflict, index) => (
            <p key={`${conflict.kind}-${index}`}>
              <span className="conflict-kind">
                {CONFLICT_LABEL[conflict.kind] ?? conflict.kind}
              </span>
              {conflict.message}
            </p>
          ))}
        </div>
      ) : (
        <div className="plan-ok">没有排程冲突，命令表已生成。</div>
      )}

      <DecisionSection
        decisionPoints={plan.decisionPoints}
        activeBranch={activeBranch}
        onInject={onInject}
      />

      <div className="gantt">
        <div className="gantt-scale">
          <span className="gantt-label">任务 / 单位</span>
          <span className="gantt-track gantt-scale-track">
            {[0, 30, 60, 90, 120].map((minute) => (
              <span
                key={minute}
                className="gantt-tick-label"
                style={{ left: `${(minute / TOTAL_MINUTES) * 100}%` }}
              >
                {minute}
              </span>
            ))}
          </span>
        </div>

        {entries.map((entry) => (
          <GanttRow
            key={entry.taskId}
            entry={entry}
            selected={entry.taskId === selectedTaskId}
            onClick={() => {
              setSelectedTaskId(entry.taskId);
              onSelectUnit(entry.unitId);
            }}
          />
        ))}
      </div>

      {activeBranch && (
        <section className="active-branch">
          <header>
            <strong>已激活：{activeBranch.name}</strong>
            <span>T+{activeBranch.activatedAt}</span>
          </header>
          {activeBranch.entries.map((entry) => (
            <div key={entry.taskId} className="active-branch-row">
              <span>{entry.taskName}</span>
              <em>
                {entry.unitName} · T+{entry.start}–{entry.end}
              </em>
            </div>
          ))}
        </section>
      )}

      {selected && <PlanDetail entry={selected} />}

      {plan.assumptions.length > 0 && (
        <section className="plan-assumptions">
          <h4>计划假设</h4>
          <ul>
            {plan.assumptions.map((assumption) => (
              <li key={assumption}>{assumption}</li>
            ))}
          </ul>
        </section>
      )}
    </div>
  );
}

function CoaSection({
  coa,
  currentPlanId,
  onPreview,
}: {
  coa: CoaReport | null;
  currentPlanId: string;
  onPreview?: (id: string) => void;
}) {
  if (!coa) return null;

  return (
    <section className="coa-section">
      <header>
        <h4>参谋模型方案评估</h4>
        <span className="coa-score">选中评分 {coa.selectedScore}</span>
      </header>
      {coa.candidates.map((candidate) => (
        <div
          key={candidate.id}
          className={`coa-row ${candidate.selected ? "selected" : ""}`}
        >
          <div className="coa-main">
            <strong>{candidate.name}</strong>
            <em>{candidate.tactic}</em>
          </div>
          <div
            className="coa-metrics"
            title={candidate.variantScores
              .map(
                (variant) =>
                  `${variant.variantName}: ${variant.wins}/${variant.runs} 胜，最差 ${variant.worstScore}`,
              )
              .join("；")}
          >
            <span className="coa-number">{candidate.robustScore}</span>
            <span>
              胜率 {(candidate.winRate / 10).toFixed(0)}% · 最差{" "}
              {candidate.worstScore} · {candidate.runs} 局
            </span>
            <span>
              蓝损 {candidate.blueLosses} / 红损 {candidate.redLosses}
            </span>
          </div>
          <button
            type="button"
            className="coa-preview"
            disabled={candidate.id === currentPlanId}
            onClick={() => onPreview?.(candidate.id)}
          >
            {candidate.id === currentPlanId ? "当前" : "推演"}
          </button>
        </div>
      ))}
    </section>
  );
}

function DecisionSection({
  decisionPoints,
  activeBranch,
  onInject,
}: {
  decisionPoints: DecisionPointView[];
  activeBranch: ActiveBranchView | null;
  onInject?: (key: string) => void;
}) {
  if (decisionPoints.length === 0) return null;

  return (
    <section className="plan-decisions">
      <h4>决策点与预案</h4>
      {decisionPoints.map((point) => {
        const active = activeBranch?.id === point.branchId;
        return (
          <div key={point.id} className={`decision ${active ? "active" : ""}`}>
            <div className="decision-main">
              <strong>{point.name}</strong>
              <p>
                {point.branchName} · {triggerLabel(point.trigger)}
              </p>
            </div>
            {active ? (
              <span className="active-badge">已激活</span>
            ) : (
              point.trigger.event && (
                <button
                  type="button"
                  className="inject-button"
                  onClick={() => onInject?.(point.trigger.event as string)}
                >
                  注入
                </button>
              )
            )}
          </div>
        );
      })}
    </section>
  );
}

function triggerLabel(trigger: Trigger): string {
  const parts: string[] = [];
  if (trigger.atTick !== null) parts.push(`T+${trigger.atTick}`);
  if (trigger.event) parts.push(`事件 ${trigger.event}`);
  return parts.length > 0 ? parts.join(" 或 ") : "手动触发";
}

function GanttRow({
  entry,
  selected,
  onClick,
}: {
  entry: ScheduleEntry;
  selected: boolean;
  onClick: () => void;
}) {
  const left = Math.min(100, (entry.start / TOTAL_MINUTES) * 100);
  const width = Math.max(
    1,
    Math.min(100 - left, ((entry.end - entry.start) / TOTAL_MINUTES) * 100),
  );

  return (
    <button
      type="button"
      className={`gantt-row ${selected ? "selected" : ""}`}
      onClick={onClick}
      title={`${entry.taskName}：${entry.start}–${entry.end} 分钟`}
    >
      <span className="gantt-label">
        <strong>{entry.taskName}</strong>
        <em>
          {entry.unitName} · {TASK_KIND_LABEL[entry.kind]}
        </em>
      </span>
      <span className="gantt-track">
        <span
          className={`gantt-bar kind-${entry.kind}`}
          style={{ left: `${left}%`, width: `${width}%` }}
        />
        {entry.slack !== null && (
          <span
            className="gantt-slack"
            style={{ left: `${((entry.end + entry.slack) / TOTAL_MINUTES) * 100}%` }}
            title={`余量 ${entry.slack} 分钟`}
          />
        )}
      </span>
    </button>
  );
}

function PlanDetail({ entry }: { entry: ScheduleEntry }) {
  return (
    <section className="plan-detail">
      <header>
        <div>
          <h4>{entry.taskName}</h4>
          <p className="muted small">
            {entry.unitName} · {TASK_KIND_LABEL[entry.kind]} · T+{entry.start} 至 T+
            {entry.end}
          </p>
        </div>
        <span className="plan-window">
          余量 {entry.slack === null ? "—" : `${entry.slack} 分钟`}
        </span>
      </header>

      <p className="plan-rationale">{entry.rationale}</p>

      <div className="plan-metrics">
        <span>
          里程 <strong>{entry.distance}</strong> 格
        </span>
        <span>
          路线耗时 <strong>{entry.travelTime}</strong> 分钟
        </span>
        <span>
          预计油耗 <strong>{entry.fuel}</strong> 升
        </span>
        <span>
          依赖 <strong>{entry.dependsOn.length === 0 ? "无" : entry.dependsOn.join(", ")}</strong>
        </span>
      </div>

      <div className="plan-binding">
        <span className="binding-title">排程依据</span>
        {entry.binding.length === 0 && <span className="muted">无特殊约束</span>}
        {entry.binding.map((reason) => (
          <span key={reason} className="binding-chip">
            {reason}
          </span>
        ))}
      </div>
    </section>
  );
}
