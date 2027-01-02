pub(crate) mod fixtures;
pub(crate) mod model;
pub(crate) mod render;

pub(crate) use fixtures::{app_catalog_input, build_terminal_ide_showcase_model};
pub(crate) use model::{
    TERMINAL_IDE_OPEN_ACTION, TERMINAL_IDE_PALETTE_ACTION, TERMINAL_IDE_PREVIEW_ACTION,
    TERMINAL_IDE_SAVE_ACTION, TERMINAL_IDE_TEST_ACTION, TREE_RENAME_ACTION, TerminalIdeInteraction,
    TerminalIdeShowcaseState, apply_terminal_ide_action, terminal_ide_key_interaction,
};
pub(crate) use render::draw_terminal_ide_tab;
