use crate::perspective_projection::PerspectiveProjection;
use crate::{matrix::Matrix, matrix3d::Matrix3D};
use swf::{ColorTransform, Twips};

/// Represents the transform for a DisplayObject.
/// This includes both the transformation matrix and the color transform.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Transform {
    pub matrix: Matrix3D,
    pub tz: f64,
    pub color_transform: ColorTransform,
    pub perspective_projection: Option<PerspectiveProjection>,
}

pub struct TransformStack(Vec<Transform>);

impl TransformStack {
    pub fn new() -> Self {
        Self(vec![Transform::default()])
    }

    pub fn push(&mut self, transform: &Transform) {
        let cur_transform = self.transform();
        let mut matrix = cur_transform.matrix.multiply(&transform.matrix);
        if Self::is_2d(cur_transform.matrix) && Self::is_2d(transform.matrix) {
            // Flash rounds 2D translations to twips on every concatenation,
            // so do it the same way as `Matrix` multiplication does.
            let rounded = cur_transform.matrix.to_matrix() * transform.matrix.to_matrix();
            matrix.set_tx(rounded.tx.to_pixels() as f32);
            matrix.set_ty(rounded.ty.to_pixels() as f32);
        }
        let color_transform = cur_transform.color_transform * transform.color_transform;
        let tz = cur_transform.tz + transform.tz;
        self.0.push(Transform {
            matrix,
            color_transform,
            // TODO: Merge perspective_projections from cur_transform and transform properly
            perspective_projection: Default::default(),
            tz,
        });
    }

    pub fn pop(&mut self) {
        assert!(self.0.len() > 1, "Transform stack underflow");
        self.0.pop();
    }

    pub fn transform(&self) -> Transform {
        self.0[self.0.len() - 1].clone()
    }

    /// Whether this is an affine transform within the XY plane.
    ///
    /// The Z scale is ignored, as it has no effect on points in that plane.
    ///
    /// TODO: This should be described by the type, i.e. [matrix::Matrix] should be used instead.
    fn is_2d(matrix3d: Matrix3D) -> bool {
        let m = &matrix3d.raw_data;
        [m[2], m[3], m[6], m[7], m[8], m[9], m[11], m[14]] == [0.0; 8] && m[15] == 1.0
    }
}

impl Default for TransformStack {
    fn default() -> Self {
        TransformStack::new()
    }
}
