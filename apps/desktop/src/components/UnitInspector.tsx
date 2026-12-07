import {
  AMMO_LABEL,
  COHESION_LABEL,
  CREW_ROLE_LABEL,
  CREW_STATE_LABEL,
  ECHELON_LABEL,
  KIND_LABEL,
  ORDER_LABEL,
  SIDE_LABEL,
  STATE_LABEL,
  SUPPRESSION_LABEL,
} from "../labels";
import type { ElementView, SubsystemState, UnitView } from "../types";

interface Props {
  unit: UnitView | null;
}

export function UnitInspector({ unit }: Props) {
  if (!unit) {
    return (
      <div className="inspector-empty">
        <span className="empty-mark">+</span>
        <p>在地图或编制列表中选择一个单位。</p>
        <p className="muted">
          这里会显示它的车辆、部件、乘员、弹药和油料清单，而不是一条血条。
        </p>
      </div>
    );
  }

  return (
    <div className="inspector">
      <header className="inspector-head">
        <div>
          <h3>{unit.name}</h3>
          <p className="muted">
            {SIDE_LABEL[unit.side]} · {ECHELON_LABEL[unit.echelon]} · 坐标 ({unit.x},{" "}
            {unit.y})
          </p>
        </div>
        <span className={`side-badge ${unit.side}`}>{SIDE_LABEL[unit.side]}</span>
      </header>

      <div className="tag-row">
        <Tag label="行动" value={ORDER_LABEL[unit.order]} />
        <Tag label="压制" value={SUPPRESSION_LABEL[unit.suppression]} />
        <Tag label="凝聚力" value={COHESION_LABEL[unit.cohesion]} />
      </div>

      <div className="count-grid">
        <Count
          label="可用分队"
          value={`${unit.counts.elementsOperational}/${unit.counts.elementsTotal}`}
        />
        <Count
          label="可战人员"
          value={`${unit.counts.personnelFit}/${unit.counts.personnelTotal}`}
        />
        <Count label="损失装备" value={`${unit.counts.destroyed}`} />
      </div>

      <section className="element-section">
        <header className="section-title">
          <span>装备与人员清单</span>
          <span className="muted small">无抽象生命值</span>
        </header>
        {unit.elements.map((element) => (
          <ElementCard key={element.id} element={element} />
        ))}
      </section>
    </div>
  );
}

function ElementCard({ element }: { element: ElementView }) {
  return (
    <article className={`element-card ${element.destroyed ? "destroyed" : ""}`}>
      <header className="element-head">
        <div>
          <h4>
            {KIND_LABEL[element.kind]}
            <span className="element-id">{element.id}</span>
          </h4>
          {element.lastEvent ? (
            <p className="element-note">{element.lastEvent}</p>
          ) : (
            <p className="element-note muted">状态正常</p>
          )}
        </div>
        {element.destroyed && <span className="destroyed-badge">被毁</span>}
      </header>

      <div className="subsystem-row">
        <Subsystem label="机动" state={element.mobility} />
        <Subsystem label="火力" state={element.firepower} />
        <Subsystem label="观瞄" state={element.sensors} />
        <Subsystem label="通信" state={element.comms} />
      </div>

      <div className="element-body">
        <div className="crew-list">
          {element.crew.map((crew) => (
            <span
              key={crew.id}
              className={`crew crew-${crew.state}`}
              title={`${CREW_ROLE_LABEL[crew.role]}：${CREW_STATE_LABEL[crew.state]}`}
            >
              {CREW_ROLE_LABEL[crew.role]}
              <em>{CREW_STATE_LABEL[crew.state]}</em>
            </span>
          ))}
        </div>
        <div className="supply-line">
          {element.ammo.map((ammo) => (
            <span key={ammo.kind} className="ammo">
              {AMMO_LABEL[ammo.kind] ?? ammo.kind}
              <strong>{ammo.rounds}</strong>
            </span>
          ))}
          {element.kind !== "infantry" && element.kind !== "atgm" && (
            <span className="fuel">油料 <strong>{element.fuel} L</strong></span>
          )}
        </div>
      </div>
    </article>
  );
}

function Subsystem({ label, state }: { label: string; state: SubsystemState }) {
  return (
    <span className={`subsystem subsystem-${state}`}>
      <span className="subsystem-label">{label}</span>
      <span className="subsystem-state">{STATE_LABEL[state]}</span>
    </span>
  );
}

function Tag({ label, value }: { label: string; value: string }) {
  return (
    <span className="tag">
      {label}
      <strong>{value}</strong>
    </span>
  );
}

function Count({ label, value }: { label: string; value: string }) {
  return (
    <div className="count">
      <span className="count-value">{value}</span>
      <span className="count-label">{label}</span>
    </div>
  );
}
