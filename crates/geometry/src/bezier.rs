use std::collections::VecDeque;

use glam::Vec2;

/// Sample the cubic bezier adaptively
///
/// The returned iterator always include the first control point.
pub fn adaptive_cubic_bezier(
    a: Vec2,
    b: Vec2,
    c: Vec2,
    d: Vec2,
    tolerance: f32,
) -> impl Iterator<Item = Vec2> {
    struct CurveIterator {
        first: Option<Vec2>,
        tolerance: f32,
        queue: VecDeque<(Vec2, Vec2, Vec2, Vec2)>,
    }

    impl Iterator for CurveIterator {
        type Item = Vec2;

        fn next(&mut self) -> Option<Self::Item> {
            if let Some(first) = self.first.take() {
                return Some(first);
            }

            while let Some((a, b, c, d)) = self.queue.pop_front() {
                let dv = d - a;
                let d1 = ((b.x - d.x) * dv.y - (b.y - d.y) * dv.x).abs();
                let d2 = ((c.x - d.x) * dv.y - (c.y - d.y) * dv.x).abs();

                if (d1 + d2) * (d1 + d2) <= self.tolerance * self.tolerance * (dv.length_squared())
                {
                    return Some(d);
                }

                let ab = a.midpoint(b);
                let bc = b.midpoint(c);
                let cd = c.midpoint(d);
                let abc = ab.midpoint(bc);
                let bcd = bc.midpoint(cd);
                let abcd = abc.midpoint(bcd);

                self.queue.push_front((abcd, bcd, cd, d));
                self.queue.push_front((a, ab, abc, abcd));
            }

            None
        }
    }

    CurveIterator {
        first: Some(a),
        tolerance,
        queue: [(a, b, c, d)].into(),
    }
}
