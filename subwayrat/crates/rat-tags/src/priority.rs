//! Priority cookie cycling.

const NEXT_CYCLE_OFFSET: usize = 1;

pub struct Cycler {
    pub cycle: Vec<char>,
}

impl Cycler {
    pub fn new(cycle: Vec<char>) -> Self {
        Self { cycle }
    }

    pub fn default_cycle() -> Self {
        Self::new(vec!['A', 'B', 'C'])
    }

    /// Cycle to next priority. None → first, last → None.
    pub fn cycle(&self, current: Option<char>) -> Option<char> {
        match current {
            None => self.cycle.first().copied(),
            Some(c) => next_cycle_value(&self.cycle, c),
        }
    }
}

fn next_cycle_value(cycle: &[char], current: char) -> Option<char> {
    let current_index = cycle.iter().position(|&candidate| candidate == current)?;
    let next_index = current_index.checked_add(NEXT_CYCLE_OFFSET)?;
    cycle.get(next_index).copied()
}

pub fn format(p: Option<char>) -> String {
    match p {
        Some(c) => format!("[#{}]", c),
        None => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cycle_none_to_a() {
        let cycler = Cycler::default_cycle();
        assert_eq!(cycler.cycle(None), Some('A'));
    }

    #[test]
    fn cycle_a_to_b() {
        let cycler = Cycler::default_cycle();
        assert_eq!(cycler.cycle(Some('A')), Some('B'));
    }

    #[test]
    fn cycle_c_to_none() {
        let cycler = Cycler::default_cycle();
        assert_eq!(cycler.cycle(Some('C')), None);
    }

    #[test]
    fn cycle_unknown_to_none() {
        let cycler = Cycler::default_cycle();
        assert_eq!(cycler.cycle(Some('Z')), None);
    }

    #[test]
    fn cycle_empty_to_none() {
        let cycler = Cycler::new(Vec::new());
        assert_eq!(cycler.cycle(None), None);
        assert_eq!(cycler.cycle(Some('A')), None);
    }

    #[test]
    fn format_cookie() {
        assert_eq!(format(Some('A')), "[#A]");
        assert_eq!(format(None), "");
    }
}
