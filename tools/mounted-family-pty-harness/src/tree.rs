//! Tree mounted fixture over `rat-tree`'s production `TreeState` and `Tree`.

use crossterm::event::KeyCode;
use rat_tree::{NodeId, SimpleTree, Tree, TreeAction, TreeState};
use ratatui::widgets::Block;
use ratcore::hash::blake3_hex;
use ratcore::headless_components::{CoreTenFamily, MountedFamilyPtyReceipt};

use crate::harness;

const FACTS: &[&str] = &[
    "mounted",
    "root-expanded",
    "child-expanded",
    "traversal",
    "selection-committed",
    "leaf-expand-refused",
];
const MAX_EVENTS: usize = 10;
const VIEWPORT_HEIGHT: usize = 8;
const ROOT: NodeId = NodeId::new(0);
const ALPHA: NodeId = NodeId::new(1);
const NESTED: NodeId = NodeId::new(2);
const BETA: NodeId = NodeId::new(3);

struct Fixture {
    data: SimpleTree,
    state: TreeState,
    root_expanded: bool,
    child_expanded: bool,
    traversal: bool,
    committed: Option<NodeId>,
    leaf_expand_refused: bool,
    frames: usize,
}

impl Fixture {
    fn new() -> Self {
        let data = SimpleTree::new(vec![
            (ROOT, None, "Workspace".to_string()),
            (ALPHA, Some(ROOT), "Alpha".to_string()),
            (NESTED, Some(ALPHA), "Nested".to_string()),
            (BETA, Some(ROOT), "Beta".to_string()),
        ]);
        let state = TreeState::new(&data);
        Self {
            data,
            state,
            root_expanded: false,
            child_expanded: false,
            traversal: false,
            committed: None,
            leaf_expand_refused: false,
            frames: 0,
        }
    }

    fn render(&mut self, frame: &mut ratatui::Frame) {
        self.frames = self.frames.saturating_add(1);
        let area = frame.area();
        let widget = Tree::new(&self.data).block(Block::bordered().title(" Workspace "));
        let state = &self.state;
        widget.render_ref(area, frame.buffer_mut(), state);
    }

    fn handle(&mut self, key: KeyCode) -> Result<(), &'static str> {
        let action = match key {
            KeyCode::Right => TreeAction::Expand,
            KeyCode::Down => TreeAction::Down,
            KeyCode::Enter => TreeAction::Select,
            _ => return Ok(()),
        };
        let is_expand = action == TreeAction::Expand;
        let is_down = action == TreeAction::Down;
        let is_select = action == TreeAction::Select;
        let selected = self.state.apply(action, &self.data, VIEWPORT_HEIGHT);
        if is_expand {
                if self.state.cursor_node_id() == Some(ROOT)
                    && self.state.expanded.contains(&ROOT)
                    && self.state.visible_rows.len() == 3
                {
                    self.root_expanded = true;
                } else if self.state.cursor_node_id() == Some(ALPHA)
                    && self.state.expanded.contains(&ALPHA)
                    && self.state.visible_rows.len() == 4
                {
                    self.child_expanded = true;
                } else if self.state.cursor_node_id() == Some(NESTED)
                    && !self.state.expanded.contains(&NESTED)
                    && self.state.visible_rows.len() == 4
                {
                    self.leaf_expand_refused = true;
                }
        } else if is_down {
            if self.state.cursor_node_id() == Some(NESTED) {
                self.traversal = true;
            }
        } else if is_select {
            if selected == Some(NESTED) {
                self.committed = selected;
            }
        }
        Ok(())
    }

    fn validate(&self) -> Result<(), &'static str> {
        if !self.root_expanded
            || !self.child_expanded
            || !self.traversal
            || self.committed != Some(NESTED)
            || !self.leaf_expand_refused
            || self.state.cursor_node_id() != Some(NESTED)
            || self.state.visible_rows.len() != 4
            || self.frames < 6
        {
            return Err("final-state-mismatch");
        }
        Ok(())
    }

    fn receipt(&self) -> Result<MountedFamilyPtyReceipt, &'static str> {
        self.validate()?;
        let observation = format!(
            "tree|rows={}|cursor={}|committed={}|root={}|child={}|leaf_refused={}",
            self.state.visible_rows.len(),
            self.state
                .cursor_node_id()
                .map_or_else(|| "none".to_string(), |id| id.to_string()),
            self.committed.map_or_else(|| "none".to_string(), |id| id.to_string()),
            self.root_expanded,
            self.child_expanded,
            self.leaf_expand_refused,
        );
        MountedFamilyPtyReceipt::new(
            CoreTenFamily::Tree,
            FACTS,
            blake3_hex(observation.as_bytes()),
            &[],
            true,
        )
        .map_err(|_| "receipt-invalid")
    }
}

pub fn run() -> Result<MountedFamilyPtyReceipt, &'static str> {
    let mut fixture = Fixture::new();
    let mut terminal = harness::open_terminal()?;
    let result = drive(&mut terminal, &mut fixture);
    harness::close_terminal(&mut terminal)?;
    result?;
    fixture.receipt()
}

fn drive(
    terminal: &mut ratatui::Terminal<ratatui::backend::CrosstermBackend<std::io::Stdout>>,
    fixture: &mut Fixture,
) -> Result<(), &'static str> {
    harness::draw(terminal, |frame| fixture.render(frame))?;
    for _ in 0..MAX_EVENTS {
        let Some(key) = harness::read_key()? else {
            return Err("event-timeout");
        };
        if key == KeyCode::Char('q') {
            fixture.validate()?;
            return Ok(());
        }
        fixture.handle(key)?;
        harness::draw(terminal, |frame| fixture.render(frame))?;
    }
    Err("event-capacity")
}

pub fn self_test() -> Result<(), &'static str> {
    let fixture = Fixture::new();
    if fixture.state.visible_rows.len() != 1 || fixture.state.cursor != 0 {
        return Err("self-test-fixture");
    }
    Ok(())
}
