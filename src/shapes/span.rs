//! The part of a ray that is inside a solid.

/// A solid without dents holds one unbroken piece of every line. It can be
/// found by starting with the whole line and cutting off what is outside
/// each surface. `F` says which surface a cut belongs to.
///
/// A ray that aims at the edge between two surfaces hits one of them
/// whatever the rounding, because each cut leaves an end.
#[derive(Clone, Copy, Debug)]
pub struct Span<F> {
    enter: (f64, F),
    leave: (f64, F),
}

impl<F: Copy> Span<F> {
    pub fn new(enter: (f64, F), leave: (f64, F)) -> Span<F> {
        Span { enter, leave }
    }

    /// Keeps only what is also inside another span.
    pub fn cut(&mut self, enter: (f64, F), leave: (f64, F)) {
        if enter.0 > self.enter.0 {
            self.enter = enter;
        }
        if leave.0 < self.leave.0 {
            self.leave = leave;
        }
    }

    /// The first end between `t_min` and `t_max`, and whether the ray goes
    /// in there. The ends are counted from `start` on the ray.
    pub fn first(&self, start: f64, t_min: f64, t_max: f64) -> Option<(f64, F, bool)> {
        if self.enter.0 > self.leave.0 {
            return None;
        }
        let going_in = start + self.enter.0 > t_min;
        let (t, face) = if going_in { self.enter } else { self.leave };
        (t_min < start + t && start + t < t_max).then_some((t, face, going_in))
    }
}
