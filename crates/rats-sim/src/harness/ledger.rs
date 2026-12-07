/// Recorded supersession between two effect generations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Supersession {
    /// Identity of the effect that became stale.
    pub superseded_id: u64,
    /// Generation recorded when the stale effect was issued.
    pub superseded_generation: u64,
    /// Identity of the superseding effect.
    pub by_id: u64,
    /// Generation recorded when the superseding effect was issued.
    pub by_generation: u64,
}

pub(crate) struct EffectEntry<Effect> {
    pub(crate) id: u64,
    pub(crate) generation: u64,
    pub(crate) slot: Option<String>,
    pub(crate) effect: Effect,
    pub(crate) label: String,
    pub(crate) superseded_by: Option<u64>,
    pub(crate) resolved: bool,
}

pub(crate) struct EffectLedger<Effect> {
    entries: Vec<EffectEntry<Effect>>,
    next_id: u64,
    generation: u64,
}

impl<Effect> EffectLedger<Effect> {
    pub(crate) const fn new() -> Self {
        Self {
            entries: Vec::new(),
            next_id: 1,
            generation: 0,
        }
    }

    pub(crate) fn begin_generation(&mut self) -> u64 {
        self.generation = self.generation.saturating_add(1);
        self.generation
    }

    pub(crate) fn issue(
        &mut self,
        generation: u64,
        effect: Effect,
        slot: Option<String>,
        label: String,
    ) -> (u64, Vec<Supersession>) {
        let id = self.next_id;
        self.next_id = self.next_id.saturating_add(1);
        let mut supersessions = Vec::new();
        if let Some(issued_slot) = slot.as_deref() {
            for entry in &mut self.entries {
                if entry.resolved
                    || entry.superseded_by.is_some()
                    || entry.slot.as_deref() != Some(issued_slot)
                    || entry.generation >= generation
                {
                    continue;
                }
                entry.superseded_by = Some(id);
                supersessions.push(Supersession {
                    superseded_id: entry.id,
                    superseded_generation: entry.generation,
                    by_id: id,
                    by_generation: generation,
                });
            }
        }
        self.entries.push(EffectEntry {
            id,
            generation,
            slot,
            effect,
            label,
            superseded_by: None,
            resolved: false,
        });
        (id, supersessions)
    }

    pub(crate) fn get(&self, id: u64) -> Option<&EffectEntry<Effect>> {
        self.entries.iter().find(|entry| entry.id == id)
    }

    pub(crate) fn get_mut(&mut self, id: u64) -> Option<&mut EffectEntry<Effect>> {
        self.entries.iter_mut().find(|entry| entry.id == id)
    }

    pub(crate) fn supersede_candidates(&self, id: u64) -> Vec<u64> {
        let Some(entry) = self.get(id) else {
            return Vec::new();
        };
        let Some(slot) = entry.slot.as_deref() else {
            return Vec::new();
        };
        self.entries
            .iter()
            .filter(|candidate| {
                !candidate.resolved
                    && candidate.id != id
                    && candidate.generation > entry.generation
                    && candidate.slot.as_deref() == Some(slot)
            })
            .map(|candidate| candidate.id)
            .collect()
    }

    pub(crate) fn unresolved(&self) -> impl Iterator<Item = &EffectEntry<Effect>> {
        self.entries.iter().filter(|entry| !entry.resolved)
    }

    pub(crate) fn len(&self) -> usize {
        self.entries.len()
    }
}
