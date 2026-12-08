import { useCallback, useEffect, useRef, useState } from "react";
import {
  getWorld,
  injectEvent,
  loadCoa,
  resetWorld,
  setView,
  stepWorld,
  verifyDeterminism,
} from "./api";
import { EventLog } from "./components/EventLog";
import { MapCanvas, TERRAIN_LEGEND } from "./components/MapCanvas";
import { PlanPanel } from "./components/PlanPanel";
import { UnitInspector } from "./components/UnitInspector";
import { UnitList } from "./components/UnitList";
import type { DeterminismReport, SessionView } from "./types";
import { RED_POSTURE_LABEL, SIDE_LABEL } from "./labels";
import "./App.css";

const STATUS_LABEL: Record<SessionView["status"], string> = {
  ready: "待开始",
  running: "推演中",
  finished: "已结束",
};

function App() {
  const [session, setSession] = useState<SessionView | null>(null);
  const [selectedUnitId, setSelectedUnitId] = useState<string | null>(null);
  const [playing, setPlaying] = useState(false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [report, setReport] = useState<DeterminismReport | null>(null);
  const [sidebarTab, setSidebarTab] = useState<"units" | "plan">("units");
  const busyRef = useRef(false);

  useEffect(() => {
    getWorld()
      .then(setSession)
      .catch((cause: unknown) => {
        setError(`无法载入想定：${String(cause)}`);
      });
  }, []);

  const step = useCallback(async (count: number) => {
    if (busyRef.current) return;
    busyRef.current = true;
    setBusy(true);
    try {
      const next = await stepWorld(count);
      setSession(next);
      if (next.status === "finished") {
        setPlaying(false);
      }
    } catch (cause: unknown) {
      setError(`推进一步失败：${String(cause)}`);
    } finally {
      busyRef.current = false;
      setBusy(false);
    }
  }, []);

  useEffect(() => {
    if (!playing) return;
    const timer = window.setInterval(() => {
      void step(1);
    }, 650);
    return () => window.clearInterval(timer);
  }, [playing, step]);

  const handleReset = async () => {
    setPlaying(false);
    try {
      const fresh = await resetWorld();
      setSession(fresh);
      setSelectedUnitId(null);
      setReport(null);
      setError(null);
    } catch (cause: unknown) {
      setError(`重置失败：${String(cause)}`);
    }
  };

  const handleView = async (side: "all" | "blue" | "red") => {
    if (busyRef.current) return;
    busyRef.current = true;
    setBusy(true);
    try {
      setSession(await setView(side));
      setSelectedUnitId(null);
    } catch (cause: unknown) {
      setError(`切换视角失败：${String(cause)}`);
    } finally {
      busyRef.current = false;
      setBusy(false);
    }
  };

  const handlePreviewCoa = async (coaId: string) => {
    if (busyRef.current) return;
    busyRef.current = true;
    setBusy(true);
    try {
      setSession(await loadCoa(coaId));
      setSelectedUnitId(null);
      setReport(null);
    } catch (cause: unknown) {
      setError(`加载方案失败：${String(cause)}`);
    } finally {
      busyRef.current = false;
      setBusy(false);
    }
  };

  const handleInject = async (key: string) => {
    if (busyRef.current) return;
    busyRef.current = true;
    setBusy(true);
    try {
      setSession(await injectEvent(key));
    } catch (cause: unknown) {
      setError(`注入事件失败：${String(cause)}`);
    } finally {
      busyRef.current = false;
      setBusy(false);
    }
  };

  const handleVerify = async () => {
    setReport(null);
    try {
      setReport(await verifyDeterminism(60));
    } catch (cause: unknown) {
      setError(`校验失败：${String(cause)}`);
    }
  };

  const selectedUnit =
    session?.units.find((unit) => unit.id === selectedUnitId) ?? null;
  const finished = session?.status === "finished";
  const disabled = !session || busy || finished;

  return (
    <div className="app-shell">
      <header className="app-header">
        <div className="brand">
          <span className="brand-mark">JS</span>
          <div>
            <h1>JointStaff</h1>
            <p>联合参谋计划与推演工作台 · 营级锚点演示</p>
          </div>
        </div>
        <div className="header-status">
          <span className={`status-pill ${session?.status ?? "loading"}`}>
            {session ? STATUS_LABEL[session.status] : "载入中"}
          </span>
          <span className="tick-readout">
            T+{String(session?.tick ?? 0).padStart(3, "0")}
          </span>
          <div className="view-toggle" role="group" aria-label="视角">
            <button
              type="button"
              className={!session?.viewSide ? "active" : ""}
              onClick={() => void handleView("all")}
              disabled={busy}
            >
              导调
            </button>
            <button
              type="button"
              className={session?.viewSide === "blue" ? "active" : ""}
              onClick={() => void handleView("blue")}
              disabled={busy}
            >
              蓝方
            </button>
            <button
              type="button"
              className={session?.viewSide === "red" ? "active" : ""}
              onClick={() => void handleView("red")}
              disabled={busy}
            >
              红方
            </button>
          </div>
          <span className={`red-posture ${session?.redPosture ?? "hold"}`}>
            红方 {session ? RED_POSTURE_LABEL[session.redPosture] : "—"}
          </span>
          <span className="hash-readout" title={session?.hash ?? ""}>
            状态哈希 {session ? shortHash(session.hash) : "—"}
          </span>
        </div>
      </header>

      {error && (
        <div className="banner banner-error">
          {error}
          <button type="button" className="banner-close" onClick={() => setError(null)}>
            ×
          </button>
        </div>
      )}

      {session?.outcome && (
        <div
          className={`banner ${
            session.outcome.winner ? "banner-ok" : "banner-error"
          }`}
        >
          <strong>
            {session.outcome.winner
              ? `${SIDE_LABEL[session.outcome.winner]}胜利`
              : "平局"}
          </strong>
          <span>
            {session.outcome.reason} T+{session.outcome.endedAt}
          </span>
        </div>
      )}

      {report && (
        <div className={`banner ${report.equal ? "banner-ok" : "banner-error"}`}>
          <strong>{report.equal ? "确定性校验通过" : "确定性校验失败"}</strong>
          <span>
            独立跑两局，各 {report.steps} 步，事件数 {report.eventsA} /{" "}
            {report.eventsB}，哈希 {shortHash(report.hashA)} / {shortHash(report.hashB)}
          </span>
        </div>
      )}

      <main className="app-main">
        <section className="map-panel">
          <div className="map-toolbar">
            <div className="toolbar-group">
              <button type="button" onClick={() => void step(1)} disabled={disabled}>
                单步 +1
              </button>
              <button type="button" onClick={() => void step(5)} disabled={disabled}>
                +5 分钟
              </button>
              <button type="button" onClick={() => void step(10)} disabled={disabled}>
                +10 分钟
              </button>
              <button
                type="button"
                className={playing ? "danger" : "primary"}
                onClick={() => setPlaying((value) => !value)}
                disabled={!session || finished || busy}
              >
                {playing ? "暂停" : "连续推演"}
              </button>
            </div>
            <div className="toolbar-group">
              <button type="button" className="ghost" onClick={handleVerify} disabled={busy}>
                校验确定性
              </button>
              <button type="button" className="ghost" onClick={() => void handleReset()}>
                重置想定
              </button>
            </div>
          </div>

          <div className="map-wrap">
            {session ? (
              <MapCanvas
                session={session}
                plan={session.plan}
                selectedUnitId={selectedUnitId}
                onSelectUnit={setSelectedUnitId}
              />
            ) : (
              <div className="map-loading">正在载入想定…</div>
            )}
            <div className="map-legend">
              <span className="legend-title">地形</span>
              {TERRAIN_LEGEND.map((item) => (
                <span key={item.label} className="legend-item">
                  <i style={{ background: item.color }} />
                  {item.label}
                </span>
              ))}
              <span className="legend-divider" />
              <span className="legend-item">
                <i className="legend-blue" />
                蓝方
              </span>
              <span className="legend-item">
                <i className="legend-red" />
                红方
              </span>
            </div>
          </div>
        </section>

        <aside className="sidebar">
          <div className="sidebar-tabs">
            <button
              type="button"
              className={sidebarTab === "units" ? "active" : ""}
              onClick={() => setSidebarTab("units")}
            >
              编制
            </button>
            <button
              type="button"
              className={sidebarTab === "plan" ? "active" : ""}
              onClick={() => setSidebarTab("plan")}
            >
              计划
              {session?.plan && session.plan.conflicts.length > 0 && (
                <span className="tab-badge">{session.plan.conflicts.length}</span>
              )}
            </button>
          </div>

          {sidebarTab === "units" ? (
            <>
              <UnitList
                units={session?.units ?? []}
                selectedUnitId={selectedUnitId}
                onSelect={setSelectedUnitId}
              />
              <div className="sidebar-scroll">
                <UnitInspector unit={selectedUnit} />
              </div>
            </>
          ) : (
            <div className="sidebar-scroll">
              <PlanPanel
                plan={session?.plan ?? null}
                coa={session?.coa ?? null}
                activeBranch={session?.activeBranch ?? null}
                onSelectUnit={setSelectedUnitId}
                onInject={(key) => void handleInject(key)}
                onPreviewCoa={(id) => void handlePreviewCoa(id)}
              />
            </div>
          )}
        </aside>
      </main>

      <EventLog events={session?.events ?? []} />

      <footer className="app-footer">
        <span>固定步长 1 分钟 · 种子 {session?.seed ?? 42} · 无血条裁决</span>
        <span className="muted">
          当前版本：单机营级演示；动态结束条件（歼灭/占领巩固/增援到达），局域网协作在后续里程碑接入。
        </span>
      </footer>
    </div>
  );
}

function shortHash(hash: string): string {
  return hash ? `${hash.slice(0, 10)}…` : "—";
}

export default App;
