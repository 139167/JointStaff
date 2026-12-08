use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

use crate::plan::{ActiveBranchView, Branch, DecisionPoint, PlanView};

pub const MAP_W: i32 = 30;
pub const MAP_H: i32 = 20;
pub const MAX_TICKS: u32 = 120;
pub const OBJECTIVE_X: i32 = 22;
pub const OBJECTIVE_Y: i32 = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Side {
    Blue,
    Red,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Echelon {
    Platoon,
    Company,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Terrain {
    Plain,
    Road,
    Forest,
    Hill,
    Town,
    Water,
}

impl Terrain {
    pub fn code(self) -> u8 {
        match self {
            Terrain::Plain => 0,
            Terrain::Road => 1,
            Terrain::Forest => 2,
            Terrain::Hill => 3,
            Terrain::Town => 4,
            Terrain::Water => 5,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum SubsystemState {
    Ok,
    Degraded,
    Disabled,
    Destroyed,
}

impl SubsystemState {
    pub fn is_usable(self) -> bool {
        matches!(self, SubsystemState::Ok | SubsystemState::Degraded)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum CrewRole {
    Commander,
    Gunner,
    Driver,
    Loader,
    Rifleman,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum CrewState {
    Ok,
    Wounded,
    Incapacitated,
    Killed,
}

impl CrewState {
    pub fn fit(self) -> bool {
        matches!(self, CrewState::Ok)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ContactQuality {
    Detected,
    Identified,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Contact {
    pub unit_id: String,
    pub side: Side,
    pub x: i32,
    pub y: i32,
    pub last_seen_tick: u32,
    pub quality: ContactQuality,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ContactView {
    pub unit_id: String,
    pub side: Side,
    pub x: i32,
    pub y: i32,
    pub last_seen_tick: u32,
    pub quality: ContactQuality,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OutcomeView {
    pub winner: Option<Side>,
    pub reason: String,
    pub ended_at: u32,
}

#[derive(Clone, Debug)]
pub struct Outcome {
    pub winner: Option<Side>,
    pub reason: String,
    pub ended_at: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Suppression {
    Calm,
    Alert,
    Pinned,
    Paralyzed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Cohesion {
    Steady,
    Shaken,
    Broken,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum OrderKind {
    Move,
    Hold,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ElementKind {
    Tank,
    Ifv,
    Infantry,
    Truck,
    Atgm,
}

impl ElementKind {
    pub fn label(self) -> &'static str {
        match self {
            ElementKind::Tank => "坦克",
            ElementKind::Ifv => "步战车",
            ElementKind::Infantry => "步兵班",
            ElementKind::Truck => "卡车",
            ElementKind::Atgm => "反坦克组",
        }
    }

    pub fn weapon_range(self) -> i32 {
        match self {
            ElementKind::Tank => 10,
            ElementKind::Ifv => 7,
            ElementKind::Infantry => 4,
            ElementKind::Atgm => 12,
            ElementKind::Truck => 0,
        }
    }

    pub fn base_hit(self) -> u32 {
        match self {
            ElementKind::Tank => 720,
            ElementKind::Ifv => 620,
            ElementKind::Infantry => 460,
            ElementKind::Atgm => 780,
            ElementKind::Truck => 100,
        }
    }

    pub fn ammo_type(self) -> &'static str {
        match self {
            ElementKind::Tank => "ap",
            ElementKind::Ifv => "ap",
            ElementKind::Infantry => "rifle",
            ElementKind::Atgm => "atgm",
            ElementKind::Truck => "supply",
        }
    }

    pub fn is_vehicle(self) -> bool {
        matches!(
            self,
            ElementKind::Tank | ElementKind::Ifv | ElementKind::Truck
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum EventKind {
    Move,
    Detect,
    Shot,
    Hit,
    Damage,
    Casualty,
    Destroyed,
    Suppress,
    Decision,
    Status,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum RedPosture {
    Hold,
    Counterattack,
    Withdraw,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RedProfile {
    pub id: String,
    pub name: String,
    pub commit_radius: i32,
    pub withdraw_ratio: u32,
}

#[derive(Clone, Debug)]
pub struct RedAgentState {
    pub reserve_committed: bool,
    pub posture: RedPosture,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum RunStatus {
    Ready,
    Running,
    Finished,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CrewMember {
    pub id: String,
    pub role: CrewRole,
    pub state: CrewState,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Element {
    pub id: String,
    pub kind: ElementKind,
    pub x: i32,
    pub y: i32,
    pub mobility: SubsystemState,
    pub firepower: SubsystemState,
    pub sensors: SubsystemState,
    pub comms: SubsystemState,
    pub crew: Vec<CrewMember>,
    pub ammo: BTreeMap<String, u32>,
    pub fuel: u32,
    pub destroyed: bool,
    pub last_event: Option<String>,
}

impl Element {
    pub fn crew_fit(&self) -> u32 {
        self.crew.iter().filter(|c| c.state.fit()).count() as u32
    }

    pub fn crew_total(&self) -> u32 {
        self.crew.len() as u32
    }

    pub fn ammo_left(&self) -> u32 {
        *self.ammo.get(self.kind.ammo_type()).unwrap_or(&0)
    }

    pub fn expend_round(&mut self) -> bool {
        if let Some(v) = self.ammo.get_mut(self.kind.ammo_type())
            && *v > 0
        {
            *v -= 1;
            return true;
        }
        false
    }

    pub fn can_fire(&self) -> bool {
        !self.destroyed
            && self.firepower.is_usable()
            && self.crew_fit() > 0
            && self.kind.weapon_range() > 0
            && self.ammo_left() > 0
    }

    pub fn is_operational(&self) -> bool {
        !self.destroyed && self.mobility != SubsystemState::Destroyed
    }

    pub fn has_fuel(&self) -> bool {
        !self.kind.is_vehicle() || self.fuel > 0
    }

    pub fn view(&self) -> ElementView {
        ElementView {
            id: self.id.clone(),
            kind: self.kind,
            x: self.x,
            y: self.y,
            mobility: self.mobility,
            firepower: self.firepower,
            sensors: self.sensors,
            comms: self.comms,
            crew: self
                .crew
                .iter()
                .map(|c| CrewView {
                    id: c.id.clone(),
                    role: c.role,
                    state: c.state,
                })
                .collect(),
            ammo: self
                .ammo
                .iter()
                .map(|(kind, rounds)| AmmoView {
                    kind: kind.clone(),
                    rounds: *rounds,
                })
                .collect(),
            fuel: self.fuel,
            destroyed: self.destroyed,
            last_event: self.last_event.clone(),
        }
    }
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Unit {
    pub id: String,
    pub name: String,
    pub side: Side,
    pub echelon: Echelon,
    pub x: i32,
    pub y: i32,
    pub elements: Vec<Element>,
    pub order: OrderKind,
    pub target: (i32, i32),
    pub suppression: u8,
    pub cohesion: Cohesion,
    pub target_unit: Option<String>,
    pub under_fire: bool,
}

impl Unit {
    pub fn suppression_state(&self) -> Suppression {
        match self.suppression {
            0 => Suppression::Calm,
            1 => Suppression::Alert,
            2..=3 => Suppression::Pinned,
            _ => Suppression::Paralyzed,
        }
    }

    pub fn has_operational(&self) -> bool {
        self.elements.iter().any(|e| e.is_operational())
    }

    pub fn view(&self) -> UnitView {
        let elements: Vec<ElementView> = self.elements.iter().map(|e| e.view()).collect();
        let personnel_total: u32 = self.elements.iter().map(|e| e.crew_total()).sum();
        let personnel_fit: u32 = self.elements.iter().map(|e| e.crew_fit()).sum();
        let elements_operational =
            self.elements.iter().filter(|e| e.is_operational()).count() as u32;
        let destroyed = self.elements.iter().filter(|e| e.destroyed).count() as u32;
        UnitView {
            id: self.id.clone(),
            name: self.name.clone(),
            side: self.side,
            echelon: self.echelon,
            x: self.x,
            y: self.y,
            suppression: self.suppression_state(),
            cohesion: self.cohesion,
            order: self.order,
            elements,
            counts: CountsView {
                elements_total: self.elements.len() as u32,
                elements_operational,
                personnel_total,
                personnel_fit,
                destroyed,
            },
        }
    }
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScheduledCommand {
    pub tick: u32,
    pub unit_id: String,
    pub order: OrderKind,
    pub target: (i32, i32),
    pub task_id: String,
    pub task_name: String,
    pub plan_version: u32,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Event {
    pub id: u64,
    pub tick: u32,
    pub kind: EventKind,
    pub text: String,
    pub unit_id: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CoaVariantScore {
    pub variant_id: String,
    pub variant_name: String,
    pub runs: usize,
    pub wins: usize,
    pub avg_score: i32,
    pub worst_score: i32,
    pub avg_blue_losses: u32,
    pub avg_red_losses: u32,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CoaEvaluation {
    pub id: String,
    pub name: String,
    pub tactic: String,
    pub score: i32,
    pub blue_losses: u32,
    pub red_losses: u32,
    pub conflicts: usize,
    pub selected: bool,
    pub robust_score: i32,
    pub win_rate: u32,
    pub worst_score: i32,
    pub runs: usize,
    pub variant_scores: Vec<CoaVariantScore>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CoaReport {
    pub selected: String,
    pub selected_score: i32,
    pub candidates: Vec<CoaEvaluation>,
}

#[derive(Clone, Debug)]
pub struct World {
    pub tick: u32,
    pub seed: u64,
    pub rng: crate::rng::Rng,
    pub terrain: Vec<Terrain>,
    pub units: Vec<Unit>,
    pub events: Vec<Event>,
    pub next_event_id: u64,
    pub hash: String,
    pub status: RunStatus,
    pub pending_commands: Vec<ScheduledCommand>,
    pub plan: Option<PlanView>,
    pub branches: Vec<Branch>,
    pub decision_points: Vec<DecisionPoint>,
    pub activated_branches: BTreeSet<String>,
    pub active_branch: Option<ActiveBranchView>,
    pub injected_events: BTreeSet<String>,
    pub signals: BTreeSet<String>,
    pub red_agent: RedAgentState,
    pub red_profile: RedProfile,
    pub blue_contacts: BTreeMap<String, Contact>,
    pub red_contacts: BTreeMap<String, Contact>,
    pub objective_holder: Option<Side>,
    pub hold_ticks: u32,
    pub outcome: Option<Outcome>,
    pub reinforcements_spawned: BTreeSet<Side>,
    pub coa: Option<CoaReport>,
    pub coa_plans: Vec<crate::plan::Plan>,
}

impl World {
    pub fn push_event(&mut self, kind: EventKind, text: impl Into<String>, unit_id: Option<&str>) {
        self.next_event_id += 1;
        self.events.push(Event {
            id: self.next_event_id,
            tick: self.tick,
            kind,
            text: text.into(),
            unit_id: unit_id.map(|s| s.to_string()),
        });
        if self.events.len() > 2000 {
            let excess = self.events.len() - 2000;
            self.events.drain(0..excess);
        }
    }

    pub fn contacts(&self, side: Side) -> &BTreeMap<String, Contact> {
        match side {
            Side::Blue => &self.blue_contacts,
            Side::Red => &self.red_contacts,
        }
    }

    pub fn contacts_mut(&mut self, side: Side) -> &mut BTreeMap<String, Contact> {
        match side {
            Side::Blue => &mut self.blue_contacts,
            Side::Red => &mut self.red_contacts,
        }
    }

    pub fn view(&self) -> SessionView {
        self.view_for(None)
    }

    pub fn view_for(&self, view_side: Option<Side>) -> SessionView {
        let start = self.events.len().saturating_sub(200);
        SessionView {
            tick: self.tick,
            width: MAP_W,
            height: MAP_H,
            terrain: self.terrain.iter().map(|t| t.code()).collect(),
            units: self
                .units
                .iter()
                .filter(|unit| view_side.is_none_or(|side| unit.side == side))
                .map(|unit| unit.view())
                .collect(),
            contacts: match view_side {
                Some(side) => self
                    .contacts(side)
                    .values()
                    .map(|contact| ContactView {
                        unit_id: contact.unit_id.clone(),
                        side: contact.side,
                        x: contact.x,
                        y: contact.y,
                        last_seen_tick: contact.last_seen_tick,
                        quality: contact.quality,
                    })
                    .collect(),
                None => Vec::new(),
            },
            view_side,
            events: self.events[start..].iter().map(EventView::from).collect(),
            hash: self.hash.clone(),
            status: self.status,
            seed: self.seed,
            plan: self.plan.clone(),
            active_branch: self.active_branch.clone(),
            red_posture: self.red_agent.posture,
            red_profile: self.red_profile.clone(),
            coa: self.coa.clone(),
            outcome: self.outcome.as_ref().map(|outcome| OutcomeView {
                winner: outcome.winner,
                reason: outcome.reason.clone(),
                ended_at: outcome.ended_at,
            }),
            objective: ObjectiveView {
                x: OBJECTIVE_X,
                y: OBJECTIVE_Y,
                label: "3 号高地".to_string(),
            },
        }
    }

    pub fn compute_hash(&self) -> String {
        use sha2::{Digest, Sha256};

        let mut s = String::new();
        let plan_hash = self
            .plan
            .as_ref()
            .map(|plan| plan.hash.as_str())
            .unwrap_or("none");
        let active_branch = self
            .active_branch
            .as_ref()
            .map(|branch| branch.id.as_str())
            .unwrap_or("none");
        let injected: Vec<&String> = self.injected_events.iter().collect();
        let signals: Vec<&String> = self.signals.iter().collect();
        s.push_str(&format!(
            "v1|tick={}|status={:?}|plan={}|branch={}|injected={:?}|signals={:?}|red={:?}:{}:{}|rng={:?}|",
            self.tick,
            self.status,
            plan_hash,
            active_branch,
            injected,
            signals,
            self.red_agent.posture,
            self.red_agent.reserve_committed as u8,
            self.red_profile.id,
            self.rng.state()
        ));
        s.push_str(&format!(
            "objective={:?}:{}:spawned={:?}:outcome={:?}|",
            self.objective_holder,
            self.hold_ticks,
            self.reinforcements_spawned,
            self.outcome.as_ref().map(|outcome| (
                outcome.winner,
                outcome.reason.as_str(),
                outcome.ended_at
            ))
        ));

        for (label, contacts) in [("blue", &self.blue_contacts), ("red", &self.red_contacts)] {
            for contact in contacts.values() {
                s.push_str(&format!(
                    "K:{}:{}:{}:{}:{}:{:?}:",
                    label,
                    contact.unit_id,
                    contact.x,
                    contact.y,
                    contact.last_seen_tick,
                    contact.quality
                ));
            }
        }

        let mut units: Vec<&Unit> = self.units.iter().collect();
        units.sort_by(|a, b| a.id.cmp(&b.id));
        for u in units {
            s.push_str(&format!(
                "U:{}:{}:{}:{}:{}:{:?}:{:?}:{:?}:",
                u.id, u.x, u.y, u.suppression, u.under_fire as u8, u.cohesion, u.order, u.side
            ));
            let mut elements: Vec<&Element> = u.elements.iter().collect();
            elements.sort_by(|a, b| a.id.cmp(&b.id));
            for e in elements {
                s.push_str(&format!(
                    "E:{}:{:?}:{:?}:{:?}:{:?}:{:?}:{}:{}:{}:{}:",
                    e.id,
                    e.kind,
                    e.mobility,
                    e.firepower,
                    e.sensors,
                    e.comms,
                    e.destroyed as u8,
                    e.fuel,
                    e.ammo_left(),
                    e.crew_fit()
                ));
                let mut crew: Vec<&CrewMember> = e.crew.iter().collect();
                crew.sort_by(|a, b| a.id.cmp(&b.id));
                for c in crew {
                    s.push_str(&format!("C:{}:{:?}:", c.id, c.state));
                }
                for (kind, rounds) in &e.ammo {
                    s.push_str(&format!("A:{}={};", kind, rounds));
                }
            }
        }

        let digest = Sha256::digest(s.as_bytes());
        digest.iter().map(|b| format!("{:02x}", b)).collect()
    }
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionView {
    pub tick: u32,
    pub width: i32,
    pub height: i32,
    pub terrain: Vec<u8>,
    pub units: Vec<UnitView>,
    pub contacts: Vec<ContactView>,
    pub view_side: Option<Side>,
    pub events: Vec<EventView>,
    pub hash: String,
    pub status: RunStatus,
    pub seed: u64,
    pub plan: Option<PlanView>,
    pub active_branch: Option<ActiveBranchView>,
    pub red_posture: RedPosture,
    pub red_profile: RedProfile,
    pub outcome: Option<OutcomeView>,
    pub coa: Option<CoaReport>,
    pub objective: ObjectiveView,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ObjectiveView {
    pub x: i32,
    pub y: i32,
    pub label: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UnitView {
    pub id: String,
    pub name: String,
    pub side: Side,
    pub echelon: Echelon,
    pub x: i32,
    pub y: i32,
    pub suppression: Suppression,
    pub cohesion: Cohesion,
    pub order: OrderKind,
    pub elements: Vec<ElementView>,
    pub counts: CountsView,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CountsView {
    pub elements_total: u32,
    pub elements_operational: u32,
    pub personnel_total: u32,
    pub personnel_fit: u32,
    pub destroyed: u32,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ElementView {
    pub id: String,
    pub kind: ElementKind,
    pub x: i32,
    pub y: i32,
    pub mobility: SubsystemState,
    pub firepower: SubsystemState,
    pub sensors: SubsystemState,
    pub comms: SubsystemState,
    pub crew: Vec<CrewView>,
    pub ammo: Vec<AmmoView>,
    pub fuel: u32,
    pub destroyed: bool,
    pub last_event: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CrewView {
    pub id: String,
    pub role: CrewRole,
    pub state: CrewState,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AmmoView {
    pub kind: String,
    pub rounds: u32,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EventView {
    pub id: u64,
    pub tick: u32,
    pub kind: EventKind,
    pub text: String,
    pub unit_id: Option<String>,
}

impl From<&Event> for EventView {
    fn from(e: &Event) -> Self {
        EventView {
            id: e.id,
            tick: e.tick,
            kind: e.kind,
            text: e.text.clone(),
            unit_id: e.unit_id.clone(),
        }
    }
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeterminismReport {
    pub equal: bool,
    pub hash_a: String,
    pub hash_b: String,
    pub steps: u32,
    pub events_a: usize,
    pub events_b: usize,
}
