use std::collections::BTreeMap;

const MAX_MAPPINGS: usize = 16;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
struct ComponentRowId(u64);

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
struct DownstreamViewId(u64);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct DownstreamRevision(u64);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct DownstreamSnapshot {
    revision: DownstreamRevision,
    focused: DownstreamViewId,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ComponentIntent {
    ActivateRequested(ComponentRowId),
    FocusRequested(ComponentRowId),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum DownstreamCommand {
    Activate {
        view: DownstreamViewId,
        expected_revision: DownstreamRevision,
    },
    Focus {
        view: DownstreamViewId,
        expected_revision: DownstreamRevision,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum TranslationError {
    MappingBound,
    DuplicateComponentId,
    MissingMapping,
    StaleSnapshot,
    MissingCapability,
    Unauthorized,
}

struct FrontendAdapter {
    accepted_revision: DownstreamRevision,
    mappings: BTreeMap<ComponentRowId, DownstreamViewId>,
}

impl FrontendAdapter {
    fn from_snapshot(
        snapshot: DownstreamSnapshot,
        mappings: impl IntoIterator<Item = (ComponentRowId, DownstreamViewId)>,
    ) -> Result<Self, TranslationError> {
        let mut accepted = BTreeMap::new();
        for (component, downstream) in mappings.into_iter().take(MAX_MAPPINGS + 1) {
            if accepted.len() == MAX_MAPPINGS {
                return Err(TranslationError::MappingBound);
            }
            if accepted.insert(component, downstream).is_some() {
                return Err(TranslationError::DuplicateComponentId);
            }
        }
        Ok(Self {
            accepted_revision: snapshot.revision,
            mappings: accepted,
        })
    }

    fn translate(
        &self,
        intent: ComponentIntent,
        current: DownstreamSnapshot,
        has_capability: bool,
        is_authorized: bool,
    ) -> Result<DownstreamCommand, TranslationError> {
        if current.revision != self.accepted_revision {
            return Err(TranslationError::StaleSnapshot);
        }
        if !has_capability {
            return Err(TranslationError::MissingCapability);
        }
        if !is_authorized {
            return Err(TranslationError::Unauthorized);
        }
        let (component, is_focus) = match intent {
            ComponentIntent::ActivateRequested(component) => (component, false),
            ComponentIntent::FocusRequested(component) => (component, true),
        };
        let view = self
            .mappings
            .get(&component)
            .copied()
            .ok_or(TranslationError::MissingMapping)?;
        if is_focus {
            Ok(DownstreamCommand::Focus {
                view,
                expected_revision: current.revision,
            })
        } else {
            Ok(DownstreamCommand::Activate {
                view,
                expected_revision: current.revision,
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const REVISION: DownstreamRevision = DownstreamRevision(7);
    const VIEW: DownstreamViewId = DownstreamViewId(11);
    const ROW: ComponentRowId = ComponentRowId(11);

    fn snapshot(revision: DownstreamRevision) -> DownstreamSnapshot {
        DownstreamSnapshot {
            revision,
            focused: VIEW,
        }
    }

    fn adapter() -> FrontendAdapter {
        FrontendAdapter::from_snapshot(snapshot(REVISION), [(ROW, VIEW)]).expect("bounded mapping")
    }

    #[test]
    fn explicit_mapping_and_current_authority_produce_a_command() {
        let command = adapter()
            .translate(
                ComponentIntent::ActivateRequested(ROW),
                snapshot(REVISION),
                true,
                true,
            )
            .expect("current authorized command");
        assert_eq!(
            command,
            DownstreamCommand::Activate {
                view: VIEW,
                expected_revision: REVISION,
            }
        );
    }

    #[test]
    fn stale_capability_and_authorization_fail_before_effect_authority() {
        let adapter = adapter();
        assert_eq!(
            adapter.translate(
                ComponentIntent::FocusRequested(ROW),
                snapshot(DownstreamRevision(8)),
                true,
                true,
            ),
            Err(TranslationError::StaleSnapshot)
        );
        assert_eq!(
            adapter.translate(
                ComponentIntent::FocusRequested(ROW),
                snapshot(REVISION),
                false,
                true,
            ),
            Err(TranslationError::MissingCapability)
        );
        assert_eq!(
            adapter.translate(
                ComponentIntent::FocusRequested(ROW),
                snapshot(REVISION),
                true,
                false,
            ),
            Err(TranslationError::Unauthorized)
        );
    }
}
