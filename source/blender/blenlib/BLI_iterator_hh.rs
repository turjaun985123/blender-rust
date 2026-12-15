//! Rust port of upstream Blender file `source/blender/blenlib/BLI_iterator.hh`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified; no build run).
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_iterator.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 51;
/// Conversion status of this file.
pub const STATUS: &str = "written";

//! Callback-driven iterator protocol (upstream `BLI_Iterator` + macros).

pub struct BliIterator<T> {
    pub current: Option<T>,
    pub skip: bool,
    pub valid: bool,
}
impl<T> BliIterator<T> {
    pub fn new() -> Self { Self { current: None, skip: false, valid: true } }
    pub fn init(&mut self) { self.skip = false; self.valid = true; }
}
impl<T> Default for BliIterator<T> { fn default() -> Self { Self::new() } }

/// Run the begin/next/end protocol, calling `body` for each non-skipped
/// item (`ITER_BEGIN`/`ITER_END` equivalent).
pub fn iter_begin_end<T, D>(
    data_in: D,
    mut begin: impl FnMut(&mut BliIterator<T>, D),
    mut next: impl FnMut(&mut BliIterator<T>),
    mut end: impl FnMut(&mut BliIterator<T>),
    mut body: impl FnMut(T),
) {
    let mut iter = BliIterator::new();
    iter.init();
    begin(&mut iter, data_in);
    while iter.valid {
        if iter.skip {
            iter.skip = false;
        } else if let Some(current) = iter.current.take() {
            body(current);
        }
        next(&mut iter);
    }
    end(&mut iter);
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn protocol() {
        let mut seen = Vec::new();
        let state = std::rc::Rc::new(std::cell::RefCell::new((0..5).collect::<Vec<i32>>().into_iter()));
        let (s1, s2) = (state.clone(), state.clone());
        iter_begin_end((), move |it, ()| it.current = s1.borrow_mut().next(),
                       move |it| { it.current = s2.borrow_mut().next();
                                   it.valid = it.current.is_some(); },
                       |_| {}, |v| seen.push(v));
        assert_eq!(seen, vec![0, 1, 2, 3, 4]);
    }
}
