use std::collections::BTreeSet;

const MAX_DOCUMENTS: usize = 8;
const MAX_VIEWS: usize = 16;
const MAX_DECORATIONS: usize = 32;

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
struct DocumentId(&'static str);
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
struct ViewId(&'static str);
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
struct PaneId(&'static str);
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Revision(u64);
#[derive(Clone, Debug, Eq, PartialEq)]
struct Document {
    id: DocumentId,
    revision: Revision,
    byte_len: usize,
    read_only: bool,
}
#[derive(Clone, Debug, Eq, PartialEq)]
struct View {
    id: ViewId,
    document: DocumentId,
    observed: Revision,
    cursor_byte: usize,
    selection: Option<(usize, usize)>,
    first_visible_line: u64,
}
#[derive(Clone, Debug, Eq, PartialEq)]
struct PaneAttachment {
    pane: PaneId,
    view: ViewId,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum DecorationRole {
    Diagnostic,
    Search,
    Link,
    Selection,
    Fold,
    Annotation,
}
#[derive(Clone, Debug, Eq, PartialEq)]
struct Decoration {
    id: &'static str,
    document: DocumentId,
    observed: Revision,
    range: (usize, usize),
    role: DecorationRole,
    visible: bool,
}
#[derive(Clone, Debug, Eq, PartialEq)]
struct Candidate {
    documents: Vec<Document>,
    views: Vec<View>,
    panes: Vec<PaneAttachment>,
    decorations: Vec<Decoration>,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Issue {
    TooMany,
    DuplicateDocument,
    DuplicateView,
    DuplicatePane,
    MissingDocument,
    MissingView,
    StaleRevision,
    InvalidRange,
    InvalidCursor,
}

fn validate(candidate: &Candidate) -> Result<(), Issue> {
    if candidate.documents.len() > MAX_DOCUMENTS
        || candidate.views.len() > MAX_VIEWS
        || candidate.decorations.len() > MAX_DECORATIONS
    {
        return Err(Issue::TooMany);
    }
    let mut documents = BTreeSet::new();
    for document in &candidate.documents {
        if !documents.insert(&document.id) {
            return Err(Issue::DuplicateDocument);
        }
    }
    let mut views = BTreeSet::new();
    for view in &candidate.views {
        if !views.insert(&view.id) {
            return Err(Issue::DuplicateView);
        }
        let Some(document) = candidate
            .documents
            .iter()
            .find(|document| document.id == view.document)
        else {
            return Err(Issue::MissingDocument);
        };
        if view.observed != document.revision {
            return Err(Issue::StaleRevision);
        }
        if view.cursor_byte > document.byte_len {
            return Err(Issue::InvalidCursor);
        }
        if let Some((start, end)) = view.selection
            && (start > end || end > document.byte_len)
        {
            return Err(Issue::InvalidRange);
        }
    }
    let mut panes = BTreeSet::new();
    for attachment in &candidate.panes {
        if !panes.insert(&attachment.pane) {
            return Err(Issue::DuplicatePane);
        }
        if !views.contains(&attachment.view) {
            return Err(Issue::MissingView);
        }
    }
    for decoration in &candidate.decorations {
        let Some(document) = candidate
            .documents
            .iter()
            .find(|document| document.id == decoration.document)
        else {
            return Err(Issue::MissingDocument);
        };
        if decoration.observed != document.revision {
            return Err(Issue::StaleRevision);
        }
        if decoration.range.0 > decoration.range.1 || decoration.range.1 > document.byte_len {
            return Err(Issue::InvalidRange);
        }
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct PositionFacts {
    bytes: usize,
    scalars: usize,
    utf16_units: usize,
    lines: usize,
    byte_boundaries: usize,
}
fn position_facts(text: &str) -> PositionFacts {
    PositionFacts {
        bytes: text.len(),
        scalars: text.chars().count(),
        utf16_units: text.encode_utf16().count(),
        lines: text.split_inclusive('\n').count().max(1),
        byte_boundaries: text.char_indices().count() + 1,
    }
}
fn remap_offset(
    offset: usize,
    edit_start: usize,
    removed_bytes: usize,
    inserted_bytes: usize,
) -> Option<usize> {
    let edit_end = edit_start.checked_add(removed_bytes)?;
    if offset < edit_start {
        Some(offset)
    } else if offset <= edit_end {
        None
    } else {
        offset
            .checked_sub(removed_bytes)?
            .checked_add(inserted_bytes)
    }
}

fn valid() -> Candidate {
    Candidate {
        documents: vec![Document {
            id: DocumentId("doc.main"),
            revision: Revision(7),
            byte_len: 32,
            read_only: false,
        }],
        views: vec![
            View {
                id: ViewId("view.left"),
                document: DocumentId("doc.main"),
                observed: Revision(7),
                cursor_byte: 3,
                selection: None,
                first_visible_line: 0,
            },
            View {
                id: ViewId("view.right"),
                document: DocumentId("doc.main"),
                observed: Revision(7),
                cursor_byte: 20,
                selection: Some((16, 24)),
                first_visible_line: 10,
            },
        ],
        panes: vec![
            PaneAttachment {
                pane: PaneId("pane.left"),
                view: ViewId("view.left"),
            },
            PaneAttachment {
                pane: PaneId("pane.right"),
                view: ViewId("view.right"),
            },
        ],
        decorations: vec![Decoration {
            id: "diagnostic.1",
            document: DocumentId("doc.main"),
            observed: Revision(7),
            range: (4, 8),
            role: DecorationRole::Diagnostic,
            visible: true,
        }],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn one_document_supports_independent_views_and_pane_lifetime() {
        let mut candidate = valid();
        assert_eq!(validate(&candidate), Ok(()));
        candidate.views[0].cursor_byte = 9;
        assert_eq!(candidate.views[1].cursor_byte, 20);
        candidate.panes.remove(0);
        assert_eq!(candidate.documents.len(), 1);
        assert_eq!(candidate.views.len(), 2);
        assert_eq!(validate(&candidate), Ok(()));
        candidate.panes.push(PaneAttachment {
            pane: PaneId("pane.bottom"),
            view: ViewId("view.left"),
        });
        assert_eq!(validate(&candidate), Ok(()));
    }
    #[test]
    fn duplicate_missing_and_stale_references_reject_atomically() {
        let accepted = valid();
        let mut candidate = accepted.clone();
        candidate.documents.push(candidate.documents[0].clone());
        assert_eq!(validate(&candidate), Err(Issue::DuplicateDocument));
        assert_eq!(validate(&accepted), Ok(()));
        let mut candidate = accepted.clone();
        candidate.views[0].document = DocumentId("doc.missing");
        assert_eq!(validate(&candidate), Err(Issue::MissingDocument));
        let mut candidate = accepted.clone();
        candidate.views[0].observed = Revision(6);
        assert_eq!(validate(&candidate), Err(Issue::StaleRevision));
        let mut candidate = accepted.clone();
        candidate.panes[0].view = ViewId("view.missing");
        assert_eq!(validate(&candidate), Err(Issue::MissingView));
    }
    #[test]
    fn ranges_and_decorations_are_revision_bound() {
        let mut candidate = valid();
        candidate.decorations[0].observed = Revision(8);
        assert_eq!(validate(&candidate), Err(Issue::StaleRevision));
        let mut candidate = valid();
        candidate.decorations[0].range = (9, 4);
        assert_eq!(validate(&candidate), Err(Issue::InvalidRange));
        let roles = [
            DecorationRole::Diagnostic,
            DecorationRole::Search,
            DecorationRole::Link,
            DecorationRole::Selection,
            DecorationRole::Fold,
            DecorationRole::Annotation,
        ];
        assert_eq!(roles.len(), 6);
    }
    #[test]
    fn unicode_units_are_not_silently_equated() {
        let ascii = position_facts("abc");
        assert_eq!((ascii.bytes, ascii.scalars, ascii.utf16_units), (3, 3, 3));
        let combining = position_facts("e\u{301}");
        assert_eq!(
            (combining.bytes, combining.scalars, combining.utf16_units),
            (3, 2, 2)
        );
        let emoji = position_facts("👩‍💻");
        assert!(emoji.bytes > emoji.scalars);
        assert!(emoji.utf16_units > emoji.scalars);
        let crlf = position_facts("a\r\nb");
        assert_eq!(crlf.lines, 2);
    }
    #[test]
    fn edit_remapping_requires_explicit_inside_range_policy() {
        assert_eq!(remap_offset(2, 4, 3, 5), Some(2));
        assert_eq!(remap_offset(5, 4, 3, 5), None);
        assert_eq!(remap_offset(10, 4, 3, 5), Some(12));
    }
}
