import "@testing-library/jest-dom/vitest";
import { vi } from "vitest";

class ResizeObserverMock {
  observe() {}
  unobserve() {}
  disconnect() {}
}

globalThis.ResizeObserver = ResizeObserverMock as unknown as typeof ResizeObserver;

const noop = () => {};
const canvasContext = {
  canvas: null,
  clearRect: noop,
  fillRect: noop,
  strokeRect: noop,
  beginPath: noop,
  moveTo: noop,
  lineTo: noop,
  stroke: noop,
  arc: noop,
  fill: noop,
  fillText: noop,
  save: noop,
  restore: noop,
  setTransform: noop,
  setLineDash: noop,
  fillStyle: "",
  strokeStyle: "",
  lineWidth: 1,
  font: "",
  textAlign: "left",
  textBaseline: "alphabetic",
  globalAlpha: 1,
};

HTMLCanvasElement.prototype.getContext = vi.fn(
  () => canvasContext,
) as unknown as typeof HTMLCanvasElement.prototype.getContext;
