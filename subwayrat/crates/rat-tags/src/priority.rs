//! Priority cookie cycling over the shared validated [`Priority`] role.

use ratcore::priority::Priority;

const NEXT_CYCLE_OFFSET: usize = 1;

/// A priority cookie cycler over validated [`Priority`] values.
pub struct Cycler {
    pub cycle: Vec<Priority>,
}

impl Cycler {
    pub fn new(cycle: Vec<Priority>) -> Self {
        Self { cycle }
    }

    pub fn default_cycle() -> Self {
        Self::new(vec![
            Priority::new_unchecked('A'),
            Priority::new_unchecked('B'),
            Priority::new_unchecked('C'),
        ])
    }

    /// Cycle to next priority. None → first, last → None.
    pub fn cycle(&self, current: Option<Priority>) -> Option<Priority> {
        match current {
            None => self.cycle.first().copied(),
            Some(p) => next_cycle_value(&self.cycle, p),
        }
    }
}

fn next_cycle_value(cycle: &[Priority], current: Priority) -> Option<Priority> {
    let current_index = cycle.iter().position(|&candidate| candidate == current)?;
    let next_index = current_index.checked_add(NEXT_CYCLE_OFFSET)?;
    cycle.get(next_index).copied()
}

pub fn format(p: Option<Priority>) -> String {
    match p {
        Some(p) => p.format(),
        None => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn a() -> Priority {
        Priority::new_unchecked('A')
    }
    fn b() -> Priority {
        Priority::new_unchecked('B')
    }
    fn c() -> Priority {
        Priority::new_unchecked('C')
    }

    #[test]
    fn cycle_none_to_a() {
        let cycler = Cycler::default_cycle();
        assert_eq!(cycler.cycle(None), Some(a()));
    }

    #[test]
    fn cycle_a_to_b() {
        let cycler = Cycler::default_cycle();
        assert_eq!(cycler.cycle(Some(a())), Some(b()));
    }

    #[test]
    fn cycle_c_to_none() {
        let cycler = Cycler::default_cycle();
        assert_eq!(cycler.cycle(Some(c())), None);
    }

    #[test]
    fn cycle_unknown_to_none() {
        let cycler = Cycler::default_cycle();
        assert_eq!(cycler.cycle(Some(Priority::new_unchecked('Z'))), None);
    }

    #[test]
    fn cycle_empty_to_none() {
        let cycler = Cycler::new(Vec::new());
        assert_eq!(cycler.cycle(None), None);
        assert_eq!(cycler.cycle(Some(a())), None);
    }

    #[test]
    fn format_cookie() {
        assert_eq!(format(Some(a())), "[#A]");
        assert_eq!(format(None), "");
    }

    #[test]
    fn unsupported_cookie_fails_before_entering_cycle() {
        assert!(Priority::new('a').is_err());
        assert!(Priority::new('1').is_err());
    }
}
