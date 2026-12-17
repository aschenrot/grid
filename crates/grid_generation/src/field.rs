use grid_math::GridCoord2;

/// A scalar field sampled in signed world-grid coordinates.
pub trait ScalarField2D {
    fn sample(&self, coord: GridCoord2) -> f32;
}

impl<F: ScalarField2D + ?Sized> ScalarField2D for &F {
    fn sample(&self, coord: GridCoord2) -> f32 {
        (**self).sample(coord)
    }
}

/// A constant scalar field.
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct ConstantField(pub f32);

impl ScalarField2D for ConstantField {
    fn sample(&self, _: GridCoord2) -> f32 {
        self.0
    }
}

/// A pointwise transformation of one field.
pub struct MappedField<F, M> {
    source: F,
    map: M,
}

impl<F: ScalarField2D, M: Fn(f32) -> f32> ScalarField2D for MappedField<F, M> {
    fn sample(&self, coord: GridCoord2) -> f32 {
        (self.map)(self.source.sample(coord))
    }
}

/// A pointwise combination of two fields at the same world coordinate.
pub struct CombinedField<A, B, M> {
    left: A,
    right: B,
    combine: M,
}

impl<A: ScalarField2D, B: ScalarField2D, M: Fn(f32, f32) -> f32> ScalarField2D
    for CombinedField<A, B, M>
{
    fn sample(&self, coord: GridCoord2) -> f32 {
        (self.combine)(self.left.sample(coord), self.right.sample(coord))
    }
}

/// Remaps integer world coordinates before sampling, with explicit fallback.
pub struct RemappedField<F, M> {
    source: F,
    remap: M,
    fallback: f32,
}

impl<F: ScalarField2D, M: Fn(GridCoord2) -> Option<GridCoord2>> ScalarField2D
    for RemappedField<F, M>
{
    fn sample(&self, coord: GridCoord2) -> f32 {
        (self.remap)(coord).map_or(self.fallback, |mapped| self.source.sample(mapped))
    }
}

/// Allocation-free composition of scalar fields using statically typed adapters.
pub trait ScalarFieldExt: ScalarField2D + Sized {
    fn map<M: Fn(f32) -> f32>(self, map: M) -> MappedField<Self, M> {
        MappedField { source: self, map }
    }

    fn combine<B: ScalarField2D, M: Fn(f32, f32) -> f32>(
        self,
        right: B,
        combine: M,
    ) -> CombinedField<Self, B, M> {
        CombinedField {
            left: self,
            right,
            combine,
        }
    }

    fn remap<M: Fn(GridCoord2) -> Option<GridCoord2>>(
        self,
        remap: M,
        fallback: f32,
    ) -> RemappedField<Self, M> {
        RemappedField {
            source: self,
            remap,
            fallback,
        }
    }
}

impl<F: ScalarField2D> ScalarFieldExt for F {}
