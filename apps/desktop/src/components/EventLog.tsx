import { EVENT_LABEL } from "../labels";
import type { EventView } from "../types";

interface Props {
  events: EventView[];
}

export function EventLog({ events }: Props) {
  const items = [...events].reverse();

  return (
    <section className="event-panel">
      <header className="event-head">
        <h3>推演记录</h3>
        <span className="muted small">最近 200 条 · 事件可追溯到单位与时刻</span>
      </header>
      <div className="event-list">
        {items.length === 0 && <p className="muted event-empty">暂无事件。</p>}
        {items.map((event) => (
          <div key={event.id} className={`event-row event-${event.kind}`}>
            <span className="event-tick">T+{String(event.tick).padStart(3, "0")}</span>
            <span className={`event-kind kind-${event.kind}`}>
              {EVENT_LABEL[event.kind]}
            </span>
            <span className="event-text">{event.text}</span>
          </div>
        ))}
      </div>
    </section>
  );
}
