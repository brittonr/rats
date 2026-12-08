//! Docking/SplitPane mounted fixture over `rat-chrome`'s production split pane.

use crossterm::event::KeyCode;
use rat_chrome::{
    DividerPos, SplitOrientation, SplitPaneModel, SplitPaneStyle, compute_split_regions,
    render_split_pane,
};
use ratatui::layout::Rect;
use ratatui::widgets::Block;
use ratcore::hash::blake3_hex;
use ratcore::headless_components::{CoreTenFamily, MountedFamilyPtyReceipt};

use crate::harness;

const FACTS: &[&str] = &[
    "mounted",
    "divider-moved",
    "divider-returned",
    "min-clamped",
    "regions-stable",
];
const MAX_EVENTS: usize = 8;
const VIEWPORT_WIDTH: u16 = 40;
const MIN_FIRST: u16 = 4;
const MIN_SECOND: u16 = 4;
const START_OFFSET: u16 = 10;

struct Fixture {
    model: SplitPaneModel,
    divider_moved: bool,
    divider_returned: bool,
    min_clamped: bool,
    regions_stable: bool,
    frames: usize,
}

impl Fixture {
    fn new() -> Self {
        Self {
            model: SplitPaneModel::new(DividerPos::FromStart(START_OFFSET))
                .with_orientation(SplitOrientation::Horizontal)
                .with_min_sizes(MIN_FIRST, MIN_SECOND),
            divider_moved: false,
            divider_returned: false,
            min_clamped: false,
            regions_stable: false,
            frames: 0,
        }
    }

    fn render(&mut self, frame: &mut ratatui::Frame) {
        self.frames = self.frames.saturating_add(1);
        let area = Rect::new(0, 0, frame.area().width, frame.area().height.min(10));
        let regions = render_split_pane(
            frame,
            area,
            &self.model,
            &SplitPaneStyle::default_for_orientation(self.model.orientation),
        );
        if regions.first.width > 0 {
            frame.render_widget(Block::bordered().title(" Left "), regions.first);
        }
        if regions.second.width > 0 {
            frame.render_widget(Block::bordered().title(" Right "), regions.second);
        }
    }

    fn handle(&mut self, key: KeyCode) -> Result<(), &'static str> {
        match key {
            KeyCode::Right => {
                let offset = self.model.move_divider(3, VIEWPORT_WIDTH);
                if offset == START_OFFSET + 3 {
                    self.divider_moved = true;
                }
            }
            KeyCode::Left => {
                let offset = self.model.move_divider(-2, VIEWPORT_WIDTH);
                if offset == START_OFFSET + 1 {
                    self.divider_returned = true;
                }
            }
            KeyCode::Char('m') => {
                let offset = self.model.move_divider(-100, VIEWPORT_WIDTH);
                let regions = compute_split_regions(
                    Rect::new(0, 0, VIEWPORT_WIDTH, 10),
                    &self.model,
                );
                self.min_clamped = offset == MIN_FIRST
                    && regions.first.width == MIN_FIRST
                    && regions.divider.x == MIN_FIRST
                    && regions.second.width
                        == VIEWPORT_WIDTH.saturating_sub(MIN_FIRST).saturating_sub(1);
                self.regions_stable = regions.first.x == 0
                    && regions.divider.width == 1
                    && regions.second.x == regions.divider.x.saturating_add(1);
            }
            _ => {}
        }
        Ok(())
    }

    fn validate(&self) -> Result<(), &'static str> {
        if !self.divider_moved
            || !self.divider_returned
            || !self.min_clamped
            || !self.regions_stable
            || self.model.divider != DividerPos::FromStart(MIN_FIRST)
            || self.frames < 4
        {
            return Err("final-state-mismatch");
        }
        Ok(())
    }

    fn receipt(&self) -> Result<MountedFamilyPtyReceipt, &'static str> {
        self.validate()?;
        let observation = format!(
            "docking|divider={:?}|moved={}|returned={}|clamped={}|stable={}",
            self.model.divider,
            self.divider_moved,
            self.divider_returned,
            self.min_clamped,
            self.regions_stable,
        );
        MountedFamilyPtyReceipt::new(
            CoreTenFamily::DockingSplitPane,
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
    let model = SplitPaneModel::new(DividerPos::FromStart(START_OFFSET))
        .with_min_sizes(MIN_FIRST, MIN_SECOND);
    let regions = compute_split_regions(Rect::new(0, 0, VIEWPORT_WIDTH, 10), &model);
    if regions.divider.x != START_OFFSET || regions.second.width == 0 {
        return Err("self-test-fixture");
    }
    Ok(())
}
