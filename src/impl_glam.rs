use crate::{BranchShape, ChildIndex, Level, Tree, VectorKey};

use glam::{IVec2, IVec3, UVec2, UVec3};
use ndshape::{
    ConstPow2Shape2i32, ConstPow2Shape2u32, ConstPow2Shape3i32, ConstPow2Shape3u32,
};

/// A [`BranchShape`] for signed quadtrees.
pub type QuadtreeShapeI32 = ConstPow2Shape2i32<1, 1>;
/// A [`BranchShape`] for unsigned quadtrees.
pub type QuadtreeShapeU32 = ConstPow2Shape2u32<1, 1>;

/// A [`BranchShape`] for signed octrees.
pub type OctreeShapeI32 = ConstPow2Shape3i32<1, 1, 1>;
/// A [`BranchShape`] for unsigned octrees.
pub type OctreeShapeU32 = ConstPow2Shape3u32<1, 1, 1>;

/// The default quadtree with `i32` coordinates.
pub type QuadtreeI32<T> = Tree<IVec2, QuadtreeShapeI32, T, 4>;
/// The default quadtree with `u32` coordinates.
pub type QuadtreeU32<T> = Tree<UVec2, QuadtreeShapeU32, T, 4>;

/// The default octree with `i32` coordinates.
pub type OctreeI32<T> = Tree<IVec3, OctreeShapeI32, T, 8>;
/// The default octree with `u32` coordinates.
pub type OctreeU32<T> = Tree<UVec3, OctreeShapeU32, T, 8>;

impl<T> QuadtreeI32<T> {
    pub fn new(height: Level) -> Self {
        unsafe { Self::new_generic(height) }
    }
}
impl<T> QuadtreeU32<T> {
    pub fn new(height: Level) -> Self {
        unsafe { Self::new_generic(height) }
    }
}
impl<T> OctreeI32<T> {
    pub fn new(height: Level) -> Self {
        unsafe { Self::new_generic(height) }
    }
}
impl<T> OctreeU32<T> {
    pub fn new(height: Level) -> Self {
        unsafe { Self::new_generic(height) }
    }
}

impl BranchShape<UVec2> for QuadtreeShapeU32 {
    const SHAPE_SHIFTER: UVec2 = UVec2::from_array([1; 2]);

    #[inline]
    fn linearize_child(v: UVec2) -> ChildIndex {
        ((v.y << 1) | v.x) as ChildIndex
    }

    #[inline]
    fn delinearize_child(i: ChildIndex) -> UVec2 {
        UVec2::new((i & 1) as u32, ((i >> 1) & 1) as u32)
    }
}

impl BranchShape<UVec3> for OctreeShapeU32 {
    const SHAPE_SHIFTER: UVec3 = UVec3::from_array([1; 3]);

    #[inline]
    fn linearize_child(v: UVec3) -> ChildIndex {
        ((v.z << 2) | (v.y << 1) | v.x) as ChildIndex
    }

    #[inline]
    fn delinearize_child(i: ChildIndex) -> UVec3 {
        UVec3::new((i & 1) as u32, ((i >> 1) & 1) as u32, ((i >> 2) & 1) as u32)
    }
}

impl BranchShape<IVec2> for QuadtreeShapeI32 {
    const SHAPE_SHIFTER: IVec2 = IVec2::from_array([1; 2]);

    #[inline]
    fn linearize_child(v: IVec2) -> ChildIndex {
        (((v.y as u32) << 1) | (v.x as u32)) as ChildIndex
    }

    #[inline]
    fn delinearize_child(i: ChildIndex) -> IVec2 {
        IVec2::new((i & 1) as i32, ((i >> 1) & 1) as i32)
    }
}

impl BranchShape<IVec3> for OctreeShapeI32 {
    const SHAPE_SHIFTER: IVec3 = IVec3::from_array([1; 3]);

    #[inline]
    fn linearize_child(v: IVec3) -> ChildIndex {
        (((v.z as u32) << 2) | ((v.y as u32) << 1) | (v.x as u32)) as ChildIndex
    }

    #[inline]
    fn delinearize_child(i: ChildIndex) -> IVec3 {
        IVec3::new((i & 1) as i32, ((i >> 1) & 1) as i32, ((i >> 2) & 1) as i32)
    }
}

impl VectorKey for IVec2 {
    #[inline]
    fn mul_u32(self, rhs: u32) -> Self {
        self * rhs as i32
    }
}
impl VectorKey for IVec3 {
    #[inline]
    fn mul_u32(self, rhs: u32) -> Self {
        self * rhs as i32
    }
}
impl VectorKey for UVec2 {
    #[inline]
    fn mul_u32(self, rhs: u32) -> Self {
        self * rhs
    }
}
impl VectorKey for UVec3 {
    #[inline]
    fn mul_u32(self, rhs: u32) -> Self {
        self * rhs
    }
}
