import { useEffect, useRef, useState } from "react";
import type { MouseEvent } from "react";
import type { PlanView, SessionView, UnitView } from "../types";

interface Props {
  session: SessionView;
  plan: PlanView | null;
  selectedUnitId: string | null;
  onSelectUnit: (id: string | null) => void;
}

interface ViewTransform {
  cell: number;
  originX: number;
  originY: number;
}

export const TERRAIN_LEGEND = [
  { label: "平原", color: "#39473c" },
  { label: "道路", color: "#6d6049" },
  { label: "森林", color: "#26422e" },
  { label: "高地", color: "#5c4b30" },
  { label: "城镇", color: "#4a4a55" },
  { label: "水域", color: "#1d3a4a" },
];

const TERRAIN_COLORS = TERRAIN_LEGEND.map((item) => item.color);

export function MapCanvas({ session, plan, selectedUnitId, onSelectUnit }: Props) {
  const canvasRef = useRef<HTMLCanvasElement | null>(null);
  const transformRef = useRef<ViewTransform>({ cell: 24, originX: 0, originY: 0 });
  const [resizeToken, setResizeToken] = useState(0);

  useEffect(() => {
    const canvas = canvasRef.current;
    const parent = canvas?.parentElement;
    if (!canvas || !parent) return;

    const observer = new ResizeObserver(() => {
      setResizeToken((token) => token + 1);
    });
    observer.observe(parent);
    return () => observer.disconnect();
  }, []);

  useEffect(() => {
    const canvas = canvasRef.current;
    const parent = canvas?.parentElement;
    if (!canvas || !parent) return;

    const width = Math.max(1, parent.clientWidth);
    const height = Math.max(1, parent.clientHeight);
    const dpr = window.devicePixelRatio || 1;

    canvas.width = Math.floor(width * dpr);
    canvas.height = Math.floor(height * dpr);
    canvas.style.width = `${width}px`;
    canvas.style.height = `${height}px`;

    const context = canvas.getContext("2d");
    if (!context) return;

    context.setTransform(dpr, 0, 0, dpr, 0, 0);
    drawMap(context, width, height, session, plan, selectedUnitId, transformRef);
  }, [session, selectedUnitId, resizeToken]);

  const handleClick = (event: MouseEvent<HTMLCanvasElement>) => {
    const canvas = canvasRef.current;
    if (!canvas) return;

    const rect = canvas.getBoundingClientRect();
    const { cell, originX, originY } = transformRef.current;
    const gridX = Math.floor((event.clientX - rect.left - originX) / cell);
    const gridY = Math.floor((event.clientY - rect.top - originY) / cell);

    let best: { id: string; distance: number } | null = null;
    for (const unit of session.units) {
      const distance = Math.hypot(unit.x - gridX, unit.y - gridY);
      if (distance <= 1.15 && (!best || distance < best.distance)) {
        best = { id: unit.id, distance };
      }
    }

    onSelectUnit(best?.id ?? null);
  };

  return (
    <canvas
      ref={canvasRef}
      className="map-canvas"
      onClick={handleClick}
      aria-label="战术地图"
    />
  );
}

function drawMap(
  ctx: CanvasRenderingContext2D,
  width: number,
  height: number,
  session: SessionView,
  plan: PlanView | null,
  selectedUnitId: string | null,
  transformRef: { current: ViewTransform },
) {
  ctx.clearRect(0, 0, width, height);

  const padding = 20;
  const cell = Math.max(
    8,
    Math.floor(
      Math.min(
        (width - padding * 2) / session.width,
        (height - padding * 2) / session.height,
      ),
    ),
  );
  const mapWidth = cell * session.width;
  const mapHeight = cell * session.height;
  const originX = Math.floor((width - mapWidth) / 2);
  const originY = Math.floor((height - mapHeight) / 2);

  transformRef.current = { cell, originX, originY };

  ctx.fillStyle = "#0e1216";
  ctx.fillRect(0, 0, width, height);

  for (let y = 0; y < session.height; y += 1) {
    for (let x = 0; x < session.width; x += 1) {
      const code = session.terrain[y * session.width + x] ?? 0;
      const px = originX + x * cell;
      const py = originY + y * cell;
      ctx.fillStyle = TERRAIN_COLORS[code] ?? TERRAIN_COLORS[0];
      ctx.fillRect(px, py, cell, cell);
      decorateTerrain(ctx, code, px, py, cell, x, y);
    }
  }

  if (cell >= 14) {
    ctx.strokeStyle = "rgba(220, 232, 240, 0.06)";
    ctx.lineWidth = 1;
    for (let x = 0; x <= session.width; x += 1) {
      const px = originX + x * cell + 0.5;
      ctx.beginPath();
      ctx.moveTo(px, originY);
      ctx.lineTo(px, originY + mapHeight);
      ctx.stroke();
    }
    for (let y = 0; y <= session.height; y += 1) {
      const py = originY + y * cell + 0.5;
      ctx.beginPath();
      ctx.moveTo(originX, py);
      ctx.lineTo(originX + mapWidth, py);
      ctx.stroke();
    }
  }

  drawObjective(ctx, session, originX, originY, cell);
  drawPlanRoutes(ctx, session, plan, selectedUnitId, originX, originY, cell);
  drawContacts(ctx, session, originX, originY, cell);

  const ordered = [...session.units].sort((a, b) => {
    if (a.side !== b.side) return a.side === "red" ? -1 : 1;
    return a.y - b.y;
  });

  for (const unit of ordered) {
    drawUnit(ctx, unit, originX, originY, cell, unit.id === selectedUnitId);
  }

  ctx.strokeStyle = "rgba(220, 232, 240, 0.18)";
  ctx.lineWidth = 1;
  ctx.strokeRect(originX + 0.5, originY + 0.5, mapWidth - 1, mapHeight - 1);
}

function drawPlanRoutes(
  ctx: CanvasRenderingContext2D,
  session: SessionView,
  plan: PlanView | null,
  selectedUnitId: string | null,
  originX: number,
  originY: number,
  cell: number,
) {
  if (!plan) return;

  const sideByUnit = new Map(session.units.map((unit) => [unit.id, unit.side]));
  const routes = plan.entries.filter((entry) => entry.route.length > 1);

  for (const selectedPass of [false, true]) {
    for (const entry of routes) {
      const selected = entry.unitId === selectedUnitId;
      if (selected !== selectedPass) continue;

      const side = sideByUnit.get(entry.unitId);
      ctx.save();
      ctx.strokeStyle = selected
        ? "#ffd166"
        : side === "blue"
          ? "rgba(77, 158, 240, 0.5)"
          : "rgba(232, 93, 93, 0.45)";
      ctx.lineWidth = selected ? 2.5 : 1.5;
      ctx.setLineDash(selected ? [] : [4, 4]);
      ctx.beginPath();

      entry.route.forEach((point, index) => {
        const px = originX + (point.x + 0.5) * cell;
        const py = originY + (point.y + 0.5) * cell;
        if (index === 0) {
          ctx.moveTo(px, py);
        } else {
          ctx.lineTo(px, py);
        }
      });
      ctx.stroke();
      ctx.setLineDash([]);

      const first = entry.route[0];
      const last = entry.route[entry.route.length - 1];
      ctx.fillStyle = selected ? "#ffd166" : "rgba(220, 232, 240, 0.5)";
      for (const point of [first, last]) {
        ctx.beginPath();
        ctx.arc(
          originX + (point.x + 0.5) * cell,
          originY + (point.y + 0.5) * cell,
          Math.max(2, cell * 0.08),
          0,
          Math.PI * 2,
        );
        ctx.fill();
      }
      ctx.restore();
    }
  }
}

function decorateTerrain(
  ctx: CanvasRenderingContext2D,
  code: number,
  px: number,
  py: number,
  cell: number,
  x: number,
  y: number,
) {
  if (cell < 12) return;

  if (code === 2) {
    ctx.fillStyle = "rgba(116, 168, 122, 0.35)";
    for (let i = 0; i < 3; i += 1) {
      const dx = ((x * 7 + y * 3 + i * 11) % 60) / 60;
      const dy = ((x * 5 + y * 7 + i * 17) % 60) / 60;
      const r = Math.max(1.5, cell * 0.08);
      ctx.beginPath();
      ctx.arc(px + 5 + dx * (cell - 10), py + 5 + dy * (cell - 10), r, 0, Math.PI * 2);
      ctx.fill();
    }
  } else if (code === 3) {
    ctx.strokeStyle = "rgba(196, 160, 96, 0.35)";
    ctx.lineWidth = 1;
    const cx = px + cell / 2;
    const cy = py + cell / 2;
    for (let i = 1; i <= 2; i += 1) {
      ctx.beginPath();
      ctx.arc(cx, cy, (cell / 2.4) * (i / 2), Math.PI * 1.1, Math.PI * 1.9);
      ctx.stroke();
    }
  } else if (code === 4) {
    ctx.fillStyle = "rgba(210, 214, 226, 0.22)";
    const size = Math.max(2, cell * 0.16);
    ctx.fillRect(px + cell * 0.2, py + cell * 0.25, size, size);
    ctx.fillRect(px + cell * 0.55, py + cell * 0.4, size, size);
    ctx.fillRect(px + cell * 0.35, py + cell * 0.62, size, size);
  } else if (code === 5) {
    ctx.strokeStyle = "rgba(120, 190, 220, 0.28)";
    ctx.lineWidth = 1;
    for (let i = 0; i < 2; i += 1) {
      const wy = py + cell * (0.35 + i * 0.3);
      ctx.beginPath();
      ctx.moveTo(px + 3, wy);
      ctx.lineTo(px + cell - 3, wy);
      ctx.stroke();
    }
  }
}

function drawObjective(
  ctx: CanvasRenderingContext2D,
  session: SessionView,
  originX: number,
  originY: number,
  cell: number,
) {
  const cx = originX + (session.objective.x + 0.5) * cell;
  const cy = originY + (session.objective.y + 0.5) * cell;
  const radius = Math.max(6, cell * 0.42);

  ctx.strokeStyle = "#f2c14e";
  ctx.lineWidth = 2;
  ctx.beginPath();
  ctx.arc(cx, cy, radius, 0, Math.PI * 2);
  ctx.stroke();

  ctx.fillStyle = "rgba(242, 193, 78, 0.14)";
  ctx.fill();

  ctx.fillStyle = "#f2c14e";
  ctx.font = "600 11px 'SF Pro Text', system-ui, sans-serif";
  ctx.textAlign = "center";
  ctx.fillText(session.objective.label, cx, cy - radius - 6);
}

function drawContacts(
  ctx: CanvasRenderingContext2D,
  session: SessionView,
  originX: number,
  originY: number,
  cell: number,
) {
  if (!session.viewSide) return;

  for (const contact of session.contacts) {
    const cx = originX + (contact.x + 0.5) * cell;
    const cy = originY + (contact.y + 0.5) * cell;
    const size = Math.max(12, cell * 0.5);
    const half = size / 2;
    const color = contact.side === "red" ? "#e85d5d" : "#4d9ef0";

    ctx.save();
    ctx.globalAlpha = 0.72;
    ctx.strokeStyle = color;
    ctx.lineWidth = 1.5;
    ctx.setLineDash([3, 3]);
    ctx.strokeRect(cx - half, cy - half, size, size);
    ctx.setLineDash([]);

    ctx.fillStyle = color;
    ctx.font = `700 ${Math.max(9, Math.floor(size * 0.45))}px 'SF Mono', ui-monospace, monospace`;
    ctx.textAlign = "center";
    ctx.textBaseline = "middle";
    ctx.fillText("?", cx, cy + 0.5);

    ctx.font = "9px 'SF Pro Text', system-ui, sans-serif";
    ctx.textBaseline = "top";
    ctx.fillStyle = "rgba(235, 244, 250, 0.72)";
    const quality = contact.quality === "identified" ? "识别" : "接触";
    ctx.fillText(`${quality} T+${contact.lastSeenTick}`, cx, cy + half + 3);
    ctx.restore();
  }
}

function drawUnit(
  ctx: CanvasRenderingContext2D,
  unit: UnitView,
  originX: number,
  originY: number,
  cell: number,
  selected: boolean,
) {
  const cx = originX + (unit.x + 0.5) * cell;
  const cy = originY + (unit.y + 0.5) * cell;
  const size = Math.max(14, cell * 0.64);
  const half = size / 2;

  const destroyed = unit.counts.elementsOperational === 0;
  const baseColor = destroyed
    ? "#4b5055"
    : unit.side === "blue"
      ? "#4d9ef0"
      : "#e85d5d";

  ctx.save();

  if (selected) {
    ctx.strokeStyle = "#ffd166";
    ctx.lineWidth = 2;
    ctx.strokeRect(cx - half - 4, cy - half - 4, size + 8, size + 8);
  }

  ctx.fillStyle = baseColor;
  ctx.globalAlpha = destroyed ? 0.5 : 0.92;
  ctx.fillRect(cx - half, cy - half, size, size);

  ctx.globalAlpha = 1;
  ctx.strokeStyle = "rgba(8, 12, 16, 0.75)";
  ctx.lineWidth = 1;
  ctx.strokeRect(cx - half, cy - half, size, size);

  ctx.fillStyle = "#081018";
  ctx.font = `700 ${Math.max(9, Math.floor(size * 0.38))}px 'SF Mono', ui-monospace, monospace`;
  ctx.textAlign = "center";
  ctx.textBaseline = "middle";
  ctx.fillText(unitCode(unit.id), cx, cy + 0.5);

  const operational = unit.counts.elementsOperational;
  const total = unit.counts.elementsTotal;
  const pipSize = Math.max(2, Math.floor(size * 0.11));
  const gap = pipSize + 1;
  const startX = cx - ((total * gap) / 2) + gap / 2;
  const pipY = cy + half - pipSize - 2;

  for (let i = 0; i < total; i += 1) {
    ctx.fillStyle = i < operational ? "#0b1116" : "rgba(245, 245, 245, 0.4)";
    ctx.fillRect(startX + i * gap - pipSize / 2, pipY, pipSize, pipSize);
  }

  if (unit.suppression === "pinned" || unit.suppression === "paralyzed") {
    ctx.fillStyle = "#f2c14e";
    ctx.font = "700 10px 'SF Pro Text', system-ui, sans-serif";
    ctx.textAlign = "left";
    ctx.fillText("压", cx + half + 3, cy - half + 2);
  }

  if (cell >= 26) {
    ctx.fillStyle = "rgba(230, 238, 245, 0.78)";
    ctx.font = "10px 'SF Pro Text', system-ui, sans-serif";
    ctx.textAlign = "center";
    ctx.textBaseline = "top";
    ctx.fillText(shortName(unit.name), cx, cy + half + 4);
  }

  ctx.restore();
}

function unitCode(id: string): string {
  const [side, index] = id.split("-");
  const prefix = side === "blue" ? "B" : "R";
  const suffix = (index ?? "?").toUpperCase();
  return `${prefix}${suffix === "LOG" ? "L" : suffix}`;
}

function shortName(name: string): string {
  return name.replace("蓝方", "").replace("红方", "").replace("第 ", "");
}
