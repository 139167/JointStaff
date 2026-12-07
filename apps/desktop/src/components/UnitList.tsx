import { COHESION_LABEL, SIDE_LABEL, SUPPRESSION_LABEL } from "../labels";
import type { UnitView } from "../types";

interface Props {
  units: UnitView[];
  selectedUnitId: string | null;
  onSelect: (id: string) => void;
}

export function UnitList({ units, selectedUnitId, onSelect }: Props) {
  const blue = units.filter((unit) => unit.side === "blue");
  const red = units.filter((unit) => unit.side === "red");

  return (
    <div className="unit-list">
      {[
        { side: "blue" as const, items: blue },
        { side: "red" as const, items: red },
      ].map((group) => (
        <section key={group.side} className="unit-group">
          <header className={`unit-group-title ${group.side}`}>
            <span className="side-dot" />
            {SIDE_LABEL[group.side]}
            <span className="unit-count">{group.items.length}</span>
          </header>
          {group.items.map((unit) => {
            const selected = unit.id === selectedUnitId;
            const broken = unit.cohesion === "broken";
            return (
              <button
                key={unit.id}
                type="button"
                className={`unit-row ${selected ? "selected" : ""} ${broken ? "broken" : ""}`}
                onClick={() => onSelect(unit.id)}
              >
                <span className="unit-row-main">
                  <span className="unit-row-name">{unit.name}</span>
                  <span className="unit-row-meta">
                    ({unit.x}, {unit.y}) · {SUPPRESSION_LABEL[unit.suppression]} ·{" "}
                    {COHESION_LABEL[unit.cohesion]}
                  </span>
                </span>
                <span className="unit-row-strength">
                  {unit.counts.elementsOperational}/{unit.counts.elementsTotal}
                </span>
              </button>
            );
          })}
        </section>
      ))}
    </div>
  );
}
