pub const HEAVY_INTERVAL_MS: u64 = 33;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Work {
    Rebuild([u32; 2]),
    Reuse { wake_after_ms: Option<u64> },
}
#[derive(Default, Debug)]
pub struct ResizeWork {
    built: Option<[u32; 2]>,
    last_build_ms: u64,
}
impl ResizeWork {
    pub fn poll(&self, size: [u32; 2], now_ms: u64) -> Work {
        if size.contains(&0) || self.built == Some(size) {
            return Work::Reuse {
                wake_after_ms: None,
            };
        }
        let remaining = HEAVY_INTERVAL_MS.saturating_sub(now_ms.saturating_sub(self.last_build_ms));
        if self.built.is_none() || remaining == 0 {
            Work::Rebuild(size)
        } else {
            Work::Reuse {
                wake_after_ms: Some(remaining),
            }
        }
    }
    pub fn committed(&mut self, size: [u32; 2], now_ms: u64) {
        if !size.contains(&0) {
            self.built = Some(size);
            self.last_build_ms = now_ms;
        }
    }
    pub fn invalidate(&mut self) {
        self.built = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fast_resize_coalesces_and_final_size_is_not_lost() {
        let mut gate = ResizeWork::default();
        let mut rebuilds = 0;
        for ms in 0..100 {
            let size = [600 + ms as u32, 400];
            if let Work::Rebuild(actual) = gate.poll(size, ms) {
                gate.committed(actual, ms);
                rebuilds += 1;
            }
        }
        assert_eq!(rebuilds, 4);
        let final_size = [701, 400];
        assert_eq!(
            gate.poll(final_size, 100),
            Work::Reuse {
                wake_after_ms: Some(32)
            }
        );
        assert_eq!(gate.poll(final_size, 132), Work::Rebuild(final_size));
        gate.committed(final_size, 132);
        assert_eq!(
            gate.poll(final_size, 133),
            Work::Reuse {
                wake_after_ms: None
            }
        );
        assert_eq!(
            gate.poll([0, 0], 200),
            Work::Reuse {
                wake_after_ms: None
            }
        );
    }
}
