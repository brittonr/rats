# Headless Component Contracts Specification Delta

## ADDED Requirements

### Requirement: One tree focus model

r[tree_interaction.focus_model] The Meteorite tree SHALL use the roving `tabindex` as its only focus model and SHALL NOT publish `aria-activedescendant` on the tree element. `aria-selected` SHALL come from the caller-supplied `selected` identity, not from the active row. The active row SHALL be used only as the focused item.

#### Scenario: Caller selection is independent of focus

r[tree_interaction.focus_model.scenario]
- GIVEN a controlled tree with an active row and a different caller-selected row
- WHEN the tree renders
- THEN exactly the caller-selected row MUST report `aria-selected="true"`
- AND the tree element MUST NOT contain `aria-activedescendant`
- AND the active row MUST keep the roving `tabindex`

### Requirement: Tree typeahead

r[tree_interaction.typeahead] `TreeMessage::Typeahead(char)` SHALL move the active identity to the next eligible visible row whose label starts with the character, wrapping at the end and skipping disabled rows. It SHALL preserve the catalog, expansion, selection, and policy.

#### Scenario: Typeahead wraps and skips disabled rows

r[tree_interaction.typeahead.scenario]
- GIVEN an expanded tree with enabled and disabled visible rows
- WHEN a printable character is reduced
- THEN the next matching enabled row MUST become active
- AND a disabled match MUST be skipped
- AND no expansion or selection intent MUST be emitted

### Requirement: Listbox typeahead

r[listbox_model.typeahead] `ListboxMessage::Typeahead(char)` SHALL move the active identity to the next eligible, currently filtered option whose label starts with the character, wrapping at the end and skipping disabled and hidden options. It SHALL NOT replace the query. An editable combobox SHALL keep printable characters in its query, SHALL publish `aria-autocomplete="list"` and `aria-haspopup="listbox"`, and SHALL leave Home and End to the text caret.

#### Scenario: Non-editable typeahead and editable caret behavior

r[listbox_model.typeahead.scenario]
- GIVEN a listbox with an active option and a non-editable consumer
- WHEN a printable character is reduced
- THEN the next matching eligible option MUST become active and the query MUST stay unchanged
- AND in the editable Meteorite combobox Home and End MUST NOT call First or Last and MUST NOT prevent the caret default
