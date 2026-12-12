//! The cells of one bead's row.
//!
//! Indentation, the box-drawing prefix, width, colour and where each cell
//! lands are the renderer's. This is what there is to say about one bead.

use std::collections::HashMap;
use std::fmt;

use serde::Deserialize;

use crate::collect::omo::Activity;
use crate::config::Colour;
use crate::model::badges::Badged;
use crate::model::join::AgentRef;
use crate::model::snapshot::{Counts, Node};
use crate::model::types::Status;
use crate::view::fitted;
use crate::view::phrase;

#[path = "appearance.rs"]
pub mod appearance;

/// A live agent. The mock's marker, kept in the role the mock gave it.
pub const AGENT: char = '◍';

/// Something the reader should look at.
pub const WARNING: char = '⚠';

/// Some agent besides the one on the claim is watching the bead.
pub const WATCHED: char = '◉';

/// How much of what a line stands for is done, closed beads over all of them.
///
/// Counted over the whole subtree with the line's own bead among them, which
/// is the count a root already carries for a tree: one rule at every depth.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Progress {
    pub finished: usize,
    pub total: usize,
}

/// Independent execution and presence wording for compact rows.
fn live_state(node: &Node) -> Option<String> {
    use crate::collect::omo::ExecutionState;
    use crate::model::{join::JoinSource, types::PaneStatus};
    let execution = node.execution_state();
    // A worker's own fresh observation takes priority over a coordinator pane's
    // activity. The coordinator remains independently linked in the details.
    if let Some(activity) = &node.activity {
        use crate::collect::omo::PresenceState;
        match activity.presence_state() {
            PresenceState::LiveIdle => {
                return Some(
                    if execution == ExecutionState::Unknown {
                        "idle · ?"
                    } else {
                        "idle"
                    }
                    .into(),
                )
            }
            PresenceState::LiveBusy => {
                return Some(
                    match execution {
                        ExecutionState::Active => "active",
                        ExecutionState::Inactive => "live",
                        ExecutionState::Unknown => "live · ?",
                    }
                    .into(),
                )
            }
            PresenceState::Unknown => {}
        }
        if node.agent.is_none() {
            if let Some(presence) = activity
                .coordinator_presence
                .filter(|p| *p != PresenceState::Unknown)
            {
                let role = if activity.worker_type.as_deref() == Some("direct") {
                    "owner"
                } else {
                    "coord"
                };
                let state = if presence == PresenceState::LiveIdle {
                    "idle"
                } else {
                    "live"
                };
                let unknown = if execution == ExecutionState::Unknown {
                    " · ?"
                } else {
                    ""
                };
                return Some(format!("{role} {state}{unknown}"));
            }
        }
    }
    let Some(agent) = &node.agent else {
        return (execution == ExecutionState::Active).then(|| "active".into());
    };
    let coord = agent.source == JoinSource::NativeCoordinator;
    let role = if coord {
        "coord "
    } else if matches!(
        agent.source,
        JoinSource::NativeOwner
            | JoinSource::AgentSession
            | JoinSource::AgentPane
            | JoinSource::DisplayAgent
    ) && execution != ExecutionState::Active
    {
        "owner "
    } else {
        ""
    };
    let state = match agent.pane_status {
        PaneStatus::Working if execution == ExecutionState::Active && !coord => "active".into(),
        PaneStatus::Working => "live".into(),
        _ => phrase::pane_state(&agent.pane_status),
    };
    let inference = if agent.source == JoinSource::DisplayAgent {
        " (inferred)"
    } else {
        ""
    };
    let extra = if execution == ExecutionState::Unknown {
        " · ?"
    } else if execution == ExecutionState::Active && coord {
        " · active"
    } else {
        ""
    };
    Some(format!("{role}{state}{inference}{extra}"))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub status: Status,
    /// A closed bead's guarded supersession disposition.
    pub superseded: bool,
    /// Passive execution record for details and activity-aware rendering.
    pub activity: Option<Activity>,
    pub activity_model: Option<String>,
    /// A live single worker's display label, for compact layouts only.
    pub(super) live_worker_nickname: Option<String>,
    /// Current terminal/worker state, separate from workflow status.
    pub live_agent_state: Option<String>,
    pub agent_identity: Option<String>,
    pub activity_state: Option<String>,
    pub activity_fresh: Option<bool>,
    pub activity_evidence: Vec<String>,
    /// What the reader sees for `status`.
    pub glyph: char,
    pub id: String,
    /// Parent-relative ID retained only for the explicit legacy layout.
    pub display_id: String,
    pub title: String,
    /// Each badge's text, and where it points where its config gave it
    /// somewhere. The text is drawn and fitted; the URL is neither.
    pub badges: Vec<Badged>,
    /// How far along what hangs off this bead is, where anything does. A leaf
    /// stands for itself alone, so a fraction over it would only repeat the
    /// glyph.
    pub progress: Option<Progress>,
    pub agent: Option<String>,
    /// The same agent named by its pane alone, for a row too narrow to say
    /// both this cell and the bead's own title. Present exactly when `agent`
    /// is: they are two forms of one cell rather than two cells.
    pub agent_briefly: Option<String>,
    /// Whether some agent besides the one on the claim watches the bead,
    /// which the agent cell marks.
    pub watched: bool,
    /// Every anomaly rule that fired, said one at a time, because the forest
    /// draws them in one cell and the bead window on a row each.
    pub anomalies: Vec<String>,
    /// The work this line is shut over, where it is shut over any: the beads
    /// its fold hides, counted once each.
    ///
    /// `progress` counts this line's own bead among its total; this does not,
    /// and the difference is not an inconsistency. A fraction is the only
    /// thing on the row saying how much work the line stands for, so it must
    /// take the bead in. The agent on this bead is already on the row by
    /// name, so a count taking it in would have a reader add the name to the
    /// number and come out one too many.
    pub shut_over: Option<Counts>,
    /// What is true of this bead beyond its own fields: a subtree the tracker
    /// stopped at, unfinished work the line is shut over, a status outside
    /// bd's own set.
    pub notes: Vec<String>,
    /// What a step the ready list draws above a row says of itself, on such
    /// a step alone.
    pub step: Option<Step>,
}

/// What a step above a ready list row says beside the bead's own cells.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Step {
    /// How many unfinished beads the step waits on beyond the steps beneath
    /// it: none where finishing those would unblock it.
    pub also_waits_on: usize,
    /// Whether what the bead unblocks is drawn under an earlier line for it
    /// rather than under this one.
    pub unblocks_as_above: bool,
}

/// One cell of a bead's row, named rather than drawn: a built-in, or one
/// badge by its key.
///
/// `Badges` stands for every badge the row's layout does not name on its
/// own, in config order, so naming one badge takes it out of `Badges` and
/// adding a badge to the config does not mean editing the row.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Cell {
    Glyph,
    Id,
    Title,
    Badges,
    Progress,
    Agent,
    Anomalies,
    Badge(String),
}

const BUILT_IN: [(&str, Cell); 7] = [
    ("glyph", Cell::Glyph),
    ("id", Cell::Id),
    ("title", Cell::Title),
    ("badges", Cell::Badges),
    ("progress", Cell::Progress),
    ("agent", Cell::Agent),
    ("anomalies", Cell::Anomalies),
];

const ONE_BADGE: &str = "badge.";

impl fmt::Display for Cell {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Cell::Badge(key) => write!(f, "{ONE_BADGE}{key}"),
            built_in => {
                let (name, _) = BUILT_IN
                    .iter()
                    .find(|(_, cell)| cell == built_in)
                    .expect("every built-in cell has a name a config writes");
                f.write_str(name)
            }
        }
    }
}

impl<'de> Deserialize<'de> for Cell {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let written = String::deserialize(deserializer)?;
        if let Some((_, cell)) = BUILT_IN.iter().find(|(name, _)| *name == written) {
            return Ok(cell.clone());
        }
        match written
            .strip_prefix(ONE_BADGE)
            .filter(|key| !key.is_empty())
        {
            Some(key) => Ok(Cell::Badge(key.to_string())),
            None => Err(serde::de::Error::custom(format!(
                "{written:?} is no cell of a row; bdi draws {}, or one badge as {ONE_BADGE}<key>",
                BUILT_IN
                    .iter()
                    .map(|(name, _)| *name)
                    .collect::<Vec<_>>()
                    .join(", ")
            ))),
        }
    }
}

/// Which cells a bead's row draws in each of its three blocks, in what
/// order, and what an open bead's id is drawn in.
///
/// Notes and the fold's counts are not cells: they are the row's reports
/// about itself and trail the state whatever the layout says. The
/// box-drawing prefix is a fixed head in front of the identity, not a cell.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(default, deny_unknown_fields)]
pub struct Layout {
    /// Remove the project-to-bead indentation in compact trees.
    #[serde(rename = "hide_root_indent", alias = "root_indent")]
    pub root_indent: RootIndent,
    /// Jump to matches by default; optionally filter the visible tree.
    pub search_mode: SearchMode,
    /// Sticky overflow project headings.
    pub sticky_headers: StickyHeaders,
    /// Minimum preview content rows, clamped to leave tree space.
    pub preview_min_height: u16,
    /// Colour square brackets with the status; false inherits the normal row colour.
    #[serde(default = "default_true")]
    pub colour_brackets: bool,
    /// Start in the dependency graph rather than the ownership tree.
    #[serde(default)]
    pub dependencies: bool,
    pub identity: Vec<Cell>,
    pub title: Vec<Cell>,
    pub state: Vec<Cell>,
    /// What an open bead's id is drawn in. `bd` sends no colour for open, so
    /// the default leaves the id in the row's tone like the rest of the row.
    pub open_id: Colour,
    /// Connector width (minimum one; nominal compact default two). Compact
    /// descendants add one alignment cell so trunks meet the marker's centre.
    #[serde(default = "default_indent")]
    pub indent: u8,
    /// Use ASCII connector characters where the terminal cannot draw box lines.
    #[serde(default)]
    pub ascii: bool,
    /// Show bead IDs in tree rows. Details and row identity always retain them.
    #[serde(default)]
    pub show_ids: bool,
    /// Use compact bracket markers and ID-free rows.
    #[serde(default = "default_true")]
    pub compact: bool,
}

/// Project indentation policy; nested bead spacing is independent.
#[derive(Debug, Clone, Copy, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum RootIndent {
    #[default]
    Never,
    SingleTree,
    Always,
}
/// What editing the search prompt does to the visible forest.
#[derive(Debug, Clone, Copy, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum SearchMode {
    #[default]
    Jump,
    Filter,
}
/// Whether overflow pins the active project or all hidden project headings.
#[derive(Debug, Clone, Copy, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum StickyHeaders {
    Off,
    #[default]
    Active,
    All,
}

const fn default_indent() -> u8 {
    2
}
const fn default_true() -> bool {
    true
}

impl Default for Layout {
    /// A compact tree row with the status marker and no repeated bead ID.
    fn default() -> Self {
        Self {
            root_indent: RootIndent::Never,
            search_mode: SearchMode::Jump,
            sticky_headers: StickyHeaders::Active,
            preview_min_height: 6,
            colour_brackets: true,
            dependencies: false,
            identity: vec![Cell::Glyph],
            title: vec![Cell::Title, Cell::Badges],
            state: vec![Cell::Progress, Cell::Agent, Cell::Anomalies],
            open_id: Colour::Status,
            indent: default_indent(),
            ascii: false,
            show_ids: false,
            compact: default_true(),
        }
    }
}

impl Layout {
    /// The prior glyph-and-abbreviated-ID row, for consumers that explicitly
    /// need the established presentation.
    #[cfg(test)]
    pub fn legacy() -> Self {
        Self {
            dependencies: true,
            identity: vec![Cell::Glyph, Cell::Id],
            indent: 4,
            show_ids: true,
            compact: false,
            ..Self::default()
        }
    }
}

/// How many columns each cell of the identity is drawn through: the widest
/// that cell draws on any line of the forest, so a column of them lines up
/// under one another and the titles start together.
///
/// A cell no line draws has no entry, and reads as nought.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Widths(HashMap<Cell, usize>);

impl Widths {
    pub fn of(&self, cell: &Cell) -> usize {
        self.0.get(cell).copied().unwrap_or(0)
    }

    /// Take the wider of this table's entry and `width`.
    pub fn widen(&mut self, cell: &Cell, width: usize) {
        let entry = self.0.entry(cell.clone()).or_default();
        *entry = (*entry).max(width);
    }

    /// Take the wider of the two tables' entries, cell by cell.
    pub fn merge(&mut self, other: &Widths) {
        for (cell, width) in &other.0 {
            self.widen(cell, *width);
        }
    }
}

impl FromIterator<(Cell, usize)> for Widths {
    fn from_iter<I: IntoIterator<Item = (Cell, usize)>>(cells: I) -> Self {
        let mut widths = Widths::default();
        for (cell, width) in cells {
            widths.widen(&cell, width);
        }
        widths
    }
}

impl<const N: usize> From<[(Cell, usize); N]> for Widths {
    fn from(cells: [(Cell, usize); N]) -> Self {
        cells.into_iter().collect()
    }
}

impl Layout {
    pub(crate) fn block(&self, block: fitted::Block) -> &[Cell] {
        match block {
            fitted::Block::Identity => &self.identity,
            fitted::Block::Title => &self.title,
            fitted::Block::State => &self.state,
        }
    }

    /// Whether some block names the badge on `key` as a cell of its own.
    pub fn names(&self, key: &str) -> bool {
        self.cells()
            .any(|cell| matches!(cell, Cell::Badge(named) if named == key))
    }

    /// Every cell of every block, in the order the row draws them.
    pub fn cells(&self) -> impl Iterator<Item = &Cell> {
        [&self.identity, &self.title, &self.state]
            .into_iter()
            .flatten()
    }
}

/// What a line's fold hides, where it rests shut.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shut {
    /// The beads beneath it, counted once each.
    pub over: Counts,
    /// The badges of the open beads that block it, whose own lines the fold
    /// keeps off the screen, where their entries draw them on this row.
    pub blockers: Vec<Badged>,
}

/// Whether `said` leaves this badge the link its `text` is drawn as.
///
/// A row picks a badge's form by its width but picks its style once for both,
/// from the long form, before anything has been fitted. So a short form the
/// emitter answers differently about would make the row's answer depend on how
/// wide it is: underlined and dead at one width, or openable and unmarked at
/// another. A badge is a link or it is not, so the row keeps whichever length
/// it can say that about and reports the form it dropped.
///
/// A badge whose config named no link has nothing to disagree about.
pub fn says_the_same_about_its_link(badge: &Badged, said: &str) -> bool {
    badge
        .link
        .as_deref()
        .is_none_or(|to| fitted::openable(said, to) == fitted::openable(&badge.text, to))
}

/// `shut` is what this line's fold hides, where it hides anything. The
/// caller knows the branch and the fold; the bead's own fields say nothing
/// about either.
///
/// A closed line's glyph says done, and the unfinished beads it rests over are
/// nowhere else on the screen to say otherwise — so it says how many, in
/// words, beside the fraction saying it in arithmetic. And a blocker's badges
/// are drawn after the bead's own, because the blocker's line is folded away
/// and what it carries, such as a pull request's link, is why the bead waits.
pub fn cells(
    node: &Node,
    _parent: Option<&str>,
    progress: Option<Progress>,
    shut: Option<Shut>,
) -> Row {
    let (shut_over, blockers) =
        shut.map_or((None, Vec::new()), |shut| (Some(shut.over), shut.blockers));
    let mut notes = Vec::new();
    notes.extend(
        shut_over
            .as_ref()
            .filter(|_| node.status.is_closed())
            .map(Counts::unfinished)
            .filter(|unfinished| *unfinished > 0)
            .map(phrase::unfinished_beneath),
    );
    notes.extend(phrase::unrecognised_status(&node.status));
    notes.extend(node.undrawn.iter().map(phrase::undrawn));
    let badges: Vec<Badged> = node.badges.iter().cloned().chain(blockers).collect();
    // The model reports a link its config could not build; this reports one
    // built and then refused, which only the thing that writes the sequence
    // is in a position to know.
    notes.extend(
        badges
            .iter()
            .filter(|badge| {
                badge
                    .link
                    .as_deref()
                    .is_some_and(|to| !fitted::openable(&badge.text, to))
            })
            .map(|badge| phrase::unopenable_link(&badge.key)),
    );
    // And a short form the row will not use for the same reason. Said here
    // rather than left out, because a form that was never said is nowhere on
    // the drawn row for a reader to miss.
    notes.extend(
        badges
            .iter()
            .filter(|badge| {
                badge
                    .short
                    .as_deref()
                    .is_some_and(|said| !says_the_same_about_its_link(badge, said))
            })
            .map(|badge| phrase::unopenable_short(&badge.key)),
    );

    let mut anomalies: Vec<String> = node.anomalies.iter().map(phrase::anomaly).collect();
    if node
        .activity
        .as_ref()
        .is_some_and(|activity| activity.outdated)
    {
        anomalies.insert(
            0,
            phrase::brief_notice(&crate::view::Notice::OutdatedAttribution),
        );
    }
    if node
        .activity
        .as_ref()
        .is_some_and(|activity| activity.state == crate::collect::omo::ActivityState::Conflict)
        && !matches!(node.status, Status::InProgress)
    {
        anomalies.push("activity conflict".into());
    }

    let superseded = node.superseded();
    Row {
        status: node.status.clone(),
        superseded,
        activity: node.activity.clone(),
        activity_model: node.activity.as_ref().and_then(|a| {
            if a.presence_state() != crate::collect::omo::PresenceState::Unknown {
                return a
                    .model_label()
                    .map(str::to_owned)
                    .or_else(|| {
                        a.child_session
                            .as_ref()
                            .map(|id| format!("worker {}", id.chars().take(8).collect::<String>()))
                    })
                    .or_else(|| {
                        (!a.workers.is_empty()).then(|| format!("{} workers", a.workers.len()))
                    });
            }
            let worker_identity = || {
                a.worker_name
                    .as_deref()
                    .filter(|name| !name.is_empty())
                    .map(|name| format!("worker {name}"))
                    .or_else(|| {
                        a.child_session
                            .as_deref()
                            .map(|id| format!("worker {}", id.chars().take(8).collect::<String>()))
                    })
            };
            if a.coordinator_presence
                .is_some_and(|p| p != crate::collect::omo::PresenceState::Unknown)
                && node.agent.is_none()
            {
                return worker_identity().or_else(|| {
                    a.coordinator_model_label().map(str::to_owned).or_else(|| {
                        a.coordinator
                            .as_ref()
                            .map(|id| format!("agent {}", id.chars().take(8).collect::<String>()))
                    })
                });
            }
            if node.agent.as_ref().is_some_and(|agent| {
                agent.source == crate::model::join::JoinSource::NativeCoordinator
            }) {
                let coordinator = a.coordinator_model_label().map(str::to_owned).or_else(|| {
                    a.coordinator
                        .as_ref()
                        .map(|id| format!("coord {}", id.chars().take(8).collect::<String>()))
                });
                if !a.workers.is_empty() {
                    if let Some(worker) = worker_identity() {
                        return Some(worker);
                    }
                    match (a.model_label(), coordinator) {
                        (Some(worker), Some(coord)) => Some(format!("worker {worker} / {coord}")),
                        (Some(worker), None) => Some(format!("worker {worker}")),
                        (None, coord) => coord,
                    }
                } else {
                    coordinator
                }
            } else if node.agent.is_none()
                && a.worker_type.as_deref() == Some("direct")
                && a.state == crate::collect::omo::ActivityState::Unknown
                && a.coordinator_model.is_none()
                && !a.outdated
            {
                a.coordinator
                    .as_ref()
                    .map(|id| format!("owner {}", id.chars().take(8).collect::<String>()))
                    .or_else(|| a.owner_label())
            } else {
                a.owner_label()
            }
        }),
        live_worker_nickname: node.activity.as_ref().and_then(|activity| {
            use crate::collect::omo::{ExecutionState, PresenceState};
            use crate::model::join::JoinSource;

            let nickname = activity.worker_nickname.as_ref()?;
            if activity.workers.len() > 1 {
                return None;
            }
            let worker_is_live = activity.presence_state() != PresenceState::Unknown
                || node.execution_state() == ExecutionState::Active
                || node
                    .agent
                    .as_ref()
                    .is_some_and(|agent| agent.source == JoinSource::NativeWorker);
            worker_is_live.then(|| nickname.clone())
        }),
        live_agent_state: live_state(node),
        agent_identity: node
            .agent
            .as_ref()
            .map(|a| a.title.clone().unwrap_or_else(|| a.pane.id.clone())),
        activity_state: node
            .activity
            .as_ref()
            .filter(|activity| {
                activity.fresh != Some(false) || !matches!(node.status, Status::InProgress)
            })
            .map(|a| a.state_label().to_owned())
            .or_else(|| {
                matches!(node.status, Status::InProgress).then(|| "Activity unknown".into())
            }),
        activity_fresh: node.activity.as_ref().and_then(|a| a.fresh),
        activity_evidence: node
            .activity
            .as_ref()
            .map_or_else(Vec::new, |a| a.evidence.clone()),
        glyph: if superseded {
            'U'
        } else {
            status_glyph(&node.status)
        },
        // Keep the canonical key on the row for search, details and copy.
        // Tree drawing deliberately does not expose it.
        id: node.id.clone(),
        display_id: abbreviate(&node.id, _parent).to_string(),
        title: node.title.clone(),
        badges,
        progress,
        agent: node.agent.as_ref().map(agent_marker),
        agent_briefly: node.agent.as_ref().map(agent_briefly),
        watched: node.watching.is_watched(),
        anomalies,
        shut_over,
        notes,
        step: None,
    }
}

/// The glyph is the bead's own status and nothing else. Liveness has its own
/// cell, and one glyph meaning both would make neither readable.
///
/// Every one of these is the glyph `bd list` prints beside that word in the
/// legend at the foot of its own output. Terminology comes from beads and a
/// glyph is terminology, so there is nothing here to improve on — only a
/// reader's existing habit to keep or to break.
///
/// | status | glyph |
/// |---|---|
/// | `open` | `○` |
/// | `in_progress` | `◐` |
/// | `blocked` | `●` |
/// | `closed` | `✓` |
/// | `deferred` | `❄` |
/// | `hooked` | `◇` — what `bd` draws on a hooked row, though its legend leaves it out |
/// | `pinned` | `⊙` — `bdi`'s, because `bd`'s 📌 is two cells wide |
/// | anything else | `?` — a status `bd` has no legend for |
pub fn status_glyph(status: &Status) -> char {
    match status {
        Status::Open => '○',
        Status::InProgress => '◐',
        Status::Blocked => '●',
        Status::Closed => '✓',
        Status::Deferred => '❄',
        Status::Hooked => '◇',
        Status::Pinned => '⊙',
        Status::Other(_) => '?',
    }
}

/// A node's id with the part its parent's id already spells dropped, the
/// parent being the bead it is drawn under. That is what makes a column of ids
/// readable: reading down from a tree's root to a node and joining what each
/// bead on the way says gives the whole id back. A node whose parent's id is
/// not the front of its own keeps its whole id, because a bare suffix would
/// place it under a parent it does not belong to, and the orphaned-dependency and
/// re-parented nodes are exactly the ones that would lie. A node with no
/// parent — a tree's root, or the bead a rooted forest starts at — has
/// nothing to measure against and is drawn whole.
pub fn abbreviate<'a>(id: &'a str, parent: Option<&str>) -> &'a str {
    parent
        .and_then(|parent| id.strip_prefix(parent))
        .filter(|rest| rest.starts_with('.'))
        .unwrap_or(id)
}

/// A live agent, said as what it is doing rather than as which pane it sits
/// in. herdr shows a pane id nowhere a reader can look one up, so an id here
/// spends the row's widest cell on a handle nobody can follow.
///
/// A pane that has said nothing keeps its id, which is then the only thing
/// left that tells one live agent from another.
///
/// The caption is free text and a state can be several words, so the row's own
/// `·` goes between them; run together they read as one sentence. The state
/// stays between the caption and the join caveat, which is about which pane
/// this is and not about the work, and beside the caption would read as doubt
/// about what the agent is doing.
pub fn agent_marker(agent: &AgentRef) -> String {
    named(agent, agent.title.as_deref().unwrap_or(&agent.pane.id))
}

/// The same cell with the agent named by its pane rather than by its caption.
///
/// A caption is the pane's own words and can be any length; a pane id is
/// `bdi`'s and is short. A row that cannot hold both this cell and the bead's
/// own title says the shorter of the two forms, so the caption is what a
/// narrow row spends rather than the title of the bead it is a row for.
pub fn agent_briefly(agent: &AgentRef) -> String {
    named(agent, &agent.pane.id)
}

fn named(agent: &AgentRef, doing: &str) -> String {
    let mut said = vec![
        format!("{AGENT} {doing}"),
        phrase::pane_state(&agent.pane_status),
    ];
    said.extend(phrase::join_caveat(agent.source).map(str::to_string));
    said.join(" · ")
}

/// Every rule that fired on one cell, not the first: an old claim whose agent
/// has died is both, and the age is the part that says whether to care.
pub fn anomaly_marker(said: &[String]) -> Option<String> {
    (!said.is_empty()).then(|| format!("{WARNING} {}", said.join(" · ")))
}

/// One anomaly where there is a row to give it rather than a cell to share.
pub fn anomaly_alone(said: &str) -> String {
    format!("{WARNING} {said}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::DrawnOn;
    use crate::model::anomaly::Anomaly;
    use crate::model::badges::{Badged, Undrawn};
    use crate::model::join::JoinSource;
    use crate::model::types::testing::key;
    use crate::model::types::PaneStatus;
    use crate::model::types::Printed;
    use pretty_assertions::assert_eq;

    const ROOT: &str = "smt-4kd3p";

    fn node(id: &str, status: Status) -> Node {
        Node {
            activity: None,
            disposable_fixture: false,
            project: "summit-works".to_string(),
            id: id.into(),
            title: "wallpaper timer calls dms".into(),
            status,
            issue_type: "task".into(),
            priority: 2,
            ready: false,
            blocked_by: Vec::new(),
            started_at: None,
            closed_at: None,
            badges: Vec::new(),
            undrawn: Vec::new(),
            agent: None,
            watching: crate::model::watching::Watching::nobody(),
            anomalies: Vec::new(),
            orphaned_dependencies: Vec::new(),
            row: Printed::saying("", ""),
            created_by: None,
            assignee: None,
            labels: Vec::new(),
            views: Vec::new(),
            created_at: None,
            updated_at: None,
            defer_until: None,
            due_at: None,
            lease_expires_at: None,
            metadata: Default::default(),
            parent: None,
            depends_on: Vec::new(),
            blocks: Vec::new(),
        }
    }

    #[test]
    fn headless_idle_presence_survives_inactive_execution_and_deduplicates_shared_workers() {
        use crate::collect::omo::{Activity, ExecutionState, PresenceState};
        let mut n = node("fruit-1", Status::InProgress);
        let a: Activity=serde_json::from_value(serde_json::json!({"state":"Unknown","project":"summit-works","bead_id":"fruit-1","attempt_id":"attempt-a","child_session":"child-a","effective_model":"invented/gpt-6-luna","fresh":true,"acceptance_ready":false,"evidence":[],"worker_presence":"live_idle","worker_execution":"inactive","worker_identity":"process:instance-a"})).unwrap();
        n.activity = Some(a);
        assert!(n.assigned());
        assert!(n.agent_live());
        assert_eq!(n.execution_state(), ExecutionState::Inactive);
        assert_eq!(live_state(&n).as_deref(), Some("idle"));
        n.activity.as_mut().unwrap().effective_model = None;
        n.activity.as_mut().unwrap().coordinator_model = Some("invented/gpt-6.1-sol".into());
        let label = cells(&n, None, None, None).activity_model.unwrap();
        assert!(
            label.contains("child-a") && !label.contains("Sol"),
            "a known worker with unknown model must not borrow the coordinator's model: {label}"
        );
        let mut second = n.clone();
        second.id = "fruit-2".into();
        assert_eq!(Counts::over([&n, &second]).live_agents, 1);
        n.activity.as_mut().unwrap().worker_execution = Some(ExecutionState::Unknown);
        assert_eq!(live_state(&n).as_deref(), Some("idle · ?"));
        n.activity.as_mut().unwrap().worker_presence = Some(PresenceState::Unknown);
        assert!(!n.agent_live());
        assert!(n.assigned());
        assert_eq!(live_state(&n), None);
    }

    #[test]
    fn headless_owner_presence_never_becomes_per_bead_execution() {
        use crate::collect::omo::Activity;
        let mut n = node("fruit-1", Status::InProgress);
        n.activity=Some(serde_json::from_value::<Activity>(serde_json::json!({"state":"Unknown","project":"summit-works","bead_id":"fruit-1","attempt_id":"attempt-a","coordinator":"owner-a","coordinator_model":"invented/gpt-6.1-sol","coordinator_presence":"live_idle","worker_type":"direct","acceptance_ready":false,"evidence":[]})).unwrap());
        assert!(n.assigned());
        assert!(n.agent_live());
        assert_eq!(live_state(&n).as_deref(), Some("owner idle · ?"));
        n.activity.as_mut().unwrap().coordinator_presence =
            Some(crate::collect::omo::PresenceState::LiveBusy);
        assert_eq!(live_state(&n).as_deref(), Some("owner live · ?"));
        n.activity.as_mut().unwrap().coordinator_model = None;
        n.activity.as_mut().unwrap().effective_model = Some("invented/gpt-6-luna".into());
        let label = cells(&n, None, None, None).activity_model.unwrap();
        assert!(
            label.contains("owner-a") && !label.contains("Luna"),
            "a live coordinator with unknown model must not borrow the worker's model: {label}"
        );
        n.activity.as_mut().unwrap().worker_type = Some("delegate".into());
        assert_eq!(live_state(&n).as_deref(), Some("coord live · ?"));
    }

    fn agent(source: JoinSource) -> AgentRef {
        AgentRef {
            pane: key("wCM:p9"),
            pane_status: PaneStatus::Working,
            title: Some("shell selector".into()),
            source,
            agent_session: None,
        }
    }

    fn unlabelled(source: JoinSource) -> AgentRef {
        AgentRef {
            title: None,
            ..agent(source)
        }
    }

    /// `bd list` prints this legend at the foot of every listing, so a reader
    /// arriving from `bd` has already learned which glyph means what. A glyph
    /// given to a different status here would be read backwards, and no
    /// amount of doing better elsewhere would undo that.
    #[test]
    fn every_glyph_is_the_one_bd_lists_beside_that_status_in_its_own_legend() {
        assert_eq!(status_glyph(&Status::Open), '○');
        assert_eq!(status_glyph(&Status::InProgress), '◐');
        assert_eq!(status_glyph(&Status::Blocked), '●');
        assert_eq!(status_glyph(&Status::Closed), '✓');
        assert_eq!(status_glyph(&Status::Deferred), '❄');
        assert_eq!(status_glyph(&Status::Hooked), '◇');
    }

    /// bd's own mark for a pinned bead is 📌, which is two cells wide where
    /// every other glyph is one, and would push the id out on its row alone.
    #[test]
    fn a_pinned_bead_draws_a_one_cell_glyph_in_place_of_bds_emoji() {
        assert_eq!(status_glyph(&Status::Pinned), '⊙');
    }

    #[test]
    fn the_glyph_is_the_beads_own_status_and_no_two_statuses_share_one() {
        let statuses = [
            Status::InProgress,
            Status::Blocked,
            Status::Open,
            Status::Deferred,
            Status::Pinned,
            Status::Hooked,
            Status::Closed,
            Status::Other("triage".into()),
        ];
        let mut glyphs: Vec<char> = statuses.iter().map(status_glyph).collect();
        let drawn = glyphs.len();
        glyphs.sort_unstable();
        glyphs.dedup();

        assert_eq!(glyphs.len(), drawn);
    }

    /// The glyph says what the bead's status is, never whether an agent is on
    /// it: liveness has its own cell, and the mock's `◐` row is `in_progress`
    /// without a pane, which under the other reading would have no glyph left.
    #[test]
    fn the_glyph_does_not_move_when_an_agent_arrives() {
        let mut staffed = node("smt-4kd3p.20", Status::InProgress);
        staffed.agent = Some(agent(JoinSource::AgentPane));

        assert_eq!(
            cells(&staffed, Some(ROOT), None, None).glyph,
            cells(
                &node("smt-4kd3p.20", Status::InProgress),
                Some(ROOT),
                None,
                None
            )
            .glyph
        );
    }

    #[test]
    fn a_node_shows_only_what_it_adds_to_its_parents_id() {
        assert_eq!(abbreviate("smt-4kd3p.20", Some(ROOT)), ".20");
        assert_eq!(abbreviate("smt-4kd3p.1.4", Some("smt-4kd3p.1")), ".4");
    }

    /// An orphaned-dependency or re-parented node is drawn under a bead it does not descend
    /// from, and a bare suffix there would say it does.
    #[test]
    fn a_node_that_does_not_descend_from_its_parent_keeps_its_whole_id() {
        assert_eq!(abbreviate("mdw-6qzt4.3", Some(ROOT)), "mdw-6qzt4.3");
        assert_eq!(abbreviate("smt-4kd3pX.3", Some(ROOT)), "smt-4kd3pX.3");
    }

    #[test]
    fn a_node_with_no_parent_keeps_its_whole_id() {
        assert_eq!(abbreviate(ROOT, None), ROOT);
    }

    #[test]
    fn a_live_agent_is_marked_with_what_it_is_doing_and_not_with_its_pane() {
        let said = agent_marker(&agent(JoinSource::AgentPane));

        assert_eq!(said, "◍ shell selector · working");
    }

    /// The last thing left that identifies the pane. A cell saying only that
    /// something is working would drop the agent the row exists to show.
    #[test]
    fn a_pane_that_has_said_nothing_falls_back_to_the_id_it_cannot_lose() {
        let said = agent_marker(&unlabelled(JoinSource::AgentPane));

        assert_eq!(said, "◍ wCM:p9 · working");
    }

    /// The caveat is about the join, not about the work: it says the pane was
    /// matched to this bead by inference. Left against the caption it would
    /// read as doubt about what the agent is doing, so the state stays between
    /// them and the caveat keeps the place it has always had.
    #[test]
    fn the_join_caveat_follows_the_state_rather_than_the_caption() {
        let said = agent_marker(&agent(JoinSource::DisplayAgent));

        assert_eq!(said, "◍ shell selector · working · inferred, not confirmed");
    }

    /// A caption is free text and a state can be several words, so run
    /// together they read as one sentence and neither can be picked out.
    #[test]
    fn a_caption_is_kept_apart_from_the_state_that_follows_it() {
        let waiting = AgentRef {
            pane_status: PaneStatus::Blocked,
            ..agent(JoinSource::AgentPane)
        };

        assert_eq!(
            agent_marker(&waiting),
            "◍ shell selector · waiting at a prompt"
        );
    }

    #[test]
    fn a_row_carries_every_anomaly_that_fired_rather_than_the_first() {
        let mut odd = node("smt-4kd3p.20", Status::InProgress);
        odd.anomalies = vec![
            Anomaly::OrphanClaim { refused: None },
            Anomaly::StaleClaim { days: 58 },
        ];

        let row = cells(&odd, Some(ROOT), None, None);
        let said = anomaly_marker(&row.anomalies).expect("two rules fired");

        assert_eq!(row.anomalies.len(), 2, "{:?}", row.anomalies);
        assert!(said.contains("no live pane"), "{said}");
        assert!(said.contains("58"), "{said}");
    }

    #[test]
    fn a_bead_with_nothing_wrong_carries_no_marker_at_all() {
        let row = cells(&node("smt-4kd3p.20", Status::Open), Some(ROOT), None, None);

        assert_eq!(row.anomalies, Vec::<String>::new());
        assert_eq!(row.agent, None);
        assert_eq!(row.notes, Vec::<String>::new());
    }

    // ---- badges that fell short of their config -------------------------

    /// An escape sequence a value would carry to the terminal if the row let
    /// it: it ends the hyperlink early and retitles the reader's window.
    const HOSTILE: &str = "\u{1b}]0;owned\u{7}";

    const SOMEWHERE: &str = "https://forge.invalid/dunwich/arkham/pull/12";

    fn badged(text: &str, link: Option<&str>) -> Node {
        let mut node = node("smt-4kd3p.20", Status::Open);
        node.badges = vec![Badged {
            key: "delivery_pr".into(),
            text: text.into(),
            link: link.map(str::to_string),
            short: None,
            colour: None,
            drawn_on: DrawnOn::Own,
        }];
        node
    }

    /// The model's half: a badge that drew, losing only the destination its
    /// config named.
    #[test]
    fn a_link_the_value_could_not_fill_leaves_its_key_on_the_row() {
        let mut unfilled = node("smt-4kd3p.20", Status::Open);
        unfilled.undrawn = vec![Undrawn::Link {
            key: "delivery_pr".into(),
        }];

        let row = cells(&unfilled, Some(ROOT), None, None);

        assert!(
            row.notes.iter().any(|note| note.contains("delivery_pr")),
            "{row:?}"
        );
    }

    /// The view's half, which the model cannot see: the link was built, and
    /// the sequence that would carry it cannot be written.
    #[test]
    fn a_link_holding_a_control_character_leaves_its_key_on_the_row() {
        let hostile = badged(
            "⇢ #12",
            Some(&format!("https://forge.invalid/dunwich{HOSTILE}/pull/12")),
        );

        let row = cells(&hostile, Some(ROOT), None, None);

        assert!(
            row.notes.iter().any(|note| note.contains("delivery_pr")),
            "{row:?}"
        );
    }

    /// The words a badge says reach the terminal on the same sequence as the
    /// destination, so they are held to the same rule.
    #[test]
    fn a_badges_own_words_holding_a_control_character_lose_the_link_too() {
        let hostile = badged(
            &format!("⇢ #12{HOSTILE}"),
            Some("https://forge.invalid/dunwich/arkham/pull/12"),
        );

        let row = cells(&hostile, Some(ROOT), None, None);

        assert!(
            row.notes.iter().any(|note| note.contains("delivery_pr")),
            "{row:?}"
        );
    }

    /// The other half of the same rule, on the other form. A short form the
    /// sequence cannot carry is a short form the row will not use, and a
    /// reader who wrote one and does not get it is owed the reason: nothing
    /// about the drawn row shows a form that was never said.
    #[test]
    fn a_short_form_holding_a_control_character_leaves_its_key_on_the_row() {
        let mut hostile = badged("⇢ arkham #12", Some(SOMEWHERE));
        hostile.badges[0].short = Some(format!("⇢ #12{HOSTILE}"));

        let row = cells(&hostile, Some(ROOT), None, None);

        assert!(
            row.notes
                .iter()
                .any(|note| note.contains("short form") && note.contains("delivery_pr")),
            "{row:?}"
        );
    }

    /// A badge with no link has nothing for a form to disagree about, so a
    /// control character in its short form costs it nothing.
    #[test]
    fn a_short_form_on_a_badge_with_no_link_is_held_to_no_such_rule() {
        let mut unlinked = badged("⏸ waiting", None);
        unlinked.badges[0].short = Some(format!("⏸{HOSTILE}"));

        let row = cells(&unlinked, Some(ROOT), None, None);

        assert_eq!(row.notes, Vec::<String>::new());
    }

    #[test]
    fn a_badge_that_draws_its_link_leaves_nothing_on_the_row() {
        let linked = badged("⇢ #12", Some(SOMEWHERE));

        let row = cells(&linked, Some(ROOT), None, None);

        assert_eq!(row.notes, Vec::<String>::new());
    }

    /// And one that draws both its forms, which is the reading that says the
    /// rule above fires on the control character rather than on there being a
    /// short form at all.
    #[test]
    fn a_badge_that_draws_both_its_forms_leaves_nothing_on_the_row() {
        let mut both = badged("⇢ arkham #12", Some(SOMEWHERE));
        both.badges[0].short = Some("⇢ #12".into());

        let row = cells(&both, Some(ROOT), None, None);

        assert_eq!(row.notes, Vec::<String>::new());
    }

    /// A badge whose config named no link is a filter and has nothing to
    /// lose, so it leaves no note however it renders.
    #[test]
    fn a_badge_with_no_link_leaves_nothing_on_the_row() {
        let row = cells(&badged("⏸ waiting", None), Some(ROOT), None, None);

        assert_eq!(row.notes, Vec::<String>::new());
    }

    /// Pinned is bd's own status, so nothing on its row calls it strange. And
    /// the note about work left beneath is said of a bead somebody closed: a
    /// pinned bead holding open work is ordinary.
    #[test]
    fn a_pinned_bead_over_open_work_carries_no_note() {
        let pinned = node("smt-4kd3p.20", Status::Pinned);
        let shut = Shut {
            over: Counts {
                total: 3,
                finished: 1,
                live_agents: 0,
                anomalies: 0,
            },
            blockers: Vec::new(),
        };
        let row = cells(&pinned, Some(ROOT), None, Some(shut));

        assert_eq!(row.notes, Vec::<String>::new());
    }

    #[test]
    fn a_status_outside_bds_own_set_leaves_the_word_bd_used_on_the_row() {
        let odd = node("smt-4kd3p.20", Status::Other("triage".into()));
        let row = cells(&odd, Some(ROOT), None, None);

        assert_eq!(row.glyph, '?');
        assert!(
            row.notes.iter().any(|note| note.contains("triage")),
            "{row:?}"
        );
    }
}
