use rat_agenda::types::Priority;
use rat_agenda::{
    Action, Agenda, AgendaBounds, AgendaItem, AgendaItemId, AgendaModel, AgendaState, Date,
    FilterSpec, Time, ViewMode, WeekStart, handle_action,
};
use std::collections::BTreeSet;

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

const TITLES: &[&str] = &["Standup", "Review", "中文会议", "é", "Deploy"];
const TAGS: &[&str] = &["work", "home", "urgent"];

fn random_item(rng: &mut Rng, index: usize, around: Date) -> AgendaItem {
    let scheduled = match rng.below(3) {
        0 => None,
        _ => Some(around.add_days(rng.below(20) as i32 - 10)),
    };
    let deadline = match rng.below(3) {
        0 => None,
        _ => Some(around.add_days(rng.below(20) as i32 - 10)),
    };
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
            1 => Some(Priority::new('A').unwrap()),
            _ => Some(Priority::new('B').unwrap()),
        },
        tags: (0..rng.below(3))
            .map(|_| TAGS[rng.below(TAGS.len())].to_string())
            .collect(),
        scheduled,
        deadline,
        time_start: match rng.below(2) {
            0 => None,
            _ => Some(Time::new(rng.below(24) as u8, 0).unwrap()),
        },
        time_end: None,
        source_file: None,
        source_line: None,
    }
}

fn reference(
    item: &AgendaItem,
    range_start: Date,
    range_end: Date,
    filter: &FilterSpec,
) -> Option<Date> {
    let in_range = |date: &Date| *date >= range_start && *date < range_end;
    let shown = item
        .scheduled
        .filter(in_range)
        .or_else(|| item.deadline.filter(in_range))?;
    filter.matches(item).then_some(shown)
}

#[test]
fn day_projection_matches_an_independent_oracle() {
    let mut failures = Vec::new();
    for seed in 1..=500u64 {
        let mut rng = Rng(seed.wrapping_mul(0x9E3779B97F4A7C15) | 1);
        let today = Date::new(2026, 1 + rng.below(12) as u32, 1 + rng.below(28) as u32).unwrap();
        let week_start = WeekStart::new(rng.below(7) as u8).unwrap();
        let mut state =
            AgendaState::from_model(AgendaModel::new(today, week_start, AgendaBounds::default()));
        state.update(rat_agenda::AgendaMessage::SetView(
            [ViewMode::Day, ViewMode::Week, ViewMode::Month][rng.below(3)],
        ));
        let items: Vec<AgendaItem> = (0..rng.below(10))
            .map(|index| random_item(&mut rng, index, today))
            .collect();
        let _ = state.refresh(&items);
        let filter = FilterSpec {
            statuses: if rng.below(3) == 0 {
                vec!["TODO".into()]
            } else {
                vec![]
            },
            include_tags: if rng.below(3) == 0 {
                vec![TAGS[rng.below(TAGS.len())].into()]
            } else {
                vec![]
            },
            exclude_tags: if rng.below(4) == 0 {
                vec![TAGS[rng.below(TAGS.len())].into()]
            } else {
                vec![]
            },
            priorities: if rng.below(4) == 0 {
                vec![Priority::new('A').unwrap()]
            } else {
                vec![]
            },
            text_query: if rng.below(4) == 0 {
                TITLES[rng.below(TITLES.len())].to_string()
            } else {
                String::new()
            },
        };
        let _ = handle_action(&mut state, Action::SetFilter(filter.clone()));
        let _ = state.refresh(&items);
        let Ok(range) = state.visible_range() else {
            failures.push(format!("seed {seed}: no visible range"));
            continue;
        };
        // Each item is projected onto at most one day, and each day lists exactly the items whose
        // display date in the range is that day.
        let mut seen: BTreeSet<String> = BTreeSet::new();
        let mut date = range.start();
        while date < range.end() {
            let actual: BTreeSet<String> = state
                .items_for_date(date)
                .iter()
                .map(|item| item.id.as_str().to_string())
                .collect();
            let expected: BTreeSet<String> = items
                .iter()
                .filter(|item| reference(item, range.start(), range.end(), &filter) == Some(date))
                .map(|item| item.id.as_str().to_string())
                .collect();
            if actual != expected {
                failures.push(format!("seed {seed}: {date:?} actual {actual:?} expected {expected:?}; view {:?} filter {filter:?}", state.view_mode()));
            }
            for id in &actual {
                if !seen.insert(id.clone()) {
                    failures.push(format!("seed {seed}: {id} appears on more than one day"));
                }
            }
            date = date.add_days(1);
        }
    }
    assert!(failures.is_empty());
}
