//! Explicit version-one wire conversion for persisted flexible layouts.

use std::collections::HashMap;
use std::collections::HashSet;

use ratcore::docking::PanelId;
use ratcore::docking::SplitRatio;
use serde::Deserialize;
use serde::Serialize;

use super::constraints::SizeConstraints;
use super::node::ContainerLayout;
use super::node::LayoutNode;
use super::node::NodeId;
use super::node::SplitDirection;
use super::node::ZoneContent;
use super::tree::LayoutTree;

#[derive(Serialize, Deserialize)]
pub(crate) struct LayoutTreeV1Dto {
    root: LayoutNodeV1Dto,
}

#[derive(Serialize, Deserialize)]
enum LayoutNodeV1Dto {
    Split {
        id: String,
        direction: SplitDirection,
        ratio: f32,
        first: Box<Self>,
        second: Box<Self>,
    },
    Zone {
        id: String,
        content: ZoneContentV1Dto,
        constraints: Option<SizeConstraints>,
    },
    Container {
        id: String,
        layout: ContainerLayout,
        children: Vec<Self>,
        active_child: Option<usize>,
    },
}

#[derive(Serialize, Deserialize)]
struct ZoneContentV1Dto {
    panels: Vec<String>,
    active_panel: Option<String>,
    metadata: HashMap<String, String>,
}

impl LayoutTreeV1Dto {
    pub(crate) fn from_tree(tree: &LayoutTree) -> Self {
        Self {
            root: LayoutNodeV1Dto::from_domain(tree.root()),
        }
    }

    pub(crate) fn into_tree(self) -> Result<LayoutTree, String> {
        let mut node_ids = HashSet::new();
        let mut panel_ids = HashSet::new();
        let root = self.root.into_domain(0, &mut node_ids, &mut panel_ids)?;
        Ok(LayoutTree::from_root(root))
    }
}

impl LayoutNodeV1Dto {
    fn from_domain(node: &LayoutNode) -> Self {
        match node {
            LayoutNode::Split {
                id,
                direction,
                ratio,
                first,
                second,
            } => Self::Split {
                id: id.to_string(),
                direction: *direction,
                ratio: ratio.as_legacy_f32(),
                first: Box::new(Self::from_domain(first)),
                second: Box::new(Self::from_domain(second)),
            },
            LayoutNode::Zone {
                id,
                content,
                constraints,
            } => Self::Zone {
                id: id.to_string(),
                content: ZoneContentV1Dto {
                    panels: content.panels.iter().map(ToString::to_string).collect(),
                    active_panel: content.active_panel.as_ref().map(ToString::to_string),
                    metadata: content.metadata.clone(),
                },
                constraints: constraints.clone(),
            },
            LayoutNode::Container {
                id,
                layout,
                children,
                active_child,
            } => Self::Container {
                id: id.to_string(),
                layout: *layout,
                children: children.iter().map(Self::from_domain).collect(),
                active_child: *active_child,
            },
        }
    }

    fn into_domain(
        self,
        depth: u32,
        node_ids: &mut HashSet<NodeId>,
        panel_ids: &mut HashSet<PanelId>,
    ) -> Result<LayoutNode, String> {
        if depth >= 100 {
            return Err("flexible docking v1 tree exceeds maximum depth".to_string());
        }
        let next_depth = depth.saturating_add(1);
        match self {
            Self::Split {
                id,
                direction,
                ratio,
                first,
                second,
            } => {
                let id = checked_unique_node_id(id, node_ids)?;
                Ok(LayoutNode::Split {
                    id,
                    direction,
                    ratio: SplitRatio::try_from_legacy_f32(ratio)
                        .map_err(|_| "invalid non-collapsing split ratio".to_string())?,
                    first: Box::new(first.into_domain(next_depth, node_ids, panel_ids)?),
                    second: Box::new(second.into_domain(next_depth, node_ids, panel_ids)?),
                })
            }
            Self::Zone {
                id,
                content,
                constraints,
            } => {
                let panels = content
                    .panels
                    .into_iter()
                    .map(|panel| checked_unique_panel_id(panel, panel_ids))
                    .collect::<Result<Vec<_>, _>>()?;
                let active_panel = content.active_panel.map(checked_panel_id).transpose()?;
                if let Some(active) = &active_panel
                    && !panels.contains(active)
                {
                    return Err("active panel is not present in its zone".to_string());
                }
                Ok(LayoutNode::Zone {
                    id: checked_unique_node_id(id, node_ids)?,
                    content: ZoneContent {
                        panels,
                        active_panel,
                        metadata: content.metadata,
                    },
                    constraints,
                })
            }
            Self::Container {
                id,
                layout,
                children,
                active_child,
            } => {
                let id = checked_unique_node_id(id, node_ids)?;
                let children = children
                    .into_iter()
                    .map(|child| child.into_domain(next_depth, node_ids, panel_ids))
                    .collect::<Result<Vec<_>, _>>()?;
                if active_child.is_some_and(|index| index >= children.len()) {
                    return Err("container active child is out of bounds".to_string());
                }
                Ok(LayoutNode::Container {
                    id,
                    layout,
                    children,
                    active_child,
                })
            }
        }
    }
}

fn checked_node_id(value: String) -> Result<NodeId, String> {
    if value.is_empty() {
        Err("empty docking node identity".to_string())
    } else {
        Ok(NodeId::new(value))
    }
}

fn checked_unique_node_id(value: String, node_ids: &mut HashSet<NodeId>) -> Result<NodeId, String> {
    let id = checked_node_id(value)?;
    if node_ids.insert(id.clone()) {
        Ok(id)
    } else {
        Err(format!("duplicate docking node identity: {id}"))
    }
}

fn checked_unique_panel_id(value: String, panel_ids: &mut HashSet<PanelId>) -> Result<PanelId, String> {
    let id = checked_panel_id(value)?;
    if panel_ids.insert(id.clone()) {
        Ok(id)
    } else {
        Err(format!("duplicate panel identity: {id}"))
    }
}

fn checked_panel_id(value: String) -> Result<PanelId, String> {
    if value.is_empty() {
        Err("empty panel identity".to_string())
    } else {
        Ok(PanelId::new(value))
    }
}
