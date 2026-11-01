use rat_agenda::render::{Agenda, AgendaStyle};
use rat_agenda::state::{AgendaState, ViewMode};
use rat_agenda::types::{AgendaItem, AgendaItemId, Date, Time};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::widgets::StatefulWidget;

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545F4914F6CDD1D)
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

const TITLES: &[&str] = &[
    "Standup",
    "A very long agenda item title that will not fit",
    "中文会议",
    "x",
];

fn random_item(rng: &mut Rng, index: usize, today: Date) -> AgendaItem {
    AgendaItem {
        id: AgendaItemId::new(format!("item-{index}")).unwrap(),
        title: TITLES[rng.below(TITLES.len())].to_string(),
        status: match rng.below(3) {
            0 => None,
            1 => Some("TODO".into()),
            _ => Some("DONE".into()),
        },
        priority: match rng.below(3) {
            0 => None,
            1 => Some(rat_agenda::types::Priority::new('A').unwrap()),
            _ => Some(rat_agenda::types::Priority::new('B').unwrap()),
        },
        tags: (0..rng.below(3)).map(|_| "tag".to_string()).collect(),
        scheduled: Some(today.add_days(rng.below(40) as i32 - 20)),
        deadline: if rng.below(3) == 0 {
            Some(today.add_days(rng.below(40) as i32 - 20))
        } else {
            None
        },
        time_start: if rng.below(2) == 0 {
            Some(Time::new(rng.below(24) as u8, 0).unwrap())
        } else {
            None
        },
        time_end: None,
        source_file: None,
        source_line: None,
    }
}

#[test]
fn agenda_rendering_never_panics_in_small_areas() {
    for seed in 1..=500u64 {
        let mut rng = Rng(seed.wrapping_mul(0x9E3779B97F4A7C15) | 1);
        let today = Date::new(2026, 1 + rng.below(12) as u32, 1 + rng.below(28) as u32).unwrap();
        let mut state = AgendaState::new(today);
        let items: Vec<AgendaItem> = (0..rng.below(8))
            .map(|index| random_item(&mut rng, index, today))
            .collect();
        state.refresh(&items).unwrap();
        state.update(rat_agenda::AgendaMessage::SetView(
            [ViewMode::Day, ViewMode::Week, ViewMode::Month][rng.below(3)],
        ));
        for _ in 0..rng.below(6) {
            state.update(rat_agenda::AgendaMessage::Navigate(
                [
                    rat_agenda::update::AgendaNavigation::NextDay,
                    rat_agenda::update::AgendaNavigation::NextWeek,
                    rat_agenda::update::AgendaNavigation::NextMonth,
                ][rng.below(3)],
            ));
        }
        let width = 1 + rng.below(30) as u16;
        let height = 1 + rng.below(8) as u16;
        let area = Rect::new(0, 0, width, height);
        let mut buffer = Buffer::empty(area);
        let widget = Agenda::new(AgendaStyle::default());
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            widget.render(area, &mut buffer, &mut state);
        }));
        assert!(
            result.is_ok(),
            "seed {seed} area {width}x{height} view {:?}",
            state.view_mode()
        );
    }
}
