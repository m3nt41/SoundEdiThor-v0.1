use std::cmp::Reverse;

/// Identifies one allocation within its originating allocator, even after slot reuse.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VoiceId {
    slot: usize,
    generation: u64,
}

impl VoiceId {
    pub fn slot(self) -> usize {
        self.slot
    }
}

#[derive(Clone, Copy)]
enum Slot {
    Free,
    Held(u64),
    Released(u64),
}

impl Slot {
    fn priority(self, current: u64) -> (u8, Reverse<u64>) {
        match self {
            Self::Free => (0, Reverse(0)),
            Self::Released(generation) => (1, Reverse(current.wrapping_sub(generation))),
            Self::Held(generation) => (2, Reverse(current.wrapping_sub(generation))),
        }
    }
}

/// Tracks fixed voice slots independently of their synthesis or note mapping.
pub struct VoiceAllocator<const N: usize> {
    slots: [Slot; N],
    generation: u64,
}

impl<const N: usize> Default for VoiceAllocator<N> {
    fn default() -> Self {
        Self {
            slots: [Slot::Free; N],
            generation: 0,
        }
    }
}

impl<const N: usize> VoiceAllocator<N> {
    /// Choose the first free slot, then the oldest allocation among released voices, then held voices.
    pub fn allocate(&mut self) -> Option<VoiceId> {
        self.allocate_up_to(N)
    }

    /// Restrict this allocation to the first `limit` slots.
    pub fn allocate_up_to(&mut self, limit: usize) -> Option<VoiceId> {
        let (slot, state) = self
            .slots
            .iter_mut()
            .take(limit)
            .enumerate()
            .min_by_key(|(_, state)| state.priority(self.generation))?;
        self.generation = self.generation.wrapping_add(1);
        *state = Slot::Held(self.generation);
        Some(VoiceId {
            slot,
            generation: self.generation,
        })
    }

    /// Mark an allocation released while its tail still uses the slot.
    pub fn release(&mut self, id: VoiceId) -> bool {
        if let Some(state) = self.slots.get_mut(id.slot)
            && matches!(*state, Slot::Held(generation) if generation == id.generation)
        {
            *state = Slot::Released(id.generation);
            return true;
        }
        false
    }

    /// Free an allocation after its tail or one-shot processing has ended.
    pub fn finish(&mut self, id: VoiceId) -> bool {
        if let Some(state) = self.slots.get_mut(id.slot)
            && matches!(*state, Slot::Held(generation) | Slot::Released(generation) if generation == id.generation)
        {
            *state = Slot::Free;
            return true;
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allocation_prefers_free_then_released_then_oldest_held() {
        let mut allocator = VoiceAllocator::<3>::default();
        let oldest = allocator.allocate().unwrap();
        let middle = allocator.allocate().unwrap();
        assert!(allocator.release(middle));
        assert_eq!(allocator.allocate().unwrap().slot(), 2);
        let replacement = allocator.allocate().unwrap();
        assert_eq!(replacement.slot(), middle.slot());
        assert!(!allocator.release(middle));
        assert!(!allocator.finish(middle));
        let stolen = allocator.allocate().unwrap();
        assert_eq!(stolen.slot(), oldest.slot());
        assert!(allocator.finish(replacement));
        assert_eq!(allocator.allocate().unwrap().slot(), replacement.slot());
    }

    #[test]
    fn released_voices_steal_in_allocation_order_even_after_counter_wrap() {
        let mut allocator = VoiceAllocator::<2> {
            generation: u64::MAX - 1,
            ..Default::default()
        };
        let old = allocator.allocate().unwrap();
        let new = allocator.allocate().unwrap();
        assert!(allocator.release(new));
        assert!(allocator.release(old));
        assert!(!allocator.release(old));
        assert_eq!(allocator.allocate().unwrap().slot(), old.slot());
        assert!(VoiceAllocator::<0>::default().allocate().is_none());
    }
}
