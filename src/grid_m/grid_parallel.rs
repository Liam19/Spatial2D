use crate::*;

pub trait GridParallel: GridMut {
    fn par_for_each(&mut self, f: impl FnMut(&mut Self::Item, UVec2)) {
        // self.as_slice().

        todo!()
    }

    fn par_count_matches(&self, match_fn: impl Fn(&Self::Item, UVec2) -> bool) -> usize {
        //         let w = self.size().x as usize;
        //         let mut total = 0usize;
        //
        //         // max(1): chunks_exact(0) panics, and a zero-width grid has no elements anyway
        //         for (y, row) in self.as_slice().chunks_exact(w.max(1)).enumerate() {
        //             let y = y as u32;
        //             let mut row_count = 0u32; // u32 lanes: twice as many per SIMD register as u64
        //             for (x, v) in row.iter().enumerate() {
        //                 row_count += match_fn(v, UVec2::new(x as u32, y)) as u32;
        //             }
        //             total += row_count as usize; // a row has at most u32::MAX cells, so no overflow
        //         }
        //
        //         total

        todo!()
    }

    /// All cells satisfying `match_fn`, in row-major order
    fn par_extract_matches(
        &self,
        match_fn: impl Fn(&Self::Item, UVec2) -> bool,
    ) -> Vec<(&Self::Item, UVec2)> {
        //         // max(1): chunks_exact(0) panics, and a zero-width grid has no elements anyway
        //         let w = self.size().x.max(1) as usize;
        //         let mut out = Vec::new();
        //
        //         for (y, row) in self.as_slice().chunks_exact(w).enumerate() {
        //             let y = y as u32;
        //
        //             // one capacity check per row instead of one per match
        //             out.reserve(row.len());
        //             let spare = out.spare_capacity_mut();
        //             let mut found = 0;
        //
        //             for (x, v) in row.iter().enumerate() {
        //                 let pos = UVec2::new(x as u32, y);
        //
        //                 // SAFETY: found <= x < row.len() <= spare.len()
        //                 unsafe { spare.get_unchecked_mut(found) }.write((v, pos));
        //
        //                 // always write, only advance on a match (no branch to mispredict)
        //                 found += match_fn(v, pos) as usize;
        //             }
        //
        //             // SAFETY: the first `found` spare slots were initialised above
        //             unsafe { out.set_len(out.len() + found) };
        //         }
        //
        //         out

        todo!()
    }

    /// Run-length counting: coherent grids hit the hash map once per run instead of once per cell
    fn par_histogram(&self) -> HashMap<Self::Item, usize>
    where
        Self::Item: Hash + Eq + Clone,
    {
        //         let mut map = HashMap::new();
        //         let mut iter = self.iter();
        //
        //         let Some(mut run_val) = iter.next() else {
        //             return map;
        //         };
        //
        //         let mut run = 1;
        //         for v in iter {
        //             if v == run_val {
        //                 run += 1;
        //             } else {
        //                 map.increment_or_insert(run_val.clone(), run);
        //                 run_val = v;
        //                 run = 1;
        //             }
        //         }
        //
        //         map.increment_or_insert(run_val.clone(), run);
        //
        //         map

        todo!()
    }

    // max_value
    // min_value
    // mean_value
}
