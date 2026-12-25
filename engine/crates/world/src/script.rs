//! Validated typed rules that submit requests at a host dispatch boundary.

use crate::scene::{ObjectId, Scene};
use rg_core::{EntityId, EventId};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

const MAX_NODES: usize = 128;
const MAX_ACTIVATIONS: usize = 256;

/// Host-defined boolean flag key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FlagId(pub u16);

/// An authored operation. Edges refer to indices in the same graph.
#[derive(Debug, Clone, Copy)]
pub enum Node {
    /// Request a flag change on the activation owner.
    SetFlag {
        /// Flag to change.
        flag: FlagId,
        /// Requested value.
        value: bool,
        /// Next node.
        next: usize,
    },
    /// Branch on the effective state of a scene object.
    IfEnabled {
        /// Scene-local target. A missing target takes the false branch.
        object: ObjectId,
        /// Next node for an enabled target.
        yes: usize,
        /// Next node for an absent or disabled target.
        no: usize,
    },
    /// Resume on a future dispatch boundary.
    Wait {
        /// Positive delay in simulation ticks.
        ticks: u32,
        /// Node at which to resume.
        next: usize,
    },
    /// Complete this activation.
    End,
}

impl Node {
    fn immediate_edges(self) -> [Option<usize>; 2] {
        match self {
            Self::SetFlag { next, .. } => [Some(next), None],
            Self::IfEnabled { yes, no, .. } => [Some(yes), Some(no)],
            Self::Wait { .. } | Self::End => [None, None],
        }
    }
}

/// Graph validation or tick admission error.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum ScriptError {
    /// Missing entry or a graph larger than the runtime limit.
    #[error("invalid script entry or graph size")]
    InvalidGraph,
    /// A node references an index outside the graph.
    #[error("bad script edge at node {0}")]
    InvalidEdge(usize),
    /// Waits must advance time.
    #[error("zero-tick wait at node {0}")]
    ZeroWait(usize),
    /// A loop can run without yielding.
    #[error("script contains an immediate cycle")]
    ImmediateCycle,
    /// Dispatch has already passed the requested boundary.
    #[error("script dispatch ticks must strictly increase")]
    TickOrder,
    /// Caller submitted more than the bounded number of triggers.
    #[error("too many script triggers at this boundary")]
    TooManyTriggers,
}

/// A validated rule definition with one entry.
#[derive(Debug)]
pub struct Script {
    entry: usize,
    nodes: Vec<Node>,
}

impl Script {
    /// Validate all edges and bound the work in one activation slice.
    pub fn new(entry: usize, nodes: Vec<Node>) -> Result<Self, ScriptError> {
        if nodes.len() > MAX_NODES || entry >= nodes.len() {
            return Err(ScriptError::InvalidGraph);
        }
        let mut incoming = vec![0; nodes.len()];
        for (index, node) in nodes.iter().copied().enumerate() {
            if let Node::Wait { ticks, next } = node {
                if ticks == 0 {
                    return Err(ScriptError::ZeroWait(index));
                }
                if next >= nodes.len() {
                    return Err(ScriptError::InvalidEdge(index));
                }
            }
            for next in node.immediate_edges().into_iter().flatten() {
                *incoming
                    .get_mut(next)
                    .ok_or(ScriptError::InvalidEdge(index))? += 1;
            }
        }
        let mut ready: VecDeque<_> = (0..nodes.len())
            .filter(|&index| incoming[index] == 0)
            .collect();
        let mut visited = 0;
        while let Some(index) = ready.pop_front() {
            visited += 1;
            for next in nodes[index].immediate_edges().into_iter().flatten() {
                incoming[next] -= 1;
                if incoming[next] == 0 {
                    ready.push_back(next);
                }
            }
        }
        if visited != nodes.len() {
            return Err(ScriptError::ImmediateCycle);
        }
        Ok(Self { entry, nodes })
    }
}

/// A committed fact delivered to this script for one owner.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Trigger {
    /// Live entity that owns the activation.
    pub owner: EntityId,
    /// Unique triggering fact at this tick.
    pub fact: EventId,
}

/// A typed request for the host to validate and commit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FlagRequest {
    /// Owner and original fact.
    pub trigger: Trigger,
    /// Host-owned flag to change.
    pub flag: FlagId,
    /// Requested value.
    pub value: bool,
}

/// Output of one dispatch boundary.
#[derive(Debug, Default)]
pub struct Dispatch {
    /// Staged requests in dispatch order.
    pub requests: Vec<FlagRequest>,
    /// Activations that could not schedule a wait. Their current requests were discarded.
    pub rejected: Vec<Trigger>,
}

/// Per-rule activation state owned by the world host.
#[derive(Debug)]
pub struct ScriptRunner {
    script: Script,
    last_tick: Option<u64>,
    timers: BTreeMap<(u64, Trigger), usize>,
}

impl ScriptRunner {
    /// Bind the validated rule for repeated dispatch.
    pub fn new(script: Script) -> Self {
        Self {
            script,
            last_tick: None,
            timers: BTreeMap::new(),
        }
    }

    /// Resume due work before new facts, ordered by due tick, owner and source fact.
    /// Stale or disabled owners lose pending waits at the dispatch boundary.
    pub fn advance(
        &mut self,
        tick: u64,
        scene: &Scene,
        triggers: &[Trigger],
    ) -> Result<Dispatch, ScriptError> {
        if self.last_tick.is_some_and(|last| tick <= last) {
            return Err(ScriptError::TickOrder);
        }
        if triggers.len() > MAX_ACTIVATIONS {
            return Err(ScriptError::TooManyTriggers);
        }
        self.last_tick = Some(tick);
        let enabled = |owner| scene.get(owner).is_some_and(|entity| entity.is_enabled());
        self.timers.retain(|(_, trigger), _| enabled(trigger.owner));
        let mut due = Vec::new();
        while let Some((&(when, _), _)) = self.timers.first_key_value() {
            if when > tick {
                break;
            }
            let ((_, trigger), node) = self.timers.pop_first().unwrap();
            due.push((trigger, node));
        }
        let admitted: BTreeSet<_> = triggers
            .iter()
            .copied()
            .filter(|trigger| {
                trigger.fact.epoch == scene.epoch()
                    && trigger.fact.tick == tick
                    && enabled(trigger.owner)
            })
            .collect();

        let mut output = Dispatch::default();
        const MAX_NODES_PER_ACTIVATION: usize = MAX_NODES * 2;
        for (trigger, node) in due.into_iter().chain(
            admitted
                .into_iter()
                .map(|trigger| (trigger, self.script.entry)),
        ) {
            let mut node_index = node;
            let request_start = output.requests.len();
            let mut fuel = MAX_NODES_PER_ACTIVATION;
            loop {
                if fuel == 0 {
                    output.requests.truncate(request_start);
                    output.rejected.push(trigger);
                    break;
                }
                fuel -= 1;
                match self.script.nodes[node_index] {
                    Node::SetFlag { flag, value, next } => {
                        output.requests.push(FlagRequest {
                            trigger,
                            flag,
                            value,
                        });
                        node_index = next;
                    }
                    Node::IfEnabled { object, yes, no } => {
                        node_index = if scene.resolve(object).is_some_and(enabled) {
                            yes
                        } else {
                            no
                        };
                    }
                    Node::Wait { ticks, next } => {
                        if let Some(when) = tick.checked_add(u64::from(ticks))
                            && self.timers.len() < MAX_ACTIVATIONS
                        {
                            self.timers.insert((when, trigger), next);
                        } else {
                            output.requests.truncate(request_start);
                            output.rejected.push(trigger);
                        }
                        break;
                    }
                    Node::End => break,
                }
            }
        }
        Ok(output)
    }
}
