use crate::*;

pub struct GridPosIter<'a, T> {
    elements: std::slice::Iter<'a, T>,
    width: u32,
    x: u32,
    y: u32,
}

impl<'a, T> Iterator for GridPosIter<'a, T> {
    type Item = (&'a T, UVec2);

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        let v = self.elements.next()?;
        let pos = UVec2::new(self.x, self.y);

        self.x += 1;

        if self.x == self.width {
            self.x = 0;
            self.y += 1;
        }

        Some((v, pos))
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.elements.size_hint()
    }

    fn fold<B, F: FnMut(B, Self::Item) -> B>(self, init: B, mut f: F) -> B {
        let mut acc = init;
        let rest = self.elements.as_slice();
        let (mut x, mut y, w) = (self.x, self.y, self.width as usize);

        // Finish a partially consumed row first
        let head_len = if x == 0 {
            0
        } else {
            (w - x as usize).min(rest.len())
        };
        let (head, tail) = rest.split_at(head_len);
        for v in head {
            acc = f(acc, (v, UVec2::new(x, y)));
            x += 1;
        }
        if !head.is_empty() {
            y += 1;
        }

        if w > 0 {
            for row in tail.chunks_exact(w) {
                for (col, v) in row.iter().enumerate() {
                    acc = f(acc, (v, UVec2::new(col as u32, y)));
                }
                y += 1;
            }
        }
        acc
    }
}
