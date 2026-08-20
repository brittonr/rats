use super::*;

/// One saved modal boundary and the focus snapshot observed before entry.
///
/// Scope identity and restoration data enter and leave the focus graph
/// together: closing the frame is the only operation that consumes them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModalFrame {
    /// Modal scope identity for this frame.
    pub scope: FocusScopeId,
    /// Focus node that was active when this frame was entered.
    pub saved_focus: Option<FocusNodeId>,
}

/// Pure focus graph.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FocusGraph {
    pub(super) scopes: std::collections::BTreeMap<FocusScopeId, FocusScope>,
    pub(super) nodes: std::collections::BTreeMap<FocusNodeId, FocusNode>,
    pub(super) order: Vec<FocusNodeId>,
    pub(super) active: Option<FocusNodeId>,
    pub(super) modal_frames: Vec<ModalFrame>,
}

impl FocusGraph {
    /// Creates an empty graph.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds or replaces a scope.
    #[must_use]
    pub fn with_scope(mut self, scope: FocusScope) -> Self {
        self.scopes.insert(scope.id.clone(), scope);
        self
    }

    /// Adds or replaces a focus node.
    #[must_use]
    pub fn with_node(mut self, node: FocusNode) -> Self {
        if !self.order.iter().any(|id| id == &node.id) {
            self.order.push(node.id.clone());
        }
        self.nodes.insert(node.id.clone(), node);
        self
    }

    /// Returns the active node ID.
    #[must_use]
    pub fn active_id(&self) -> Option<&FocusNodeId> {
        self.active.as_ref()
    }

    /// Returns the active modal scope ID.
    ///
    /// Compatibility view of the top modal frame. Use [`FocusGraph::modal_frames`]
    /// to inspect the complete nested modal order.
    #[must_use]
    pub fn modal_scope(&self) -> Option<&FocusScopeId> {
        self.modal_frames.last().map(|frame| &frame.scope)
    }

    /// Returns the complete open modal frame order, bottom first.
    ///
    /// The last frame is the active trap. The projection is read-only: frames
    /// change only through [`FocusGraph::enter_modal`] and
    /// [`FocusGraph::leave_modal`].
    #[must_use]
    pub fn modal_frames(&self) -> &[ModalFrame] {
        &self.modal_frames
    }

    /// Returns a node by ID.
    #[must_use]
    pub fn node(&self, id: &FocusNodeId) -> Option<&FocusNode> {
        self.nodes.get(id)
    }

    /// Returns a scope by ID.
    #[must_use]
    pub fn scope(&self, id: &FocusScopeId) -> Option<&FocusScope> {
        self.scopes.get(id)
    }

    /// Activates the first eligible node in the current traversal scope.
    ///
    /// # Errors
    ///
    /// Returns [`FocusError::NoEligibleTarget`] when no eligible node exists, or
    /// another validation error when the graph is invalid.
    pub fn activate_first(mut self) -> Result<Self, FocusError> {
        self.validate()?;
        let target = self.eligible_ids().into_iter().next().ok_or_else(|| {
            FocusError::new(
                FocusErrorCode::NoEligibleTarget,
                None,
                "no eligible focus target",
            )
        })?;
        self.active = Some(target);
        Ok(self)
    }

    /// Focuses a specific node if it is eligible and inside any active modal trap.
    ///
    /// # Errors
    ///
    /// Returns [`FocusError`] when the target is missing, disabled, hidden, or
    /// outside the active modal scope.
    pub fn focus_node(mut self, id: &FocusNodeId) -> Result<(Self, FocusTransition), FocusError> {
        self.validate()?;
        let target = self.nodes.get(id).ok_or_else(|| {
            FocusError::new(
                FocusErrorCode::UnknownNode,
                Some(FocusErrorId::Node(id.clone())),
                "focus target is missing",
            )
        })?;
        if !target.eligible() {
            return Err(FocusError::new(
                FocusErrorCode::NoEligibleTarget,
                Some(FocusErrorId::Node(id.clone())),
                "focus target is disabled or hidden",
            ));
        }
        if !self.node_allowed_by_modal(target) {
            return Err(FocusError::new(
                FocusErrorCode::ModalEscape,
                Some(FocusErrorId::Node(id.clone())),
                "focus target is outside active modal scope",
            ));
        }
        let previous = self.active.clone();
        self.active = Some(id.clone());
        let transition = self.transition(previous);
        Ok((self, transition))
    }

    /// Enters a modal scope and focuses the first eligible node inside it.
    ///
    /// Entry validates scope existence, modal classification, duplicate
    /// policy, and target eligibility before any mutation: an invalid
    /// request leaves the complete graph and modal stack unchanged.
    /// Re-entering the current top scope is idempotent and never replaces
    /// the saved focus snapshot.
    ///
    /// # Errors
    ///
    /// Returns [`FocusError`] when the scope is missing, not modal, already
    /// open below the top frame, or has no eligible target.
    pub fn enter_modal(&mut self, scope_id: &FocusScopeId) -> Result<FocusTransition, FocusError> {
        self.validate()?;
        let scope = self.scopes.get(scope_id).ok_or_else(|| {
            FocusError::new(
                FocusErrorCode::UnknownScope,
                Some(FocusErrorId::Scope(scope_id.clone())),
                "modal scope is missing",
            )
        })?;
        if !scope.modal {
            return Err(FocusError::new(
                FocusErrorCode::ScopeNotModal,
                Some(FocusErrorId::Scope(scope_id.clone())),
                "modal entry requires a scope classified modal",
            ));
        }
        if self
            .modal_frames
            .last()
            .is_some_and(|top| top.scope == *scope_id)
        {
            let previous = self.active.clone();
            return Ok(self.transition(previous));
        }
        if self
            .modal_frames
            .iter()
            .any(|frame| frame.scope == *scope_id)
        {
            return Err(FocusError::new(
                FocusErrorCode::DuplicateModalScope,
                Some(FocusErrorId::Scope(scope_id.clone())),
                "modal scope is already open below the top modal frame",
            ));
        }
        let target = self
            .first_eligible_in_boundary(Some(scope_id))
            .ok_or_else(|| {
                FocusError::new(
                    FocusErrorCode::NoEligibleTarget,
                    Some(FocusErrorId::Scope(scope_id.clone())),
                    "modal scope has no eligible focus target",
                )
            })?;
        let previous = self.active.clone();
        self.modal_frames.push(ModalFrame {
            scope: scope_id.clone(),
            saved_focus: previous.clone(),
        });
        self.active = Some(target);
        Ok(self.transition(previous))
    }

    /// Closes the top modal frame and restores its saved focus.
    ///
    /// Only the top frame is removed; the next lower frame becomes the active
    /// trap. When the saved focus is missing, hidden, disabled, or outside the
    /// restored boundary, the first eligible target inside that boundary is
    /// selected and the transition records the fallback. When no eligible
    /// target exists, the frame is restored and the close is rejected without
    /// partial mutation.
    ///
    /// # Errors
    ///
    /// Returns [`FocusError::NoActiveModal`] when no modal frame is open and
    /// [`FocusError::NoEligibleTarget`] when no restore or fallback target
    /// exists inside the restored boundary.
    pub fn leave_modal(&mut self) -> Result<FocusTransition, FocusError> {
        self.validate()?;
        let Some(frame) = self.modal_frames.pop() else {
            return Err(FocusError::new(
                FocusErrorCode::NoActiveModal,
                None,
                "modal close requested while no modal frame is open",
            ));
        };
        let boundary = self.modal_frames.last().map(|top| top.scope.clone());
        let saved_usable = frame.saved_focus.as_ref().is_some_and(|id| {
            self.nodes.get(id).is_some_and(FocusNode::eligible)
                && boundary
                    .as_ref()
                    .is_none_or(|scope_id| self.scope_contains(scope_id, &self.nodes[id].scope))
        });
        let (target, fallback) = if saved_usable {
            (frame.saved_focus.clone(), false)
        } else {
            let fallback_target = self.first_eligible_in_boundary(boundary.as_ref());
            let Some(fallback_target) = fallback_target else {
                self.modal_frames.push(frame);
                return Err(FocusError::new(
                    FocusErrorCode::NoEligibleTarget,
                    None,
                    "no restore focus target inside the restored modal boundary",
                ));
            };
            (Some(fallback_target), frame.saved_focus.is_some())
        };
        let previous = self.active.clone();
        self.active = target;
        let mut transition = self.transition(previous);
        transition.fallback = fallback;
        Ok(transition)
    }

    pub(super) fn transition(&self, previous: Option<FocusNodeId>) -> FocusTransition {
        FocusTransition {
            previous,
            active: self.active.clone(),
            announcement: self
                .active
                .as_ref()
                .and_then(|id| self.nodes.get(id))
                .map(Self::announcement_for),
            fallback: false,
        }
    }

    pub(super) fn announcement_for(node: &FocusNode) -> String {
        format!("{}{}{}", node.role.label(), STATUS_SEPARATOR, node.label)
    }
}
