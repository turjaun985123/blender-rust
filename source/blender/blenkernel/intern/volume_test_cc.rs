//! Volume grid ownership tests, translated from the upstream gtest
//! fixture.  The fixture's `Main` and the shared, copy-on-write grid
//! data are modelled locally: a grid is mutable exactly while it has
//! a single user, and asking a volume for write access to a shared
//! grid detaches a private copy for that volume.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/volume_test.cc";
pub const ORIGINAL_LINES: usize = 72;
pub const STATUS: &str = "written-partial: real Main/ID allocation and OpenVDB-backed GVolumeGrid replaced by a local shared-ownership model; both upstream test cases reproduced as Rust tests";

use std::cell::RefCell;
use std::rc::Rc;

/// Grid element kinds; only the float kind is exercised upstream.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i8)]
pub enum VolumeGridType {
    Unknown = 0,
    Boolean = 1,
    Float = 2,
    Double = 3,
    Int = 4,
    Int64 = 5,
    Mask = 6,
    VectorFloat = 7,
    VectorDouble = 8,
    VectorInt = 9,
    Points = 10,
}

#[derive(Debug, Clone)]
pub struct VolumeGridData {
    pub grid_type: VolumeGridType,
    pub name: String,
    /// Explicit user count, mirroring the upstream reference count
    /// that decides mutability independently of Rust ownership.
    users: usize,
}

impl VolumeGridData {
    pub fn new(grid_type: VolumeGridType) -> Self {
        Self { grid_type, name: String::new(), users: 1 }
    }
    pub fn set_name(&mut self, name: impl Into<String>) {
        self.name = name.into();
    }
    pub fn add_user(&mut self) {
        self.users += 1;
    }
    pub fn remove_user(&mut self) {
        self.users = self.users.saturating_sub(1);
    }
    pub fn user_count(&self) -> usize {
        self.users
    }
    /// A grid may be mutated in place only by its sole user.
    pub fn is_mutable(&self) -> bool {
        self.users == 1
    }
}

pub type SharedGrid = Rc<RefCell<VolumeGridData>>;

/// Builder mirroring the upstream owning grid handle: configure it,
/// then release the shared data into one or more volumes.
#[derive(Debug)]
pub struct GVolumeGrid {
    data: SharedGrid,
}

impl GVolumeGrid {
    pub fn new(grid_type: VolumeGridType) -> Self {
        Self { data: Rc::new(RefCell::new(VolumeGridData::new(grid_type))) }
    }
    pub fn get_for_write(&mut self) -> std::cell::RefMut<'_, VolumeGridData> {
        self.data.borrow_mut()
    }
    pub fn release(self) -> SharedGrid {
        self.data
    }
}

#[derive(Debug, Default)]
pub struct Volume {
    pub grids: Vec<SharedGrid>,
}

impl Volume {
    pub fn grid_add(&mut self, grid: SharedGrid) {
        self.grids.push(grid);
    }
    pub fn grid_find(&self, name: &str) -> Option<&SharedGrid> {
        self.grids.iter().find(|grid| grid.borrow().name == name)
    }
    pub fn grid_get(&self, index: usize) -> Option<&SharedGrid> {
        self.grids.get(index)
    }
    /// Write access detaches a copy when the grid is shared, leaving
    /// the other volumes with the original (now singly-owned) grid.
    pub fn grid_get_for_write(&mut self, index: usize) -> Option<&SharedGrid> {
        let grid = self.grids.get(index)?;
        if !grid.borrow().is_mutable() {
            let mut copy = grid.borrow().clone();
            copy.users = 1;
            grid.borrow_mut().remove_user();
            self.grids[index] = Rc::new(RefCell::new(copy));
        }
        self.grids.get(index)
    }
}

/// Minimal `Main` stand-in owning the volumes created in a test.
#[derive(Debug, Default)]
pub struct Main {
    pub volumes: Vec<Volume>,
}

impl Main {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn volume_new(&mut self) -> usize {
        self.volumes.push(Volume::default());
        self.volumes.len() - 1
    }
    pub fn volume_free(&mut self, index: usize) {
        if index < self.volumes.len() {
            let volume = self.volumes.remove(index);
            for grid in &volume.grids {
                grid.borrow_mut().remove_user();
            }
        }
    }
}

/// Test fixture: a fresh `Main` per test, freed on drop.
#[derive(Debug, Default)]
pub struct VolumeTest {
    pub bmain: Main,
}

impl VolumeTest {
    pub fn set_up() -> Self {
        Self { bmain: Main::new() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_grid_with_name_and_find() {
        let mut fixture = VolumeTest::set_up();
        let volume_index = fixture.bmain.volume_new();
        let mut grid = GVolumeGrid::new(VolumeGridType::Float);
        grid.get_for_write().set_name("My Grid");
        let grid_data = grid.release();
        fixture.bmain.volumes[volume_index].grid_add(Rc::clone(&grid_data));
        let found = fixture.bmain.volumes[volume_index]
            .grid_find("My Grid")
            .expect("grid found by name");
        assert!(Rc::ptr_eq(found, &grid_data));
        assert!(grid_data.borrow().is_mutable());
        fixture.bmain.volume_free(volume_index);
    }

    #[test]
    fn add_grid_in_two_volumes() {
        let mut fixture = VolumeTest::set_up();
        let volume_a = fixture.bmain.volume_new();
        let volume_b = fixture.bmain.volume_new();
        let mut grid = GVolumeGrid::new(VolumeGridType::Float);
        grid.get_for_write().set_name("My Grid");
        let grid_data = grid.release();
        fixture.bmain.volumes[volume_a].grid_add(Rc::clone(&grid_data));
        assert!(grid_data.borrow().is_mutable());
        grid_data.borrow_mut().add_user();
        fixture.bmain.volumes[volume_b].grid_add(Rc::clone(&grid_data));
        assert!(!grid_data.borrow().is_mutable());

        let grid_from_a = Rc::clone(
            fixture.bmain.volumes[volume_a].grid_get_for_write(0).expect("grid a"),
        );
        let grid_from_b =
            Rc::clone(fixture.bmain.volumes[volume_b].grid_get(0).expect("grid b"));
        assert!(!Rc::ptr_eq(&grid_data, &grid_from_a));
        assert!(grid_from_a.borrow().is_mutable());
        assert!(grid_from_b.borrow().is_mutable());
        // The detached copy keeps the grid's identity data.
        assert_eq!(grid_from_a.borrow().name, "My Grid");
        assert_eq!(grid_from_a.borrow().grid_type, VolumeGridType::Float);
    }
}
