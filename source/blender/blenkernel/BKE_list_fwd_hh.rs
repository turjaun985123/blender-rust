//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_list_fwd.hh`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified; no build run).
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_list_fwd.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 25;
/// Conversion status of this file.
pub const STATUS: &str = "written";
use std::marker::PhantomData;
/// Forward-declared type-erased list (`bke::GList`); storage lives in BKE_list.
#[derive(Clone,Debug,Default)] pub struct GList { pub size:usize }
/// Forward-declared shared handle (`bke::GListPtr`).
#[derive(Clone,Debug,Default)] pub struct GListPtr { pub has_data:bool }
/// Forward-declared typed list (`bke::List<T>`).
#[derive(Clone,Debug)] pub struct List<T> { pub size:usize, _marker:PhantomData<T> }
impl<T> Default for List<T>{ fn default()->Self{ Self{ size:0, _marker:PhantomData } } }
#[derive(Clone,Debug)] pub struct ListPtr<T> { pub has_data:bool, _marker:PhantomData<T> }
impl<T> Default for ListPtr<T>{ fn default()->Self{ Self{ has_data:false, _marker:PhantomData } } }
/// `is_List_v<T>` / `is_ListPtr_v<T>` type traits.
pub trait IsList { const VALUE:bool=false; }
impl<T> IsList for List<T>{ const VALUE:bool=true; }
pub trait IsListPtr { const VALUE:bool=false; }
impl<T> IsListPtr for ListPtr<T>{ const VALUE:bool=true; }
pub const fn is_list_v<T:IsList>()->bool{ T::VALUE }
pub const fn is_list_ptr_v<T:IsListPtr>()->bool{ T::VALUE }
#[cfg(test)] mod tests { use super::*;
    #[test] fn traits(){ assert!(is_list_v::<List<i32>>()); assert!(is_list_ptr_v::<ListPtr<i32>>());
        assert_eq!(List::<i32>::default().size,0); } }
