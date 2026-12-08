//! Date/Time/Validated-Inputs mounted fixture over the production terminal
//! calendar, time input, and validated percentage scalar.

use crossterm::event::KeyCode;
use rat_datepicker::calendar::{
    CalDate, CalendarAction, CalendarGrid, CalendarGridState, CalendarResult,
    handle_calendar_action,
};
use rat_datepicker::style::CalendarStyle;
use rat_datepicker::time_input::{TimeAction, TimeInput, TimeInputState, dispatch_time_action};
use ratatui::layout::Rect;
use ratatui::widgets::Block;
use ratcore::hash::blake3_hex;
use ratcore::headless_components::{CoreTenFamily, MountedFamilyPtyReceipt};
use ratcore::validated_values::Percent;

use crate::harness;

const FACTS: &[&str] = &[
    "mounted",
    "date-moved",
    "date-confirmed",
    "time-committed",
    "percent-refused",
    "state-preserved",
];
const MAX_EVENTS: usize = 8;
const INITIAL_HOURS: u8 = 10;
const INITIAL_MINUTES: u8 = 30;
const EXPECTED_MINUTES: u8 = 31;

struct Fixture {
    calendar: CalendarGridState,
    time: TimeInputState,
    initial_date: CalDate,
    date_moved: bool,
    date_confirmed: Option<CalDate>,
    time_committed: bool,
    percent_refused: bool,
    state_preserved: bool,
    frames: usize,
}

impl Fixture {
    fn new() -> Result<Self, &'static str> {
        let initial_date = CalDate::new(2026, 12, 7).map_err(|_| "fixture-date")?;
        let time =
            TimeInputState::new(INITIAL_HOURS, INITIAL_MINUTES).map_err(|_| "fixture-time")?;
        Ok(Self {
            calendar: CalendarGridState::new(initial_date),
            time,
            initial_date,
            date_moved: false,
            date_confirmed: None,
            time_committed: false,
            percent_refused: false,
            state_preserved: false,
            frames: 0,
        })
    }

    fn render(&mut self, frame: &mut ratatui::Frame) {
        self.frames = self.frames.saturating_add(1);
        let area = frame.area();
        let calendar_area = Rect::new(area.x, area.y, area.width, area.height.min(9));
        CalendarGrid::new(CalendarStyle::default()).render_ref(
            calendar_area,
            frame.buffer_mut(),
            &self.calendar,
        );
        let time_area = Rect::new(
            area.x,
            calendar_area.y.saturating_add(calendar_area.height),
            area.width.min(24),
            3.min(area.height.saturating_sub(calendar_area.height)),
        );
        TimeInput::new()
            .block(Block::bordered().title(" Time "))
            .render_ref(time_area, frame.buffer_mut(), &self.time);
    }

    fn handle(&mut self, key: KeyCode) -> Result<(), &'static str> {
        match key {
            KeyCode::Right => {
                if handle_calendar_action(&mut self.calendar, CalendarAction::NextDay)
                    == CalendarResult::Handled
                    && self.calendar.selected != self.initial_date
                {
                    self.date_moved = true;
                }
            }
            KeyCode::Enter => {
                if let CalendarResult::Confirmed(date) =
                    handle_calendar_action(&mut self.calendar, CalendarAction::Confirm)
                {
                    self.date_confirmed = Some(date);
                }
            }
            KeyCode::Char('t') => {
                let _ = dispatch_time_action(&mut self.time, TimeAction::NextField);
                let _ = dispatch_time_action(&mut self.time, TimeAction::Increment);
                self.time_committed =
                    self.time.hours() == INITIAL_HOURS && self.time.minutes() == EXPECTED_MINUTES;
            }
            KeyCode::Char('p') => {
                let refused = Percent::try_new(101).is_err();
                let accepted = Percent::try_new(50).map_err(|_| "percent-accepted")?;
                self.percent_refused = refused && accepted.get() == 50;
                self.state_preserved = self.calendar.selected != self.initial_date
                    && self.time.minutes() == EXPECTED_MINUTES;
            }
            _ => {}
        }
        Ok(())
    }

    fn validate(&self) -> Result<(), &'static str> {
        if !self.date_moved
            || self.date_confirmed != Some(self.calendar.selected)
            || !self.time_committed
            || !self.percent_refused
            || !self.state_preserved
            || self.frames < 5
        {
            return Err("final-state-mismatch");
        }
        Ok(())
    }

    fn receipt(&self) -> Result<MountedFamilyPtyReceipt, &'static str> {
        self.validate()?;
        let confirmed = self.date_confirmed.unwrap_or(self.initial_date);
        let observation = format!(
            "date-time|selected={:04}-{:02}-{:02}|confirmed={:04}-{:02}-{:02}|time={:02}:{:02}|percent_refused={}|preserved={}",
            self.calendar.selected.year(),
            self.calendar.selected.month(),
            self.calendar.selected.day(),
            confirmed.year(),
            confirmed.month(),
            confirmed.day(),
            self.time.hours(),
            self.time.minutes(),
            self.percent_refused,
            self.state_preserved,
        );
        MountedFamilyPtyReceipt::new(
            CoreTenFamily::DateTimeValidatedInputs,
            FACTS,
            blake3_hex(observation.as_bytes()),
            &[],
            true,
        )
        .map_err(|_| "receipt-invalid")
    }
}

pub fn run() -> Result<MountedFamilyPtyReceipt, &'static str> {
    let mut fixture = Fixture::new()?;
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
    let fixture = Fixture::new()?;
    if fixture.calendar.selected != fixture.initial_date
        || fixture.time.hours() != INITIAL_HOURS
        || fixture.time.minutes() != INITIAL_MINUTES
    {
        return Err("self-test-fixture");
    }
    Ok(())
}
