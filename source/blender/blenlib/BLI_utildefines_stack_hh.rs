//! Rust port of upstream Blender file `source/blender/blenlib/BLI_utildefines_stack.hh`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified; no build run).
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_utildefines_stack.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 90;
/// Conversion status of this file.
pub const STATUS: &str = "written";

//! Fixed-capacity array stack (upstream `STACK_*` macros; caller owns the
//! storage). Bounds are asserted, as in upstream debug builds.

#[derive(Clone, Debug)]
pub struct ArrayStack<T, const N: usize> {
    data: [Option<T>; N],
    index: usize,
}
impl<T, const N: usize> Default for ArrayStack<T, N> {
    fn default() -> Self { Self::new() }
}
impl<T, const N: usize> ArrayStack<T, N> {
    pub fn new() -> Self { Self { data: std::array::from_fn(|_| None), index: 0 } }
    pub fn size(&self) -> usize { self.index }
    pub fn capacity(&self) -> usize { N }
    pub fn clear(&mut self) {
        for slot in &mut self.data[..self.index] { *slot = None; }
        self.index = 0;
    }
    pub fn push(&mut self, value: T) {
        assert!(self.index < N, "stack overflow");
        self.data[self.index] = Some(value);
        self.index += 1;
    }
    /// Push a default and return it mutably (`STACK_PUSH_RET_PTR`).
    pub fn push_ret_ptr(&mut self) -> &mut T where T: Default {
        self.push(T::default());
        self.peek_ptr()
    }
    pub fn pop(&mut self) -> Option<T> {
        if self.index == 0 { return None; }
        self.index -= 1;
        self.data[self.index].take()
    }
    pub fn pop_default(&mut self, default: T) -> T { self.pop().unwrap_or(default) }
    pub fn peek(&self) -> &T {
        assert!(self.index > 0);
        self.data[self.index - 1].as_ref().expect("filled")
    }
    pub fn peek_ptr(&mut self) -> &mut T {
        assert!(self.index > 0);
        self.data[self.index - 1].as_mut().expect("filled")
    }
    /// Remove item `i`, reordering by moving the top into its place.
    pub fn remove(&mut self, i: usize) {
        assert!(i < self.index);
        self.index -= 1;
        if self.index != i {
            self.data[i] = self.data[self.index].take();
        } else {
            self.data[i] = None;
        }
    }
    pub fn discard(&mut self, n: usize) {
        assert!(self.index >= n);
        for _ in 0..n { self.pop(); }
    }
    pub fn swap(&mut self, other: &mut Self) { std::mem::swap(self, other); }
    pub fn as_slice(&self) -> Vec<&T> {
        self.data[..self.index].iter().map(|s| s.as_ref().expect("filled")).collect()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn macros_equivalent() {
        let mut s = ArrayStack::<i32, 4>::new();
        s.push(1); s.push(2); s.push(3);
        assert_eq!(*s.peek(), 3);
        s.remove(0);
        assert_eq!(s.as_slice(), vec![&3, &2]);
        assert_eq!(s.pop(), Some(2));
        s.discard(1);
        assert_eq!(s.pop_default(-1), -1);
    }
}
