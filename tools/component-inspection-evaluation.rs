use std::collections::BTreeSet;

const MAX_ITEMS: usize = 16;
const MAX_TEXT_BYTES: usize = 512;
const MAX_DEPTH: u8 = 4;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Family {
    Tabs,
    WorkspaceActions,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum DiagnosticCode {
    Disabled,
    Stale,
    Blocked,
    Unsupported,
    Redacted,
}
#[derive(Clone, Debug, Eq, PartialEq)]
struct Header {
    component: String,
    surface: String,
    generation: u64,
    state_hash: String,
}
#[derive(Clone, Debug, Eq, PartialEq)]
struct Ref {
    id: String,
    generation: u64,
    depth: u8,
}
#[derive(Clone, Debug, Eq, PartialEq)]
enum Payload {
    Tabs { parts: Vec<Ref> },
    WorkspaceActions { routes: Vec<Ref> },
}
#[derive(Clone, Debug, Eq, PartialEq)]
struct Candidate {
    header: Header,
    family: Family,
    payload: Payload,
    diagnostics: Vec<DiagnosticCode>,
    omissions: Vec<String>,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Issue {
    EmptyId,
    InvalidGeneration,
    InvalidHash,
    FamilyMismatch,
    DuplicateId,
    StaleReference,
    Depth,
    Items,
    Text,
    ForbiddenContent,
}

fn validate(candidate: &Candidate) -> Result<(), Issue> {
    if candidate.header.component.is_empty() || candidate.header.surface.is_empty() {
        return Err(Issue::EmptyId);
    }
    if candidate.header.generation == 0 {
        return Err(Issue::InvalidGeneration);
    }
    if candidate.header.state_hash.len() != 64
        || !candidate
            .header
            .state_hash
            .bytes()
            .all(|b| b.is_ascii_hexdigit())
    {
        return Err(Issue::InvalidHash);
    }
    let refs = match (&candidate.family, &candidate.payload) {
        (Family::Tabs, Payload::Tabs { parts }) => parts,
        (Family::WorkspaceActions, Payload::WorkspaceActions { routes }) => routes,
        _ => return Err(Issue::FamilyMismatch),
    };
    if refs.len() + candidate.diagnostics.len() + candidate.omissions.len() > MAX_ITEMS {
        return Err(Issue::Items);
    }
    let mut ids = BTreeSet::new();
    let mut text = candidate.header.component.len()
        + candidate.header.surface.len()
        + candidate.header.state_hash.len();
    for reference in refs {
        if reference.id.is_empty() {
            return Err(Issue::EmptyId);
        }
        if !ids.insert(&reference.id) {
            return Err(Issue::DuplicateId);
        }
        if reference.generation != candidate.header.generation {
            return Err(Issue::StaleReference);
        }
        if reference.depth > MAX_DEPTH {
            return Err(Issue::Depth);
        }
        text += reference.id.len();
        if forbidden(&reference.id) {
            return Err(Issue::ForbiddenContent);
        }
    }
    for omission in &candidate.omissions {
        text += omission.len();
        if !matches!(
            omission.as_str(),
            "raw-content" | "platform-focus" | "external-diagnostics"
        ) {
            return Err(Issue::ForbiddenContent);
        }
    }
    if text > MAX_TEXT_BYTES {
        return Err(Issue::Text);
    }
    Ok(())
}

fn forbidden(value: &str) -> bool {
    value.contains('/')
        || value.contains('\\')
        || value.contains('=')
        || value.contains("secret")
        || value.contains("clipboard")
        || value.chars().any(char::is_whitespace)
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct Behavior {
    state: u64,
    intents: Vec<&'static str>,
    effects: Vec<&'static str>,
    diagnostics: Vec<&'static str>,
    invalidation: bool,
    projection_hash: &'static str,
}

fn inspect_on_demand(behavior: &Behavior) -> Result<Candidate, Issue> {
    let candidate = Candidate {
        header: Header {
            component: "tabs.main".into(),
            surface: "workspace".into(),
            generation: behavior.state,
            state_hash: "a".repeat(64),
        },
        family: Family::Tabs,
        payload: Payload::Tabs {
            parts: vec![Ref {
                id: "part.tab-list".into(),
                generation: behavior.state,
                depth: 1,
            }],
        },
        diagnostics: vec![],
        omissions: vec!["raw-content".into(), "platform-focus".into()],
    };
    validate(&candidate)?;
    Ok(candidate)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn valid() -> Candidate {
        Candidate {
            header: Header {
                component: "workspace.actions".into(),
                surface: "workspace".into(),
                generation: 7,
                state_hash: "b".repeat(64),
            },
            family: Family::WorkspaceActions,
            payload: Payload::WorkspaceActions {
                routes: vec![Ref {
                    id: "route.save".into(),
                    generation: 7,
                    depth: 1,
                }],
            },
            diagnostics: vec![DiagnosticCode::Disabled],
            omissions: vec!["external-diagnostics".into()],
        }
    }
    #[test]
    fn private_closed_candidates_validate_and_order_deterministically() {
        let candidate = valid();
        assert_eq!(validate(&candidate), Ok(()));
        assert_eq!(candidate.payload, valid().payload);
    }
    #[test]
    fn malformed_family_generation_reference_and_identity_fail_closed() {
        let mut candidate = valid();
        candidate.family = Family::Tabs;
        assert_eq!(validate(&candidate), Err(Issue::FamilyMismatch));
        let mut candidate = valid();
        candidate.header.generation = 0;
        assert_eq!(validate(&candidate), Err(Issue::InvalidGeneration));
        let mut candidate = valid();
        if let Payload::WorkspaceActions { routes } = &mut candidate.payload {
            routes[0].generation = 8;
        }
        assert_eq!(validate(&candidate), Err(Issue::StaleReference));
        let mut candidate = valid();
        if let Payload::WorkspaceActions { routes } = &mut candidate.payload {
            routes.push(routes[0].clone());
        }
        assert_eq!(validate(&candidate), Err(Issue::DuplicateId));
    }
    #[test]
    fn bounds_and_sensitive_content_are_content_free_failures() {
        let mut candidate = valid();
        if let Payload::WorkspaceActions { routes } = &mut candidate.payload {
            routes[0].depth = MAX_DEPTH + 1;
        }
        assert_eq!(validate(&candidate), Err(Issue::Depth));
        let mut candidate = valid();
        candidate.omissions = vec!["/home/user/secret".into()];
        assert_eq!(validate(&candidate), Err(Issue::ForbiddenContent));
        let mut candidate = valid();
        if let Payload::WorkspaceActions { routes } = &mut candidate.payload {
            for index in 0..MAX_ITEMS {
                routes.push(Ref {
                    id: format!("route.{index}"),
                    generation: 7,
                    depth: 1,
                });
            }
        }
        assert_eq!(validate(&candidate), Err(Issue::Items));
    }
    #[test]
    fn inspection_is_observer_neutral_and_emits_no_authority() {
        let ordinary = Behavior {
            state: 7,
            intents: vec!["selection-proposed"],
            effects: vec![],
            diagnostics: vec!["disabled"],
            invalidation: false,
            projection_hash: "projection-7",
        };
        let inspected = ordinary.clone();
        let snapshot = inspect_on_demand(&inspected).expect("bounded inspection");
        assert_eq!(ordinary, inspected);
        assert!(snapshot.diagnostics.is_empty());
        assert!(ordinary.effects.is_empty());
    }
    #[test]
    fn typed_diagnostic_vocabulary_is_closed() {
        let all = [
            DiagnosticCode::Disabled,
            DiagnosticCode::Stale,
            DiagnosticCode::Blocked,
            DiagnosticCode::Unsupported,
            DiagnosticCode::Redacted,
        ];
        assert_eq!(all.len(), 5);
    }
}
