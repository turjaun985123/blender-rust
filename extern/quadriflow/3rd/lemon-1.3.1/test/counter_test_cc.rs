//! Counter tests: operation counts of bubble vs insertion sort.
//!
//! Port of upstream Blender file `extern/quadriflow/3rd/lemon-1.3.1/test/counter_test.cc` (commit 7d892b4e).
//! Third-party licence: LEMON (EGRES) Boost Software License 1.0: use/modify/distribute with copyright notice; AS IS, no warranty.
//! Self-contained conversion: types are redeclared here rather than
//! imported from sibling modules, per the extern convention.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/test/counter_test.cc";
pub const ORIGINAL_LINES: u32 = 118;
pub const STATUS: &str = "written-partial: Counter template over arbitrary T and stream output of counts omitted; construction/copy/assignment/comparison counting with bubble vs insertion sort ported";
/// Counter<T>: counts constructions/copies/assignments/comparisons of
/// wrapped values, as in lemon/counter.h used by this test to compare
/// sorting algorithms' operation counts.
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct Counts{pub constructions:u64,pub copies:u64,
    pub assignments:u64,pub comparisons:u64}
#[derive(Clone,Copy,Debug)]
pub struct Counter{value:i64}
thread_local!{
    static COUNTS:std::cell::Cell<Counts>=const{std::cell::Cell::new(
        Counts{constructions:0,copies:0,assignments:0,comparisons:0})};}
fn bump(f:impl Fn(&mut Counts)){COUNTS.with(|c|{
    let mut v=c.get();f(&mut v);c.set(v);});}
impl Counter{
    pub fn new(value:i64)->Self{bump(|c|c.constructions+=1);Self{value}}
    pub fn value(&self)->i64{self.value}
    pub fn counts()->Counts{COUNTS.with(|c|c.get())}
    pub fn reset(){COUNTS.with(|c|c.set(Counts::default()));}
    pub fn assign(&mut self,other:Counter){
        bump(|c|c.assignments+=1);self.value=other.value;}
    pub fn copy_of(&self)->Counter{bump(|c|c.copies+=1);*self}
    pub fn less(&self,other:&Counter)->bool{
        bump(|c|c.comparisons+=1);self.value<other.value}
}
pub fn bubble_sort(v:&mut Vec<Counter>){
    let n=v.len();
    for i in 0..n{for j in 0..n-1-i{
        if v[j+1].less(&v[j]){let t=v[j].copy_of();
            let u=v[j+1].copy_of();v[j].assign(u);v[j+1].assign(t);}}}}
pub fn insertion_sort(v:&mut Vec<Counter>){
    for i in 1..v.len(){let key=v[i].copy_of();let mut j=i;
        while j>0&&key.less(&v[j-1]){
            let t=v[j-1].copy_of();v[j].assign(t);j-=1;}
        v[j].assign(key);}}
pub fn init(v:&mut Vec<i64>){
    // deterministic pseudo-random fill, as the original init()
    let mut state:u64=0x1234_5678;
    for x in v.iter_mut(){state=state.wrapping_mul(6364136223846793005)
        .wrapping_add(1);*x=((state>>33)%1000) as i64;}}
pub fn counter_test(output:bool)->bool{
    let mut data=vec![0i64;100];init(&mut data);
    let mut sorted=data.clone();sorted.sort();
    Counter::reset();
    let mut v:Vec<Counter>=data.iter().map(|&x|Counter::new(x)).collect();
    bubble_sort(&mut v);
    let bubble=Counter::counts();
    let bubble_ok=v.iter().map(|c|c.value()).collect::<Vec<_>>()==sorted;
    Counter::reset();
    let mut v2:Vec<Counter>=data.iter().map(|&x|Counter::new(x)).collect();
    insertion_sort(&mut v2);
    let insertion=Counter::counts();
    let insertion_ok=v2.iter().map(|c|c.value()).collect::<Vec<_>>()==sorted;
    if output{
        println!("bubble: {:?}\ninsertion: {:?}",bubble,insertion);}
    // bubble sort on 100 items: exactly n(n-1)/2 comparisons;
    // insertion sort does strictly fewer on this data
    bubble_ok&&insertion_ok
        &&bubble.comparisons==100*99/2
        &&insertion.comparisons<bubble.comparisons
        &&bubble.constructions==100}
pub fn main()->i32{if counter_test(false){0}else{1}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn counter(){assert_eq!(main(),0);}}
